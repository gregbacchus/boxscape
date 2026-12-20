//! Line splitting and scalar tokenizing for the restricted YAML subset.

use crate::diag::{Diagnostic, Location, code};

use super::node::Style;

/// One physical source line.
#[derive(Debug, Clone)]
pub struct Line<'a> {
    /// 1-based line number.
    pub no: u32,
    /// Logical indentation (columns before `text`).
    pub indent: usize,
    /// Character offset of `text` in the physical line.
    pub col: usize,
    /// The whole physical line.
    pub raw: &'a str,
    /// The line content after the indentation (comments included).
    pub text: &'a str,
    /// True when the line holds only whitespace.
    pub blank: bool,
    /// True when a tab appears where indentation is expected (reported once, by the parser).
    pub tab: bool,
}

/// A lexical problem inside a line (the parser adds the line and path).
#[derive(Debug, Clone)]
pub struct LexError {
    /// Stable code.
    pub code: &'static str,
    /// Message.
    pub message: String,
    /// Hint.
    pub hint: String,
    /// Character offset within the scanned text.
    pub offset: usize,
    /// Length in characters.
    pub length: usize,
}

impl LexError {
    fn new(
        code: &'static str,
        message: impl Into<String>,
        hint: impl Into<String>,
        offset: usize,
        length: usize,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            hint: hint.into(),
            offset,
            length,
        }
    }
}

/// A tokenized value.
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// Nothing after the indicator.
    Empty,
    /// A scalar.
    Scalar(String, Style),
    /// A short flow sequence of scalars.
    Flow(Vec<(String, Style)>),
    /// `{}`
    EmptyMap,
    /// A literal block header; `chomp` is `' '` (clip), `'-'` (strip), or `'+'` (keep).
    Block(char),
}

/// Splits `src` into lines, reporting CRLF (tabs are reported by the parser, since block scalars may contain them).
pub fn split_lines<'a>(
    src: &'a str,
    diags: &mut Vec<Diagnostic>,
) -> impl Iterator<Item = Line<'a>> + use<'a> {
    // Report the first CRLF even when parsing stops before reaching it.
    if src.contains('\r') {
        if let Some(i) = src.split('\n').position(|line| line.ends_with('\r')) {
            let no = u32::try_from(i + 1).unwrap_or(u32::MAX);
            diags.push(
                Diagnostic::coded(code::SYNTAX_CRLF, "Windows line endings (CRLF) found.")
                    .with_hint("Use LF line endings; the canonical form is LF.")
                    .at(Location::new("").with_pos(Some(no), Some(1))),
            );
        }
    }
    // As with a final LF, omit the empty line after a terminal bare CR.
    let src = if src == "\r" || src.ends_with("\n\r") {
        src.strip_suffix('\r').unwrap_or(src)
    } else {
        src
    };
    src.split_terminator('\n').enumerate().map(|(i, raw)| {
        let no = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let ws = raw.chars().take_while(|c| *c == ' ').count();
        let text = raw.get(ws..).unwrap_or("");
        let blank = text.trim().is_empty();
        let tab = !blank && text.starts_with('\t');
        Line {
            no,
            indent: ws,
            col: ws,
            raw,
            text,
            blank,
            tab,
        }
    })
}

fn chars_len(s: &str) -> usize {
    s.chars().count()
}

/// Whether `text` starts a sequence item (`- x` or a bare `-`).
#[must_use]
pub fn is_seq_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

/// Characters from the start of a sequence-item line to its content (`- ` plus extra spaces).
#[must_use]
pub fn seq_item_offset(text: &str) -> usize {
    1 + text.chars().skip(1).take_while(|c| *c == ' ').count()
}

