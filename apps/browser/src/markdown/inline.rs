//! Inline Markdown parsing.

use crate::render::escape;

pub(super) fn render(text: &str) -> String {
    let mut html = String::new();
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        if let Some((consumed, token)) = token(rest) {
            html.push_str(&token);
            index += consumed;
        } else {
            let Some(character) = rest.chars().next() else {
                break;
            };
            html.push_str(&escape(&character.to_string()));
            index += character.len_utf8();
        }
    }
    html
}

fn token(rest: &str) -> Option<(usize, String)> {
    if let Some(html) = code_span(rest) {
        return Some(html);
    }
    if let Some(html) = strong(rest) {
        return Some(html);
    }
    if let Some(html) = emphasis(rest) {
        return Some(html);
    }
    link(rest)
}

fn code_span(rest: &str) -> Option<(usize, String)> {
    let content = rest.strip_prefix('`')?;
    let end = content.find('`')?;
    Some((end + 2, format!("<code>{}</code>", escape(&content[..end]))))
}

fn strong(rest: &str) -> Option<(usize, String)> {
    let delimiter = if rest.starts_with("**") {
        "**"
    } else if rest.starts_with("__") {
        "__"
    } else {
        return None;
    };
    let content = rest.strip_prefix(delimiter)?;
    let end = content.find(delimiter)?;
    if end == 0 {
        return None;
    }
    Some((
        end + delimiter.len() * 2,
        format!("<strong>{}</strong>", render(&content[..end])),
    ))
}

fn emphasis(rest: &str) -> Option<(usize, String)> {
    let delimiter = rest
        .chars()
        .next()
        .filter(|value| *value == '*' || *value == '_')?;
    let content = rest.strip_prefix(delimiter)?;
    let end = content.find(delimiter)?;
    if end == 0 {
        return None;
    }
    Some((end + 2, format!("<em>{}</em>", render(&content[..end]))))
}

fn link(rest: &str) -> Option<(usize, String)> {
    let content = rest.strip_prefix('[')?;
    let label_end = content.find("](")?;
    let url_and_rest = &content[label_end + 2..];
    let url_end = closing_parenthesis(url_and_rest)?;
    let label = &content[..label_end];
    let url = &url_and_rest[..url_end];
    let rendered = match safe_url(url) {
        Some(href) => format!("<a href=\"{}\">{}</a>", escape(href), render(label)),
        None => render(label),
    };
    Some((label_end + 2 + url_end + 2, rendered))
}

fn closing_parenthesis(text: &str) -> Option<usize> {
    let mut depth = 0;
    for (index, character) in text.char_indices() {
        match character {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(index),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn safe_url(url: &str) -> Option<&str> {
    let url = url.trim();
    if url.is_empty() || unsafe_scheme(url) {
        return None;
    }
    (allowed_url(url) || !scheme_like(url)).then_some(url)
}

fn unsafe_scheme(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["javascript:", "vbscript:", "data:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

fn allowed_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || relative(url)
}

fn relative(url: &str) -> bool {
    url.starts_with('/') || url.starts_with('#') || url.starts_with('.')
}

fn scheme_like(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower
        .split(['/', '#', '?'])
        .next()
        .is_some_and(|head| head.contains(':'))
}
