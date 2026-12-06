//! Rendering the Markdown single-record view.

use papyrus_core::document::{DocumentRecord, FieldValue, Member, Section};

use crate::index::RecordIndex;
use crate::markdown;
use crate::render::{escape, page};
use crate::rows::yaml_text;

/// Renders the shared single-record page for one Markdown document record.
#[must_use]
pub fn record(record: &DocumentRecord, index: &RecordIndex) -> String {
    let mut content = header(record);
    content.push_str(&references(record, index));
    content.push_str(&fields(record, index));
    content.push_str(&unknown(record));
    content.push_str(&group_link(record, index));
    content.push_str(&members(record, index));
    page(&format!("{} — Papyrus", record.title), &content)
}

fn header(record: &DocumentRecord) -> String {
    let mut html = format!(
        "<header class=\"surface-header\"><h1>{}</h1></header><dl class=\"record-metadata\">",
        escape(&record.title)
    );
    metadata(&mut html, "ID", &escape(&record.id));
    metadata(
        &mut html,
        "Status",
        &escape(record.status.as_deref().unwrap_or_default()),
    );
    metadata(&mut html, "Labels", &labels(&record.labels));
    metadata(
        &mut html,
        "Created",
        &escape(record.created_date.as_deref().unwrap_or_default()),
    );
    metadata(
        &mut html,
        "Updated",
        &escape(record.updated_date.as_deref().unwrap_or_default()),
    );
    html.push_str("</dl>");
    html
}

fn metadata(html: &mut String, name: &str, value: &str) {
    html.push_str(&format!("<dt>{name}</dt><dd>{value}</dd>"));
}

fn labels(labels: &[String]) -> String {
    labels
        .iter()
        .map(|label| format!("<span class=\"label\">{}</span>", escape(label)))
        .collect()
}

fn references(record: &DocumentRecord, index: &RecordIndex) -> String {
    let items = record
        .references
        .iter()
        .map(|value| reference_item(value, index))
        .collect::<String>();
    format!("<details class=\"references\"><summary>References</summary><ul>{items}</ul></details>")
}

fn reference_item(value: &str, index: &RecordIndex) -> String {
    format!("<li>{}</li>", reference(value, index))
}

/// Renders one reference as a local link when it resolves and as text otherwise.
fn reference(value: &str, index: &RecordIndex) -> String {
    match index.resolve(value) {
        Some((id, _)) => anchor(id, value),
        None => escape(value),
    }
}

fn anchor(id: &str, label: &str) -> String {
    format!("<a href=\"/records/{}\">{}</a>", escape(id), escape(label))
}

fn fields(record: &DocumentRecord, index: &RecordIndex) -> String {
    record
        .sections
        .iter()
        .map(|section| section_html(section, index))
        .collect()
}

fn section_html(section: &Section, index: &RecordIndex) -> String {
    format!(
        "<section class=\"record-field\"><h2>{}</h2>{}</section>",
        escape(&section.heading),
        field_value(&section.value, index)
    )
}

fn field_value(value: &FieldValue, index: &RecordIndex) -> String {
    match value {
        FieldValue::Empty => String::new(),
        FieldValue::Text(text) => markdown::to_html(text),
        FieldValue::List(items) => list_html(items, index),
    }
}

fn list_html(items: &[String], index: &RecordIndex) -> String {
    let items = items
        .iter()
        .map(|item| format!("<li>{}</li>", reference(item, index)))
        .collect::<String>();
    format!("<ul>{items}</ul>")
}

fn unknown(record: &DocumentRecord) -> String {
    if record.unknown.is_empty() {
        return String::new();
    }
    let mut html = String::from(
        "<section class=\"unknown-metadata\"><h2>Additional metadata</h2><dl class=\"record-metadata\">",
    );
    for (key, value) in &record.unknown {
        metadata(&mut html, &escape(key), &escape(&yaml_text(value)));
    }
    html.push_str("</dl></section>");
    html
}

fn group_link(record: &DocumentRecord, index: &RecordIndex) -> String {
    let Some(group) = &record.group else {
        return String::new();
    };
    format!(
        "<p class=\"group-link\">Group: {}</p>",
        reference(group, index)
    )
}

fn members(record: &DocumentRecord, index: &RecordIndex) -> String {
    let Some(members) = &record.members else {
        return String::new();
    };
    let items = members
        .iter()
        .map(|member| member_item(member, index))
        .collect::<String>();
    format!(
        "<section class=\"record-members\"><h2>Members</h2><ul class=\"member-list\">{items}</ul></section>"
    )
}

fn member_item(member: &Member, index: &RecordIndex) -> String {
    format!(
        "<li data-member=\"{}\">{} <span class=\"member-title\">{}</span></li>",
        escape(&member.id),
        reference(&member.id, index),
        escape(&member.title)
    )
}
