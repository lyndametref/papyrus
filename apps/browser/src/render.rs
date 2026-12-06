//! Rendering the shared list page and the shared not-found page.

use crate::descriptor::Descriptor;
use crate::rows::Row;

const PAGE: &str = include_str!("../assets/page.html");
const STYLESHEET: &str = include_str!("../assets/app.css");
const NOT_FOUND: &str = "<header class=\"surface-header\"><h1>Page not found</h1></header><p>The requested page does not exist.</p>";

/// Returns the bundled stylesheet.
#[must_use]
pub fn stylesheet() -> &'static str {
    STYLESHEET
}

/// Renders the list page for one descriptor and its rows.
#[must_use]
pub fn list(descriptor: &Descriptor, rows: &[Row]) -> String {
    let content = format!(
        "<header class=\"surface-header\"><h1>{}</h1><p class=\"summary\">{}</p></header>{}",
        escape(&descriptor.plural),
        escape(&descriptor.summary),
        table(descriptor, rows)
    );
    page(&format!("{} — Papyrus", descriptor.plural), &content)
}

/// Renders the shared not-found page.
#[must_use]
pub fn not_found() -> String {
    page("Page not found — Papyrus", NOT_FOUND)
}

/// Renders the shared internal-error page.
#[must_use]
pub fn internal_error() -> String {
    page(
        "Internal error — Papyrus",
        "<header class=\"surface-header\"><h1>Internal error</h1></header><p>The page could not be rendered.</p>",
    )
}

fn page(title: &str, content: &str) -> String {
    PAGE.replace("{{TITLE}}", &escape(title))
        .replace("{{CONTENT}}", content)
}

fn table(descriptor: &Descriptor, rows: &[Row]) -> String {
    let mut headers = String::from(
        "<th scope=\"col\" class=\"col-id\">ID</th><th scope=\"col\" class=\"col-title\">Title</th><th scope=\"col\" class=\"col-status\">Status</th>",
    );
    for slot in &descriptor.slots {
        headers.push_str(&format!(
            "<th scope=\"col\" class=\"col-slot\" data-slot=\"{}\">{}</th>",
            escape(slot),
            escape(&humanize(slot))
        ));
    }
    let body = rows
        .iter()
        .map(|row| row_html(descriptor, row))
        .collect::<String>();
    format!(
        "<table class=\"record-list\"><thead><tr>{headers}</tr></thead><tbody>{body}</tbody></table>"
    )
}

fn row_html(descriptor: &Descriptor, row: &Row) -> String {
    let labels = row
        .labels
        .as_deref()
        .filter(|labels| !labels.is_empty())
        .map_or_else(String::new, labels_html);
    let title = format!("<td class=\"title\">{}{}</td>", escape(&row.title), labels);
    let mut slots = String::new();
    for (index, slot) in descriptor.slots.iter().enumerate() {
        let value = row.slots.get(index).map_or("", String::as_str);
        slots.push_str(&format!(
            "<td class=\"slot\" data-slot=\"{}\">{}</td>",
            escape(slot),
            escape(value)
        ));
    }
    format!(
        "<tr class=\"record-row\" data-id=\"{}\"><td class=\"id\">{}</td>{title}<td class=\"status\">{}</td>{slots}</tr>",
        escape(&row.id),
        escape(&row.id),
        escape(&row.status)
    )
}

fn labels_html(labels: &[String]) -> String {
    let items = labels
        .iter()
        .map(|label| format!("<span class=\"label\">{}</span>", escape(label)))
        .collect::<String>();
    format!(" <span class=\"labels\">{items}</span>")
}

fn humanize(key: &str) -> String {
    key.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => format!(
                    "{}{}",
                    first.to_ascii_uppercase(),
                    characters.as_str().to_ascii_lowercase()
                ),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Escapes text for insertion into HTML content or an attribute value.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{escape, humanize};

    #[test]
    fn should_escape_html_text() {
        assert_eq!(escape("<b>&\"'</b>"), "&lt;b&gt;&amp;&quot;&#39;&lt;/b&gt;");
    }

    #[test]
    fn should_humanize_a_slot_key() {
        assert_eq!(humanize("review_date"), "Review Date");
        assert_eq!(humanize("owner"), "Owner");
    }
}
