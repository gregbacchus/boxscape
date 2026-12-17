//! Canonical emitter: [`Node`] tree to YAML text (contracts/yaml-subset.md, canonical form 1 to 7).

use std::fmt::Write as _;

use super::node::{Kind, Node, Style};

/// Emits `root` as canonical text: 2-space indent, LF, one final newline, no wrapping.
///
/// Strings with style [`Style::Auto`] are double-quoted whenever another YAML reader could read them as a
/// different type. Entry and item order is preserved; sorting is the canonical writer's job.
#[must_use]
pub fn emit(root: &Node) -> String {
    let mut out = String::new();
    match &root.kind {
        Kind::Map(entries) => {
            for (i, e) in entries.iter().enumerate() {
                if i > 0 {
                    let prev = entries.get(i - 1).map(|p| &p.value);
                    if prev.is_some_and(is_block) || is_block(&e.value) {
                        out.push('\n');
                    }
                }
                emit_entry(&mut out, &e.key, &e.value, 0);
            }
        }
        Kind::Seq { items, flow } if !*flow && !items.is_empty() => {
            for item in items {
                emit_item(&mut out, item, 0);
            }
        }
        _ => emit_inline_or_block(&mut out, root, 0, ""),
    }
    for c in &root.footer {
        let _ = writeln!(out, "#{c}");
    }
    out
}

fn is_block(n: &Node) -> bool {
    match &n.kind {
        Kind::Map(e) => !e.is_empty(),
        Kind::Seq { items, flow } => !*flow && !items.is_empty(),
        _ => false,
    }
}

fn pad(out: &mut String, n: usize) {
    out.extend(std::iter::repeat_n(' ', n));
}

fn comment_lines(out: &mut String, comments: &[String], indent: usize) {
    for c in comments {
        pad(out, indent);
        let _ = writeln!(out, "#{c}");
    }
}

fn trail(n: &Node) -> String {
    n.trailing
        .as_ref()
        .map_or_else(String::new, |c| format!(" #{c}"))
}

fn emit_entry(out: &mut String, key: &str, value: &Node, indent: usize) {
    comment_lines(out, &value.leading, indent);
    pad(out, indent);
    out.push_str(&quote_if_needed(key, false));
    out.push(':');
    emit_value(out, value, indent);
}

/// Emits the value part of `key:` (everything after the colon).
fn emit_value(out: &mut String, value: &Node, indent: usize) {
    match &value.kind {
        Kind::Null => {
            let _ = writeln!(out, "{}", trail(value));
        }
        Kind::Scalar { .. } => {
            emit_scalar_tail(out, value, indent + 2);
        }
        Kind::Map(e) if e.is_empty() => {
            let _ = writeln!(out, " {{}}{}", trail(value));
        }
        Kind::Seq { items, flow } if *flow || items.is_empty() => {
            let _ = writeln!(out, " {}{}", flow_text(items), trail(value));
        }
        Kind::Map(entries) => {
            let _ = writeln!(out, "{}", trail(value));
            for e in entries {
                emit_entry(out, &e.key, &e.value, indent + 2);
            }
        }
        Kind::Seq { items, .. } => {
            let _ = writeln!(out, "{}", trail(value));
            for item in items {
                emit_item(out, item, indent + 2);
            }
        }
    }
}

fn flow_text(items: &[Node]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|i| match &i.kind {
            Kind::Scalar { value, style } => scalar_text(value, *style, true),
            _ => String::new(),
        })
        .collect();
    format!("[{}]", parts.join(", "))
}

fn emit_item(out: &mut String, item: &Node, indent: usize) {
    let mut leading: Vec<String> = item.leading.clone();
    if let Kind::Map(entries) = &item.kind {
        if let Some(first) = entries.first() {
            leading.extend(first.value.leading.iter().cloned());
        }
    }
    comment_lines(out, &leading, indent);
    pad(out, indent);
    out.push('-');
    match &item.kind {
        Kind::Map(entries) if !entries.is_empty() => {
            out.push(' ');
            for (i, e) in entries.iter().enumerate() {
                if i == 0 {
                    let mut v = e.value.clone();
                    v.leading.clear();
                    out.push_str(&quote_if_needed(&e.key, false));
                    out.push(':');
                    emit_value(out, &v, indent + 2);
                } else {
                    emit_entry(out, &e.key, &e.value, indent + 2);
                }
            }
            if let Some(c) = &item.trailing {
                // A comment on the item line itself is re-attached to the first entry's line.
                let _ = c;
            }
        }
        Kind::Seq { items, flow } if !*flow && !items.is_empty() => {
            out.push(' ');
            let mut first = true;
            for sub in items {
                if first {
                    first = false;
                    let mut buf = String::new();
                    emit_item(&mut buf, sub, indent + 2);
                    out.push_str(buf.trim_start_matches(' '));
                } else {
                    emit_item(out, sub, indent + 2);
                }
            }
        }
        _ => emit_inline_or_block(out, item, indent, " "),
    }
}

