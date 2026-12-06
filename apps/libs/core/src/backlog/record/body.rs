//! Reading the description and numbered criteria from a record body.

use super::Criterion;

/// Returns the text under the `Description` heading, if present.
pub(crate) fn description(body: &str) -> Option<String> {
    text_between(body, Some("Description"), Some("Acceptance criteria"))
}

/// Returns the text under one level-two heading, up to the next heading.
pub(crate) fn section(body: &str, name: &str) -> Option<String> {
    text_between(body, Some(name), None)
}

/// Returns the text between two level-two headings.
///
/// A `None` end heading stops at the next level-two heading of any name.
fn text_between(body: &str, name: Option<&str>, end_name: Option<&str>) -> Option<String> {
    let (_, content) = find_heading(body, name, 0)?;
    let end =
        find_heading(body, end_name, content).map_or(body.len(), |(line_start, _)| line_start);
    let text = body[content..end].trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Returns the numbered `- #n` criteria under the `Acceptance criteria` heading.
pub(crate) fn criteria(body: &str) -> Vec<Criterion> {
    let Some((_, content)) = find_heading(body, Some("Acceptance criteria"), 0) else {
        return Vec::new();
    };
    let end = find_heading(body, None, content).map_or(body.len(), |(line_start, _)| line_start);
    body[content..end]
        .lines()
        .filter_map(parse_criterion)
        .collect()
}

fn parse_criterion(line: &str) -> Option<Criterion> {
    let rest = line.trim_start().strip_prefix("- #")?;
    let (number, text) = rest.split_once(char::is_whitespace)?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(Criterion {
        number: number.parse().ok()?,
        text: text.to_owned(),
    })
}

/// Returns the line start and content start of one level-two heading.
///
/// A `None` name matches the next level-two heading of any name.
fn find_heading(body: &str, name: Option<&str>, from: usize) -> Option<(usize, usize)> {
    let mut offset = from;
    for line in body[from..].split_inclusive('\n') {
        let line_start = offset;
        offset += line.len();
        let Some(heading) = super::line_without_eol(line).strip_prefix("## ") else {
            continue;
        };
        if name.is_none_or(|name| heading.trim().eq_ignore_ascii_case(name)) {
            return Some((line_start, offset));
        }
    }
    None
}
