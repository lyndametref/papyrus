//! Fixed-width cells shared by the frame and the degraded list.

use std::borrow::Cow;

use super::super::state::SelectorState;

const CURSOR_WIDTH: usize = 2;
const MARKER_WIDTH: usize = 3;
const COLUMN_GAP: usize = 1;
const NAME_WIDTH: usize = 22;
const KIND_WIDTH: usize = 12;
const PREFIX_WIDTH: usize = 10;
const LEADER_WIDTH: usize = CURSOR_WIDTH + MARKER_WIDTH + COLUMN_GAP;
const RESET: &str = "\x1b[0m";

/// Builds the table header from the same column widths as a row.
pub(super) fn header_line() -> String {
    let mut line = " ".repeat(LEADER_WIDTH);
    line.push_str(&padded("Name", NAME_WIDTH));
    line.push_str(&padded("Kind", KIND_WIDTH));
    line.push_str(&padded("Prefix", PREFIX_WIDTH));
    line.push_str("Folder");
    line
}

/// Renders a group heading.
pub(super) fn render_heading(text: &str, width: usize, color: bool) -> String {
    let text = clip(text, width);
    if color {
        format!("\x1b[1m{text}{RESET}")
    } else {
        text
    }
}

/// Renders one aligned selector row.
pub(super) fn render_row(state: &SelectorState, index: usize, width: usize, color: bool) -> String {
    let row = &state.rows[index];
    let mut text = row_leader(index == state.cursor, state.selected[index]);
    text.push_str(&padded(&row.name, NAME_WIDTH));
    text.push_str(&padded(&row.kind, KIND_WIDTH));
    text.push_str(&padded(&row.prefix, PREFIX_WIDTH));
    text.push_str(&padded(
        &folder_cell(row.folder.as_str(), row.locked),
        folder_width(width),
    ));
    let text = clip(&text, width);
    if color && index == state.cursor {
        format!("\x1b[7m{text}{RESET}")
    } else {
        text
    }
}

/// Renders one plain degraded-list row.
pub(super) fn plain_row(state: &SelectorState, index: usize, width: usize) -> String {
    let row = &state.rows[index];
    let marker = marker(state.selected[index]);
    let locked = if row.locked { " (locked)" } else { "" };
    clip(
        &format!(
            "{marker} {}{locked} · {} · {} · {}",
            row.name, row.kind, row.prefix, row.folder
        ),
        width,
    )
}

fn row_leader(cursor: bool, selected: bool) -> String {
    let cursor = if cursor { "> " } else { "  " };
    format!("{cursor}{} ", marker(selected))
}

fn marker(selected: bool) -> &'static str {
    if selected { "[x]" } else { "[ ]" }
}

fn folder_cell(folder: &str, locked: bool) -> Cow<'_, str> {
    if locked {
        Cow::Owned(format!("{folder} locked"))
    } else {
        Cow::Borrowed(folder)
    }
}

fn folder_width(width: usize) -> usize {
    width.saturating_sub(LEADER_WIDTH + NAME_WIDTH + KIND_WIDTH + PREFIX_WIDTH)
}

fn padded(text: &str, width: usize) -> String {
    let mut cell = clip(text, width);
    let length = cell.chars().count();
    if length < width {
        cell.push_str(&" ".repeat(width - length));
    }
    cell
}

/// Clips text to a character width with an ellipsis.
pub(super) fn clip(text: &str, width: usize) -> String {
    let length = text.chars().count();
    if length <= width {
        return text.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    if width == 1 {
        return "…".to_owned();
    }
    let mut clipped: String = text.chars().take(width - 1).collect();
    clipped.push('…');
    clipped
}
