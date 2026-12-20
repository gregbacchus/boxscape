//! Indentation-driven parser producing a [`Node`] tree and every diagnostic in one pass.

use crate::diag::{Diagnostic, Location, code};
use crate::limits::{Budget, Limits};

use super::lexer::{
    LexError, Line, Tok, is_seq_item, lex_value, seq_item_offset, split_key, split_lines,
};
use super::node::{Entry, Kind, Node, Span, Style};

/// The result of parsing: a tree (possibly partial) and all diagnostics.
#[derive(Debug, Clone)]
pub struct Parsed {
    /// The document tree; `Kind::Null` when nothing could be parsed.
    pub node: Node,
    /// Every problem found, in deterministic order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Parses `bytes` with a fresh work budget taken from `limits`.
#[must_use]
pub fn parse(bytes: &[u8], limits: &Limits) -> Parsed {
    let mut budget = Budget::new(limits.work);
    parse_with(bytes, limits, &mut budget)
}

/// Parses `bytes`, spending from a caller-provided budget (so later passes share it).
#[must_use]
pub fn parse_with(bytes: &[u8], limits: &Limits, budget: &mut Budget) -> Parsed {
    parse_document(bytes, limits, budget, true)
}

pub(crate) fn parse_document(
    bytes: &[u8],
    limits: &Limits,
    budget: &mut Budget,
    keep_comments: bool,
) -> Parsed {
    let mut diags = Vec::new();
    if let Some(d) = limits.check_size(bytes.len()) {
        return Parsed {
            node: Node::null(),
            diagnostics: vec![d],
        };
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => {
            let valid = bytes.get(..e.valid_up_to()).unwrap_or(&[]);
            let line = valid.split(|b| *b == b'\n').count();
            let col = valid.iter().rev().take_while(|b| **b != b'\n').count() + 1;
            diags.push(
                Diagnostic::coded(code::SYNTAX_ENCODING, "The document is not valid UTF-8.")
                    .with_hint("Save the file as UTF-8.")
                    .at(Location::new("")
                        .with_pos(u32::try_from(line).ok(), u32::try_from(col).ok())),
            );
            return Parsed {
                node: Node::null(),
                diagnostics: diags,
            };
        }
    };
    let text = if let Some(rest) = text.strip_prefix('\u{feff}') {
        diags.push(
            Diagnostic::coded(
                code::SYNTAX_BOM,
                "A byte-order mark was found at the start of the file.",
            )
            .with_hint("Save the file without a BOM.")
            .at(Location::new("").with_pos(Some(1), Some(1))),
        );
        rest
    } else {
        text
    };
    let lines = split_lines(text, &mut diags);
    let mut p = Parser {
        lines: lines.peekable(),
        diags,
        limits,
        budget,
        path: Vec::new(),
        depth: 0,
        stop: false,
        pending: Vec::new(),
        keep_comments,
    };
    let node = p.document();
    let mut diagnostics = p.diags;
    crate::diag::sort_diagnostics(&mut diagnostics);
    Parsed { node, diagnostics }
}

struct Parser<'b, I: Iterator> {
    lines: std::iter::Peekable<I>,
    diags: Vec<Diagnostic>,
    limits: &'b Limits,
    budget: &'b mut Budget,
    path: Vec<String>,
    depth: usize,
    stop: bool,
    pending: Vec<String>,
    keep_comments: bool,
}

fn col_u32(n: usize) -> u32 {
    u32::try_from(n + 1).unwrap_or(u32::MAX)
}