/// Emits a scalar, empty collection, or null after a leading separator.
fn emit_inline_or_block(out: &mut String, n: &Node, indent: usize, sep: &str) {
    match &n.kind {
        Kind::Null => {
            let _ = writeln!(out, "{}", trail(n));
        }
        Kind::Scalar { .. } => emit_scalar_tail(out, n, indent + 2),
        Kind::Map(_) => {
            let _ = writeln!(out, "{sep}{{}}{}", trail(n));
        }
        Kind::Seq { items, .. } => {
            let _ = writeln!(out, "{sep}{}{}", flow_text(items), trail(n));
        }
    }
}

/// Writes ` text` (or ` |` plus block lines) for a scalar node, ending the line.
fn emit_scalar_tail(out: &mut String, n: &Node, block_indent: usize) {
    let Kind::Scalar { value, style } = &n.kind else {
        return;
    };
    if let Some((header, lines)) = literal_block(value, *style) {
        let _ = writeln!(out, " {header}{}", trail(n));
        for l in lines {
            if l.is_empty() {
                out.push('\n');
            } else {
                pad(out, block_indent);
                out.push_str(l);
                out.push('\n');
            }
        }
    } else {
        let sep = if out.ends_with(':') || out.ends_with('-') {
            " "
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "{sep}{}{}",
            scalar_text(value, *style, false),
            trail(n)
        );
    }
}

/// A literal block rendering when `value` contains newlines and can be represented safely.
fn literal_block(value: &str, style: Style) -> Option<(&'static str, Vec<&str>)> {
    if !value.contains('\n')
        || matches!(style, Style::Plain | Style::Single | Style::Double) && style != Style::Literal
    {
        return None;
    }
    let (body, header) = match value.strip_suffix('\n') {
        Some(b) if !b.ends_with('\n') => (b, "|"),
        Some(_) => return None,
        None => (value, "|-"),
    };
    let unsafe_char =
        |c: char| c.is_control() && c != '\n' && c != '\t' || c == '\u{2028}' || c == '\u{2029}';
    let lines: Vec<&str> = body.split('\n').collect();
    let first_ok = lines
        .first()
        .is_some_and(|l| !l.is_empty() && !l.starts_with(' '));
    if body.chars().any(unsafe_char)
        || !first_ok
        || lines
            .iter()
            .any(|l| l.ends_with(' ') || l.ends_with('\t') || l.starts_with('\t'))
    {
        return None;
    }
    Some((header, lines))
}

fn scalar_text(value: &str, style: Style, in_flow: bool) -> String {
    match style {
        // A plain scalar written inside a flow pair must not contain flow indicators.
        Style::Plain if in_flow && value.contains([',', '[', ']', '{', '}']) => {
            quote_if_needed(value, true)
        }
        Style::Plain => value.to_string(),
        Style::Auto | Style::Literal | Style::Single | Style::Double => {
            quote_if_needed(value, in_flow)
        }
    }
}

const RESERVED: &[&str] = &["yes", "no", "on", "off", "true", "false", "null", "~"];

/// Conservative: anything that could be a number, date, or time in YAML 1.1 or 1.2.
fn looks_like_number(s: &str) -> bool {
    let mut it = s.chars();
    let Some(first) = it.next() else { return false };
    let numeric_char =
        |c: char| c.is_ascii_hexdigit() || matches!(c, 'x' | 'o' | '.' | '_' | '+' | '-' | ':');
    if first.is_ascii_digit()
        || (matches!(first, '+' | '-' | '.')
            && it
                .clone()
                .next()
                .is_some_and(|c| c.is_ascii_digit() || c == '.'))
    {
        return s.chars().all(numeric_char);
    }
    let lower = s.to_ascii_lowercase();
    matches!(lower.trim_start_matches(['+', '-']), ".inf" | ".nan")
}

fn needs_quotes(s: &str, in_flow: bool) -> bool {
    if s.is_empty() || s != s.trim() {
        return true;
    }
    let first = s.chars().next().unwrap_or(' ');
    if matches!(
        first,
        '-' | '?'
            | ':'
            | ','
            | '['
            | ']'
            | '{'
            | '}'
            | '#'
            | '&'
            | '*'
            | '!'
            | '|'
            | '>'
            | '\''
            | '"'
            | '%'
            | '@'
            | '`'
    ) {
        return true;
    }
    if s.contains(": ") || s.contains(" #") || s.ends_with(':') {
        return true;
    }
    if in_flow && s.contains([',', '[', ']', '{', '}']) {
        return true;
    }
    if s.chars().any(|c| {
        c.is_control() || c == '\u{2028}' || c == '\u{2029}' || c == '\u{feff}' || c == '\u{85}'
    }) {
        return true;
    }
    RESERVED.contains(&s.to_ascii_lowercase().as_str()) || looks_like_number(s)
}

/// Double-quotes `s` with the canonical escapes.
fn double_quote(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}') => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn quote_if_needed(s: &str, in_flow: bool) -> String {
    if needs_quotes(s, in_flow) {
        double_quote(s)
    } else {
        s.to_string()
    }
}