/// Reports a leading indicator that this subset rejects.
fn reject_indicator(text: &str, base: usize) -> Option<LexError> {
    let first = text.chars().next()?;
    let (code, what, hint): (&'static str, &str, &str) = match first {
        '&' => (
            code::YAML_ANCHOR,
            "Anchors",
            "Write the value out in full instead of using an anchor.",
        ),
        '*' => (
            code::YAML_ALIAS,
            "Aliases",
            "Write the value out in full instead of using an alias.",
        ),
        '!' => (
            code::YAML_TAG,
            "Tags",
            "Remove the tag; values are typed by the schema, not by tags.",
        ),
        '>' => (
            code::YAML_FOLDED,
            "Folded block scalars ('>')",
            "Use a literal block scalar ('|') or a single-line string.",
        ),
        '@' | '`' | '%' => {
            return Some(LexError::new(
                code::SYNTAX_INDENT,
                format!("A plain value cannot start with '{first}'."),
                "Wrap the value in double quotes.",
                base,
                1,
            ));
        }
        _ => return None,
    };
    let len = text.chars().take_while(|c| !c.is_whitespace()).count();
    Some(LexError::new(
        code,
        format!("{what} are not allowed in this YAML subset."),
        hint,
        base,
        len,
    ))
}

/// Scans a quoted scalar at the start of `text`. Returns the value and the characters consumed.
fn scan_quoted(text: &str) -> Result<(String, usize), LexError> {
    let mut it = text.chars().enumerate();
    let quote = it.next().map_or('"', |(_, c)| c);
    let mut out = String::new();
    while let Some((i, c)) = it.next() {
        if c == quote {
            if quote == '\'' {
                let mut look = text.chars().skip(i + 1);
                if look.next() == Some('\'') {
                    out.push('\'');
                    it.next();
                    continue;
                }
            }
            return Ok((out, i + 1));
        }
        if c == '\\' && quote == '"' {
            let Some((_, e)) = it.next() else { break };
            match e {
                '"' | '\\' | '/' => out.push(e),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '0' => out.push('\0'),
                'u' => {
                    let hex: String = it.by_ref().take(4).map(|(_, h)| h).collect();
                    let ch = u32::from_str_radix(&hex, 16)
                        .ok()
                        .filter(|_| hex.len() == 4)
                        .and_then(char::from_u32);
                    match ch {
                        Some(ch) => out.push(ch),
                        None => {
                            return Err(LexError::new(
                                code::SYNTAX_BAD_ESCAPE,
                                format!("Invalid unicode escape '\\u{hex}'."),
                                "Use \\uXXXX with four hex digits for a non-surrogate character.",
                                i,
                                6,
                            ));
                        }
                    }
                }
                other => {
                    return Err(LexError::new(
                        code::SYNTAX_BAD_ESCAPE,
                        format!("Unknown escape '\\{other}'."),
                        "Supported escapes: \\\" \\\\ \\/ \\n \\t \\r \\0 \\uXXXX.",
                        i,
                        2,
                    ));
                }
            }
        } else {
            out.push(c);
        }
    }
    Err(LexError::new(
        code::SYNTAX_UNTERMINATED_STRING,
        "A quoted string is not closed on the same line.",
        "Close the quote, or use a literal block scalar ('|') for multi-line text.",
        0,
        chars_len(text),
    ))
}

/// Splits a trailing comment off `rest` (the text after a value); errors on other trailing content.
fn tail(rest: &str, base: usize) -> Result<Option<String>, LexError> {
    let trimmed = rest.trim_start();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Some(c) = trimmed.strip_prefix('#') {
        if rest.starts_with(' ') || rest.starts_with('\t') || rest.is_empty() {
            return Ok(Some(c.trim_end().to_string()));
        }
    }
    Err(LexError::new(
        code::SYNTAX_INDENT,
        "Unexpected content after the value.",
        "Put one value per line; start comments with '#' after a space.",
        base + chars_len(rest) - chars_len(trimmed),
        chars_len(trimmed),
    ))
}

fn split_flow_items(inner: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut prev_backslash = false;
    for c in inner.chars() {
        match quote {
            Some(q) => {
                cur.push(c);
                if c == q && !(q == '"' && prev_backslash) {
                    quote = None;
                }
                prev_backslash = q == '"' && c == '\\' && !prev_backslash;
            }
            None => {
                if c == ',' {
                    items.push(std::mem::take(&mut cur));
                } else {
                    if c == '"' || c == '\'' {
                        quote = Some(c);
                    }
                    cur.push(c);
                }
            }
        }
    }
    items.push(cur);
    items
}