fn len_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl<'a, I: Iterator<Item = Line<'a>>> Parser<'_, I> {
    fn here(&self, no: u32, col: usize, len: usize) -> Location {
        Location {
            path: self.path.join("."),
            id: None,
            line: Some(no),
            column: Some(col_u32(col)),
            length: Some(len_u32(len)),
        }
    }

    fn report(&mut self, d: Diagnostic) {
        self.diags.push(d);
    }

    fn lex_report(&mut self, e: &LexError, no: u32, base_col: usize) {
        let loc = self.here(no, base_col + e.offset, e.length);
        let d = Diagnostic::coded(e.code, e.message.clone())
            .with_hint(e.hint.clone())
            .at(loc);
        self.report(d);
    }

    fn spend(&mut self, n: u64) {
        if let Some(d) = self.budget.spend(n) {
            self.report(d);
            self.stop = true;
        }
    }

    /// Skips blank lines, collecting full-line comments into `pending`.
    fn skip_trivia(&mut self) {
        while let Some(l) = self.lines.peek() {
            if l.blank {
                self.lines.next();
            } else if let Some(c) = l.text.strip_prefix('#') {
                if self.keep_comments {
                    self.pending.push(c.trim_end().to_string());
                }
                self.lines.next();
            } else {
                break;
            }
            self.spend(1);
        }
    }

    fn peek(&mut self) -> Option<Line<'a>> {
        if self.stop {
            return None;
        }
        self.skip_trivia();
        if self.stop {
            return None;
        }
        let line = self.lines.peek().cloned()?;
        if line.tab {
            let loc = self.here(line.no, line.col, 1);
            self.report(
                Diagnostic::coded(code::SYNTAX_TAB, "Tabs are not allowed for indentation.")
                    .with_hint("Indent with 2 spaces.")
                    .at(loc),
            );
            if let Some(slot) = self.lines.peek_mut() {
                slot.tab = false;
            }
        }
        Some(Line { tab: false, ..line })
    }

    fn document(&mut self) -> Node {
        self.skip_trivia();
        while let Some(l) = self.lines.peek().cloned() {
            if l.indent == 0 && l.text.starts_with('%') {
                let loc = self.here(l.no, 0, l.text.chars().count());
                self.report(
                    Diagnostic::coded(code::YAML_DIRECTIVE, "YAML directives are not allowed.")
                        .with_hint("Remove the directive line.")
                        .at(loc),
                );
                self.lines.next();
                self.skip_trivia();
            } else {
                break;
            }
        }
        if let Some(l) = self.lines.peek() {
            if l.indent == 0 && (l.text == "---" || l.text.starts_with("--- ")) {
                self.lines.next();
            }
        }
        let mut root = match self.peek() {
            None => Node::null(),
            Some(first) => self.block(first.indent),
        };
        // Anything left over is misplaced.
        while let Some(l) = self.peek() {
            if l.indent == 0 && (l.text == "---" || l.text == "..." || l.text.starts_with("--- ")) {
                let loc = self.here(l.no, 0, 3);
                self.report(
                    Diagnostic::coded(code::YAML_MULTIDOC, "Multiple documents are not allowed.")
                        .with_hint("Keep one document per file.")
                        .at(loc),
                );
                break;
            }
            let loc = self.here(l.no, l.col, l.text.chars().count());
            self.report(
                Diagnostic::coded(
                    code::SYNTAX_INDENT,
                    "Unexpected content; the indentation does not match any open block.",
                )
                .with_hint("Align this line with its siblings (2 spaces per level).")
                .at(loc),
            );
            self.lines.next();
        }
        self.skip_trivia();
        root.footer = std::mem::take(&mut self.pending);
        root
    }

    fn enter(&mut self, line: &Line<'a>) -> bool {
        self.depth += 1;
        if let Some(d) = self.limits.check_depth(self.depth) {
            let d = d.at(self.here(line.no, line.col, 1));
            self.report(d);
            self.stop = true;
            return false;
        }
        true
    }

    fn block(&mut self, indent: usize) -> Node {
        let Some(line) = self.peek() else {
            return Node::null();
        };
        if !self.enter(&line) {
            self.depth -= 1;
            return Node::null();
        }
        let node = if is_seq_item(line.text) {
            self.seq(indent)
        } else {
            match split_key(line.text) {
                Err(e) => {
                    self.lex_report(&e, line.no, line.col);
                    self.skip_line_and_children(indent);
                    Node::null()
                }
                Ok(Some(_)) => self.map(indent),
                Ok(None) => self.scalar_line(&line),
            }
        };
        self.depth -= 1;
        node
    }

    fn skip_line_and_children(&mut self, indent: usize) {
        self.lines.next();
        while let Some(l) = self.lines.peek() {
            if l.blank || l.indent > indent {
                self.lines.next();
            } else {
                break;
            }
        }
    }

    fn scalar_line(&mut self, line: &Line<'a>) -> Node {
        self.lines.next();
        self.value_node(
            line,
            line.text,
            line.col,
            line.indent.saturating_sub(1),
            true,
        )
    }

    fn unexpected_indent(&mut self, line: &Line<'a>, indent: usize) {
        let loc = self.here(line.no, line.col, 1);
        self.report(
            Diagnostic::coded(code::SYNTAX_INDENT, "Unexpected indentation.")
                .with_hint("Indent children by exactly 2 spaces under their parent key or '- '.")
                .at(loc),
        );
        self.skip_line_and_children(indent);
    }

    fn seq(&mut self, indent: usize) -> Node {
        let mut items = Vec::new();
        let start = self.lines.peek().map_or(0, |l| l.no);
        while let Some(line) = self.peek() {
            if line.indent < indent {
                break;
            }
            if line.indent > indent {
                self.unexpected_indent(&line, indent);
                continue;
            }
            if !is_seq_item(line.text) {
                break;
            }
            self.spend(1);
            let leading = std::mem::take(&mut self.pending);
            self.path.push(items.len().to_string());
            let mut item = self.seq_item(&line, indent);
            self.path.pop();
            let mut all = leading;
            all.append(&mut item.leading);
            item.leading = all;
            items.push(item);
        }
        let mut n = Node::seq(items);
        n.span = Span {
            line: start,
            column: 1,
            length: 1,
        };
        n
    }

    fn seq_item(&mut self, line: &Line<'a>, indent: usize) -> Node {
        let off = seq_item_offset(line.text);
        let rest: String = line.text.chars().skip(off).collect();
        let trimmed = rest.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            let trailing = trimmed.strip_prefix('#').map(|c| c.trim_end().to_string());
            self.lines.next();
            let mut node = match self.peek() {
                Some(next) if next.indent > indent => self.block(next.indent),
                _ => Node::null(),
            };
            node.trailing = node.trailing.take().or(trailing);
            return node;
        }
        // Virtualize: the content after "- " becomes a line of its own.
        let virt_col = line.col + off;
        let raw_rest = line
            .text
            .char_indices()
            .nth(off)
            .map_or("", |(i, _)| line.text.get(i..).unwrap_or(""));
        if let Some(slot) = self.lines.peek_mut() {
            *slot = Line {
                no: line.no,
                indent: line.indent + off,
                col: virt_col,
                raw: line.raw,
                text: raw_rest,
                blank: false,
                tab: false,
            };
        }
        let inner_indent = line.indent + off;
        let _ = indent;
        self.block(inner_indent)
    }

    fn map(&mut self, indent: usize) -> Node {
        let mut entries: Vec<Entry> = Vec::new();
        let start = self.lines.peek().map_or(0, |l| l.no);
        while let Some(line) = self.peek() {
            if line.indent < indent {
                break;
            }
            if line.indent > indent {
                self.unexpected_indent(&line, indent);
                continue;
            }
            if indent == 0
                && (line.text == "---" || line.text == "..." || line.text.starts_with("--- "))
            {
                break;
            }
            if is_seq_item(line.text) {
                let loc = self.here(line.no, line.col, 1);
                self.report(
                    Diagnostic::coded(
                        code::SYNTAX_INDENT,
                        "A sequence item appears where a 'key: value' entry is expected.",
                    )
                    .with_hint("Indent the list under its key, or add a key.")
                    .at(loc),
                );
                self.skip_line_and_children(indent);
                continue;
            }
            let split = match split_key(line.text) {
                Ok(Some(s)) => s,
                Ok(None) => {
                    let loc = self.here(line.no, line.col, line.text.chars().count());
                    self.report(
                        Diagnostic::coded(code::SYNTAX_INDENT, "Expected 'key: value'.")
                            .with_hint(
                                "Write mapping entries as 'key: value' (a space after the colon).",
                            )
                            .at(loc),
                    );
                    self.skip_line_and_children(indent);
                    continue;
                }
                Err(e) => {
                    self.lex_report(&e, line.no, line.col);
                    self.skip_line_and_children(indent);
                    continue;
                }
            };
            self.spend(1);
            let leading = std::mem::take(&mut self.pending);
            let key_span = Span {
                line: line.no,
                column: col_u32(line.col),
                length: len_u32(split.key_len),
            };
            self.path.push(split.key.clone());
            let rest: String = line.text.chars().skip(split.rest_offset).collect();
            let mut value = self.entry_value(&line, indent, &rest, line.col + split.rest_offset);
            self.path.pop();
            value.leading.splice(0..0, leading);
            if let Some(first) = entries.iter().find(|e| e.key == split.key) {
                let related = Location::new(split.key.clone())
                    .with_pos(Some(first.key_span.line), Some(first.key_span.column));
                let d = Diagnostic::coded(
                    code::YAML_DUPLICATE_KEY,
                    format!("Duplicate key '{}'.", split.key),
                )
                .with_hint("Remove or rename one of the entries.")
                .at(self.here(line.no, line.col, split.key_len))
                .related(related);
                self.report(d);
                continue;
            }
            if self.limits.check_string(split.key.len()).is_some() {
                let d = self.limits.check_string(split.key.len());
                if let Some(d) = d {
                    self.report(d.at(self.here(line.no, line.col, split.key_len)));
                }
            }
            entries.push(Entry {
                key: split.key,
                key_span,
                value,
            });
        }
        let mut n = Node::map(entries);
        n.span = Span {
            line: start,
            column: 1,
            length: 1,
        };
        n
    }

    fn entry_value(&mut self, line: &Line<'a>, indent: usize, rest: &str, rest_col: usize) -> Node {
        self.lines.next();
        let trimmed = rest.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            let trailing = trimmed.strip_prefix('#').map(|c| c.trim_end().to_string());
            let mut node = match self.peek() {
                Some(next) if next.indent > indent => self.block(next.indent),
                Some(next) if next.indent == indent && is_seq_item(next.text) => self.seq(indent),
                _ => {
                    let mut n = Node::null();
                    n.span = Span {
                        line: line.no,
                        column: col_u32(rest_col),
                        length: 0,
                    };
                    n
                }
            };
            node.trailing = node.trailing.take().or(trailing);
            return node;
        }
        self.value_node(line, rest, rest_col, indent, false)
    }

    /// Builds a node from the value text of one line (scalar, flow pair, or block scalar).
    fn value_node(
        &mut self,
        line: &Line<'a>,
        text: &str,
        col: usize,
        parent_indent: usize,
        is_bare: bool,
    ) -> Node {
        let _ = is_bare;
        let lead_ws = text.chars().take_while(|c| c.is_whitespace()).count();
        let vcol = col + lead_ws;
        match lex_value(text, col) {
            Err(e) => {
                self.lex_report(&e, line.no, 0);
                let mut n = Node::null();
                n.invalid = true;
                n.span = Span {
                    line: line.no,
                    column: col_u32(vcol),
                    length: 1,
                };
                n
            }
            Ok((tok, comment)) => {
                let mut node = match tok {
                    Tok::Empty => Node::null(),
                    Tok::EmptyMap => Node::map(Vec::new()),
                    Tok::Scalar(v, style) => {
                        if let Some(d) = self.limits.check_string(v.len()) {
                            let loc = self.here(line.no, vcol, v.chars().count());
                            self.report(d.at(loc));
                        }
                        self.spend(1 + (v.len() / 64) as u64);
                        let len = v.chars().count();
                        let mut n = Node::raw(v);
                        if let Kind::Scalar { style: s, .. } = &mut n.kind {
                            *s = style;
                        }
                        n.span = Span {
                            line: line.no,
                            column: col_u32(vcol),
                            length: len_u32(len),
                        };
                        n
                    }
                    Tok::Flow(items) => {
                        let nodes = items
                            .into_iter()
                            .map(|(v, style)| {
                                let mut n = Node::raw(v);
                                if let Kind::Scalar { style: s, .. } = &mut n.kind {
                                    *s = style;
                                }
                                n.span = Span {
                                    line: line.no,
                                    column: col_u32(vcol),
                                    length: 1,
                                };
                                n
                            })
                            .collect();
                        Node::flow(nodes)
                    }
                    Tok::Block(chomp) => self.block_scalar(line, chomp, parent_indent),
                };
                if node.span.line == 0 {
                    node.span = Span {
                        line: line.no,
                        column: col_u32(vcol),
                        length: 1,
                    };
                }
                node.trailing = comment;
                node
            }
        }
    }

    fn block_scalar(&mut self, line: &Line<'a>, chomp: char, parent_indent: usize) -> Node {
        let mut value = String::new();
        let mut block_indent = None;
        let mut end = 0;
        while let Some(l) = self.lines.peek() {
            if !l.blank {
                let bi = block_indent.unwrap_or(l.indent);
                if l.indent <= parent_indent || l.indent < bi {
                    break;
                }
                block_indent = Some(bi);
            }
            let start = value.len();
            if let Some(indent) = block_indent {
                if l.blank {
                    value.extend(l.raw.chars().skip(indent));
                } else {
                    value.push_str(l.raw.get(indent..).unwrap_or_default());
                }
            }
            if value.len() > start {
                end = value.len();
            }
            value.push('\n');
            self.lines.next();
        }
        // Keep internal newlines. Empty blocks have no final newline in any mode.
        if end == 0 || chomp == '-' {
            value.truncate(end);
        } else if chomp != '+' {
            value.truncate(end + 1);
        }
        self.spend(1 + (value.len() / 64) as u64);
        if let Some(d) = self.limits.check_string(value.len()) {
            let loc = self.here(line.no, line.col, 1);
            self.report(d.at(loc));
        }
        let mut n = Node::raw(value);
        if let Kind::Scalar { style, .. } = &mut n.kind {
            *style = Style::Literal;
        }
        n.span = Span {
            line: line.no,
            column: col_u32(line.col),
            length: 1,
        };
        n
    }
}
