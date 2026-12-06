//! Rendering the shared list page and the shared not-found page.

use papyrus_core::model::RecordModel;

use crate::descriptor::Descriptor;
use crate::rows::{Row, RowKind};

const PAGE: &str = include_str!("../assets/page.html");
const STYLESHEET: &str = include_str!("../assets/app.css");
const SCRIPT: &str = include_str!("../assets/app.js");
const NOT_FOUND: &str = "<header class=\"surface-header\"><h1>Page not found</h1></header><p>The requested page does not exist.</p>";

/// Returns the bundled stylesheet.
#[must_use]
pub fn stylesheet() -> &'static str {
    STYLESHEET
}

/// Returns the bundled group-toggle script.
#[must_use]
pub fn script() -> &'static str {
    SCRIPT
}

/// Renders the list page for one descriptor, its rows, and the expanded groups.
#[must_use]
pub fn list(descriptor: &Descriptor, rows: &[Row], expanded: &[String]) -> String {
    let mut content = format!(
        "<header class=\"surface-header\"><h1>{}</h1><p class=\"summary\">{}</p></header>{}",
        escape(&descriptor.plural),
        escape(&descriptor.summary),
        table(descriptor, rows, expanded)
    );
    if descriptor.model == RecordModel::Grouped {
        content.push_str("<script src=\"/assets/app.js\" defer></script>");
    }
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

/// Renders the shared bad-request page naming the rejected field and reason.
#[must_use]
pub fn bad_request(field: &str, reason: &str) -> String {
    page(
        "Bad request — Papyrus",
        &format!(
            "<header class=\"surface-header\"><h1>Bad request</h1></header><p>The {} is invalid: {}.</p>",
            escape(field),
            escape(reason)
        ),
    )
}

/// Wraps one page body in the shared page template.
///
/// Every `{{name}}` placeholder is substituted in one pass, so a substituted
/// value that itself contains a placeholder token is never re-scanned.
pub(crate) fn page(title: &str, content: &str) -> String {
    let title = escape(title);
    let mut rendered = String::with_capacity(PAGE.len() + title.len() + content.len());
    let mut rest = PAGE;
    while let Some(start) = rest.find("{{") {
        rendered.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            break;
        };
        match &after[..end] {
            "TITLE" => rendered.push_str(&title),
            "CONTENT" => rendered.push_str(content),
            _ => rendered.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 2..];
    }
    rendered.push_str(rest);
    rendered
}

fn table(descriptor: &Descriptor, rows: &[Row], expanded: &[String]) -> String {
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
    let known = known_expansion(rows, expanded);
    let body = rows
        .iter()
        .map(|row| match &row.kind {
            RowKind::Plain => row_html(descriptor, row),
            RowKind::Group => group_row_html(descriptor, row, &known),
            RowKind::Member { group } => member_row_html(descriptor, row, group, &known),
        })
        .collect::<String>();
    format!(
        "<table class=\"record-list\"><thead><tr>{headers}</tr></thead><tbody>{body}</tbody></table>"
    )
}

/// Drops every requested value that names no group in the current list.
fn known_expansion(rows: &[Row], expanded: &[String]) -> Vec<String> {
    let groups = rows
        .iter()
        .filter(|row| matches!(row.kind, RowKind::Group))
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    expanded
        .iter()
        .filter(|value| groups.contains(&value.as_str()))
        .cloned()
        .collect()
}

fn row_html(descriptor: &Descriptor, row: &Row) -> String {
    let cells = row_cells(descriptor, row);
    format!(
        "<tr class=\"record-row\" data-id=\"{}\"><td class=\"id\">{}</td>{cells}</tr>",
        escape(&row.id),
        escape(&row.id)
    )
}

fn group_row_html(descriptor: &Descriptor, row: &Row, expanded: &[String]) -> String {
    let is_expanded = is_expanded(expanded, &row.id);
    let href = toggle_href(descriptor, &row.id, expanded, is_expanded);
    let toggle = format!(
        "<a class=\"group-toggle\" href=\"{}\" data-group=\"{}\" aria-expanded=\"{}\">{}</a>",
        escape(&href),
        escape(&row.id),
        expanded_state(is_expanded),
        escape(&row.id)
    );
    let cells = row_cells(descriptor, row);
    format!(
        "<tr class=\"record-row group-row\" data-id=\"{}\"><td class=\"id\">{toggle}</td>{cells}</tr>",
        escape(&row.id)
    )
}

fn member_row_html(descriptor: &Descriptor, row: &Row, group: &str, expanded: &[String]) -> String {
    let hidden = if is_expanded(expanded, group) {
        ""
    } else {
        " hidden"
    };
    let cells = row_cells(descriptor, row);
    format!(
        "<tr class=\"record-row member-row\" data-id=\"{}\" data-group=\"{}\"{}><td class=\"id\">{}</td>{cells}</tr>",
        escape(&row.id),
        escape(group),
        hidden,
        escape(&row.id)
    )
}

fn row_cells(descriptor: &Descriptor, row: &Row) -> String {
    let labels = row
        .labels
        .as_deref()
        .filter(|labels| !labels.is_empty())
        .map_or_else(String::new, labels_html);
    let title = format!("<td class=\"title\">{}{labels}</td>", escape(&row.title));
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
        "{title}<td class=\"status\">{}</td>{slots}",
        escape(&row.status)
    )
}

fn is_expanded(expanded: &[String], group: &str) -> bool {
    expanded.iter().any(|value| value == group)
}

fn expanded_state(is_expanded: bool) -> &'static str {
    if is_expanded { "true" } else { "false" }
}

fn toggle_href(
    descriptor: &Descriptor,
    group: &str,
    expanded: &[String],
    is_expanded: bool,
) -> String {
    let mut groups: Vec<&str> = expanded
        .iter()
        .map(String::as_str)
        .filter(|value| *value != group)
        .collect();
    if !is_expanded {
        groups.push(group);
    }
    let mut href = format!("/types/{}/records", descriptor.slug);
    if !groups.is_empty() {
        href.push('?');
        let parameters = groups
            .iter()
            .map(|value| format!("expanded={value}"))
            .collect::<Vec<_>>();
        href.push_str(&parameters.join("&"));
    }
    href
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
    use super::{escape, humanize, page};

    #[test]
    fn should_escape_html_text() {
        assert_eq!(escape("<b>&\"'</b>"), "&lt;b&gt;&amp;&quot;&#39;&lt;/b&gt;");
    }

    #[test]
    fn should_humanize_a_slot_key() {
        assert_eq!(humanize("review_date"), "Review Date");
        assert_eq!(humanize("owner"), "Owner");
    }

    #[test]
    fn should_not_rescan_a_substituted_value() {
        let html = page("{{CONTENT}}", "<p>body</p>");
        assert!(html.contains("<title>{{CONTENT}}</title>"), "{html}");
        assert_eq!(html.matches("<p>body</p>").count(), 1, "{html}");
    }
}