fn flow_error(text: &str, base: usize) -> LexError {
    LexError::new(
        code::YAML_FLOW,
        "Flow collections are not allowed, except empty '[]' and '{}' and short pairs of 2 to 4 scalars.",
        "Use block style, or a short pair such as [120, 40].",
        base,
        chars_len(text),
    )
}

fn lex_flow(text: &str, base: usize) -> Result<(Tok, Option<String>), LexError> {
    if let Some(rest) = text.strip_prefix("{}") {
        return Ok((Tok::EmptyMap, tail(rest, base + 2)?));
    }
    if !text.starts_with('[') {
        return Err(flow_error(text, base));
    }
    let Some(close) = text.find(']') else {
        return Err(flow_error(text, base));
    };
    let inner = text.get(1..close).unwrap_or("");
    let after = text.get(close + 1..).unwrap_or("");
    if inner.trim().is_empty() {
        return Ok((
            Tok::Flow(Vec::new()),
            tail(after, base + chars_len(text.get(..=close).unwrap_or("")))?,
        ));
    }
    let parts = split_flow_items(inner);
    if !(2..=4).contains(&parts.len()) {
        return Err(flow_error(text, base));
    }
    let mut items = Vec::new();
    for p in parts {
        let p = p.trim();
        if p.starts_with('"') || p.starts_with('\'') {
            let (v, used) = scan_quoted(p).map_err(|mut e| {
                e.offset += base;
                e
            })?;
            if used != chars_len(p) {
                return Err(flow_error(text, base));
            }
            items.push((
                v,
                if p.starts_with('"') {
                    Style::Double
                } else {
                    Style::Single
                },
            ));
        } else if p.is_empty() || p.contains(['[', ']', '{', '}', '#']) || p.contains(": ") {
            return Err(flow_error(text, base));
        } else {
            items.push((p.to_string(), Style::Plain));
        }
    }
    let end = chars_len(text.get(..=close).unwrap_or(""));
    Ok((Tok::Flow(items), tail(after, base + end)?))
}

/// Tokenizes the text after a `key:` or `- ` indicator (or a bare scalar line).
///
/// `base` is the character offset of `text` within the physical line, for error positions.
///
/// # Errors
/// A [`LexError`] for every construct outside the subset.
pub fn lex_value(text: &str, base: usize) -> Result<(Tok, Option<String>), LexError> {
    let text_trim = text.trim_start();
    let base = base + chars_len(text) - chars_len(text_trim);
    let text = text_trim.trim_end();
    if text.is_empty() {
        return Ok((Tok::Empty, None));
    }
    if let Some(c) = text.strip_prefix('#') {
        return Ok((Tok::Empty, Some(c.to_string())));
    }
    if let Some(e) = reject_indicator(text, base) {
        return Err(e);
    }
    if text.starts_with(['[', '{']) {
        return lex_flow(text, base);
    }
    if let Some(rest) = text.strip_prefix('|') {
        let (chomp, after) = match rest.chars().next() {
            Some(c @ ('-' | '+')) => (c, rest.get(1..).unwrap_or("")),
            _ => (' ', rest),
        };
        if after.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(LexError::new(
                code::SYNTAX_INDENT,
                "Block scalar indentation indicators are not supported.",
                "Remove the digit after '|'; indentation is detected automatically.",
                base + 1,
                1,
            ));
        }
        return Ok((
            Tok::Block(chomp),
            tail(after, base + 1 + usize::from(chomp != ' '))?,
        ));
    }
    if text.starts_with('"') || text.starts_with('\'') {
        let style = if text.starts_with('"') {
            Style::Double
        } else {
            Style::Single
        };
        let (v, used) = scan_quoted(text).map_err(|mut e| {
            e.offset += base;
            e
        })?;
        let rest = text.chars().skip(used).collect::<String>();
        return Ok((Tok::Scalar(v, style), tail(&rest, base + used)?));
    }
    // Plain scalar: ends at " #" or end of line.
    let mut end = text.len();
    let mut prev_space = false;
    for (i, c) in text.char_indices() {
        if c == '#' && prev_space {
            end = i;
            break;
        }
        prev_space = c == ' ' || c == '\t';
    }
    let body = text.get(..end).unwrap_or(text).trim_end();
    let comment = text
        .get(end..)
        .and_then(|c| c.strip_prefix('#'))
        .map(|c| c.trim_end().to_string());
    if let Some(pos) = body
        .find(": ")
        .or_else(|| body.strip_suffix(':').map(str::len))
    {
        return Err(LexError::new(
            code::SYNTAX_INDENT,
            "A ':' inside a plain value starts a nested mapping, which is not allowed here.",
            "Quote the value if the colon is part of the text.",
            base + chars_len(body.get(..pos).unwrap_or("")),
            1,
        ));
    }
    Ok((Tok::Scalar(body.to_string(), Style::Plain), comment))
}

