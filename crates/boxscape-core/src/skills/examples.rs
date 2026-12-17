//! Example metadata: the leading `# title:`, `# description:`, `# tags:` (and optional `# expect:`)
//! comment block of an example file (contracts/skill-format.md rule 6).

/// The parsed header of an example file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Short unique title.
    pub title: String,
    /// One or two sentences.
    pub description: String,
    /// Sorted, deduplicated, lowercase tags (1 to 8).
    pub tags: Vec<String>,
    /// Diagnostic codes the file must produce, sorted.
    pub expect: Vec<String>,
}

fn list(value: &str) -> Vec<String> {
    let mut items: Vec<String> = value
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    items.sort();
    items.dedup();
    items
}

/// Parses the header of an example file.
///
/// # Errors
/// A message naming the missing or invalid field.
pub fn parse_header(text: &str) -> Result<Header, String> {
    let (mut title, mut description, mut tags, mut expect) = (None, None, None, Vec::new());
    for line in text.lines() {
        let Some(comment) = line.strip_prefix('#') else {
            break;
        };
        let comment = comment.trim();
        if let Some(v) = comment.strip_prefix("title:") {
            title = Some(v.trim().to_string());
        } else if let Some(v) = comment.strip_prefix("description:") {
            description = Some(v.trim().to_string());
        } else if let Some(v) = comment.strip_prefix("tags:") {
            tags = Some(list(v));
        } else if let Some(v) = comment.strip_prefix("expect:") {
            expect = list(v);
        }
    }
    let title = title
        .filter(|t| !t.is_empty())
        .ok_or("missing `# title:` header line")?;
    let description = description
        .filter(|t| !t.is_empty())
        .ok_or("missing `# description:` header line")?;
    let tags = tags
        .filter(|t| !t.is_empty())
        .ok_or("missing `# tags:` header line")?;
    if tags.len() > 8 {
        return Err("`# tags:` lists more than 8 tags".into());
    }
    if let Some(bad) = tags.iter().find(|t| {
        t.is_empty()
            || !t
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }) {
        return Err(format!(
            "tag `{bad}` must be lowercase letters, digits and hyphens"
        ));
    }
    Ok(Header {
        title,
        description,
        tags,
        expect,
    })
}
