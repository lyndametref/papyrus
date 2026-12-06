//! Markdown-to-HTML conversion for displayed prose fields.

mod blocks;
mod inline;
mod table;

#[cfg(test)]
mod tests;

/// Converts one Markdown prose field to HTML, escaping raw HTML.
#[must_use]
pub fn to_html(source: &str) -> String {
    blocks::convert(source)
}