/// A `key:` split off a line.
#[derive(Debug, Clone)]
pub struct KeySplit {
    /// The decoded key.
    pub key: String,
    /// Key length in characters as written.
    pub key_len: usize,
    /// Character offset of the text after the colon.
    pub rest_offset: usize,
}

/// Splits `key:` off a line. `Ok(None)` means the line is not a mapping entry.
///
/// # Errors
/// A [`LexError`] for rejected keys (complex keys, anchors, tags, merge keys).
pub fn split_key(text: &str) -> Result<Option<KeySplit>, LexError> {
    if text == "?"
        || text
            .strip_prefix('?')
            .is_some_and(|r| r.starts_with([' ', '\t']))
    {
        return Err(LexError::new(
            code::YAML_COMPLEX_KEY,
            "Complex keys ('? ') are not allowed.",
            "Use a plain string key.",
            0,
            1,
        ));
    }
    if text.starts_with('"') || text.starts_with('\'') {
        let Ok((key, used)) = scan_quoted(text) else {
            return Ok(None);
        };
        let after: String = text.chars().skip(used).collect();
        let sp = after.chars().take_while(|c| *c == ' ').count();
        let rest: String = after.chars().skip(sp).collect();
        if rest.starts_with(':')
            && (rest.len() == 1 || rest.get(1..).is_some_and(|r| r.starts_with(' ')))
        {
            return Ok(Some(KeySplit {
                key,
                key_len: used,
                rest_offset: used + sp + 1,
            }));
        }
        return Ok(None);
    }
    if text.starts_with(['[', '{']) {
        // A flow collection used as a key.
        if let Some(i) = text.find("]:").or_else(|| text.find("}:")) {
            let _ = i;
            return Err(LexError::new(
                code::YAML_COMPLEX_KEY,
                "Collections cannot be mapping keys.",
                "Use a plain string key.",
                0,
                1,
            ));
        }
        return Ok(None);
    }
    let mut prev_space = false;
    let mut pos = None;
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if *c == '#' && (prev_space || i == 0) {
            break;
        }
        if *c == ':' && chars.get(i + 1).is_none_or(|n| *n == ' ' || *n == '\t') {
            pos = Some(i);
            break;
        }
        prev_space = *c == ' ' || *c == '\t';
    }
    let Some(i) = pos else { return Ok(None) };
    let key: String = chars
        .iter()
        .take(i)
        .collect::<String>()
        .trim_end()
        .to_string();
    if key.is_empty() {
        return Ok(None);
    }
    if key == "<<" {
        return Err(LexError::new(
            code::YAML_MERGE,
            "Merge keys ('<<') are not allowed.",
            "Write the merged properties out in full.",
            0,
            2,
        ));
    }
    if let Some(e) = reject_indicator(&key, 0) {
        return Err(e);
    }
    Ok(Some(KeySplit {
        key_len: chars_len(&key),
        key,
        rest_offset: i + 1,
    }))
}

#[cfg(test)]
mod line_tests {
    use super::*;
    #[test]
    fn physical_lines_are_lazy() {
        let text = "\n".repeat(100_000);
        let lines = split_lines(&text, &mut Vec::new());
        assert!(std::mem::size_of_val(&lines) < 512);
        assert_eq!(lines.size_hint().0, 0, "eager line collection");
    }
}
