//! Block-level Markdown parsing.

use super::{inline, table};
use crate::render::escape;

pub(super) fn convert(source: &str) -> String {
    let lines = source.lines().collect::<Vec<_>>();
    blocks(&lines)
}

fn blocks(lines: &[&str]) -> String {
    let mut html = String::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if line.trim().is_empty() {
            index += 1;
        } else if let Some(fence) = opening_fence(line) {
            let (block, next) = code_block(lines, index, fence);
            html.push_str(&block);
            index = next;
        } else if let Some((level, text)) = heading(line) {
            html.push_str(&format!("<h{level}>{}</h{level}>", inline::render(text)));
            index += 1;
        } else if line.trim_start().starts_with('>') {
            let (block, next) = blockquote(lines, index);
            html.push_str(&block);
            index = next;
        } else if table::starts(lines, index) {
            let (block, next) = table::render(lines, index);
            html.push_str(&block);
            index = next;
        } else if let Some((ordered, _)) = list_item(line) {
            let (block, next) = list(lines, index, ordered);
            html.push_str(&block);
            index = next;
        } else {
            let (block, next) = paragraph(lines, index);
            html.push_str(&block);
            index = next;
        }
    }
    html
}

fn opening_fence(line: &str) -> Option<char> {
    let trimmed = line.trim_start();
    let character = trimmed.chars().next()?;
    if character != '`' && character != '~' {
        return None;
    }
    let count = trimmed
        .chars()
        .take_while(|value| *value == character)
        .count();
    (count >= 3).then_some(character)
}

fn closing_fence(line: &str, character: char) -> bool {
    let trimmed = line.trim();
    trimmed.chars().count() >= 3 && trimmed.chars().all(|value| value == character)
}

fn code_block(lines: &[&str], start: usize, character: char) -> (String, usize) {
    let mut body = String::new();
    let mut index = start + 1;
    while index < lines.len() {
        if closing_fence(lines[index], character) {
            index += 1;
            break;
        }
        body.push_str(lines[index]);
        body.push('\n');
        index += 1;
    }
    (format!("<pre><code>{}</code></pre>", escape(&body)), index)
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|value| *value == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &trimmed[level..];
    rest.starts_with(' ').then(|| (level, rest.trim()))
}

fn blockquote(lines: &[&str], start: usize) -> (String, usize) {
    let mut inner = Vec::new();
    let mut index = start;
    while index < lines.len() {
        let Some(rest) = lines[index].trim_start().strip_prefix('>') else {
            break;
        };
        inner.push(rest.strip_prefix(' ').unwrap_or(rest));
        index += 1;
    }
    (
        format!("<blockquote>{}</blockquote>", blocks(&inner)),
        index,
    )
}

fn list_item(line: &str) -> Option<(bool, &str)> {
    let trimmed = line.trim_start();
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((false, rest));
        }
    }
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let rest = &trimmed[digits..];
    rest.strip_prefix(". ").map(|text| (true, text))
}

fn list(lines: &[&str], start: usize, ordered: bool) -> (String, usize) {
    let tag = if ordered { "ol" } else { "ul" };
    let mut items = String::new();
    let mut index = start;
    while index < lines.len() {
        let Some((item_ordered, text)) = list_item(lines[index]) else {
            break;
        };
        if item_ordered != ordered {
            break;
        }
        items.push_str(&format!("<li>{}</li>", inline::render(text)));
        index += 1;
    }
    (format!("<{tag}>{items}</{tag}>"), index)
}

fn paragraph(lines: &[&str], start: usize) -> (String, usize) {
    let mut text = String::new();
    let mut index = start;
    while index < lines.len() {
        let line = lines[index];
        if line.trim().is_empty() || starts_block(lines, index) {
            break;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(line.trim());
        index += 1;
    }
    (format!("<p>{}</p>", inline::render(&text)), index)
}

fn starts_block(lines: &[&str], index: usize) -> bool {
    let line = lines[index];
    opening_fence(line).is_some()
        || heading(line).is_some()
        || line.trim_start().starts_with('>')
        || table::starts(lines, index)
        || list_item(line).is_some()
}
