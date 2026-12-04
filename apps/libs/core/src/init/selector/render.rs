//! Pure frame rendering for the record-type selector.

mod cells;

use self::cells::{clip, header_line, plain_row, render_heading, render_row};
use super::row::{DisplayLine, display_lines, group_heading};
use super::state::SelectorState;
use super::terminal::Size;

const FOOTER: &str =
    "j/k move · space toggle · a all · n none · enter confirm · ? help · ctrl-c cancel";
const FIXED_LINES: usize = 5;
const CLEAR: &str = "\x1b[H\x1b[2J";

/// Returns how many list lines fit below the fixed frame lines.
#[must_use]
pub fn viewport_height(size: Size) -> usize {
    usize::from(size.rows).saturating_sub(FIXED_LINES)
}

/// Renders one complete selector frame.
///
/// The function is pure: it reads only the supplied state and size and returns
/// the exact bytes to write. Each frame line is drawn with cursor addressing so
/// a full-height frame never scrolls, and the frame has no trailing newline.
#[must_use]
pub fn render(state: &SelectorState, size: Size, color: bool) -> String {
    let lines = frame_lines(state, size, color);
    let mut frame = String::from(CLEAR);
    for (index, line) in lines.iter().enumerate() {
        frame.push_str(&format!("\x1b[{};1H", index + 1));
        frame.push_str(line);
    }
    frame
}

/// Renders the degraded line-based list without control sequences or padding.
#[must_use]
pub fn render_plain(state: &SelectorState, width: usize) -> String {
    let mut lines = vec![clip(
        &format!("Papyrus init · {}", state.project_name),
        width,
    )];
    for item in display_lines(&state.rows) {
        match item {
            DisplayLine::Heading(group) => lines.push(clip(group_heading(group), width)),
            DisplayLine::Row(index) => lines.push(plain_row(state, index, width)),
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn frame_lines(state: &SelectorState, size: Size, color: bool) -> Vec<String> {
    let width = usize::from(size.cols);
    let mut lines = if state.help_open() {
        help_lines(state, width)
    } else {
        selector_lines(state, size, width, color)
    };
    pad_to_height(&mut lines, usize::from(size.rows));
    lines
}

fn selector_lines(state: &SelectorState, size: Size, width: usize, color: bool) -> Vec<String> {
    let mut lines = vec![
        clip(&format!("Papyrus init · {}", state.project_name), width),
        clip(&"─".repeat(width), width),
    ];
    let area = viewport_height(size);
    let display = display_lines(&state.rows);
    let total = display.len();
    let scroll = state.scroll.min(total.saturating_sub(area));
    lines.push(clip(&status_line(state, scroll, area, total), width));
    lines.push(clip(&header_line(), width));
    let visible: Vec<_> = display.iter().skip(scroll).take(area).collect();
    for item in &visible {
        lines.push(match item {
            DisplayLine::Heading(group) => render_heading(group_heading(*group), width, color),
            DisplayLine::Row(index) => render_row(state, *index, width, color),
        });
    }
    lines.resize(
        lines.len() + area.saturating_sub(visible.len()),
        String::new(),
    );
    lines.push(clip(FOOTER, width));
    lines
}

fn status_line(state: &SelectorState, scroll: usize, area: usize, total: usize) -> String {
    let mut status = format!(
        "{} selected · space toggle · enter confirm",
        state.selected_count()
    );
    if total > area && area > 0 {
        let last = (scroll + area).min(total);
        status.push_str(&format!(" · rows {}-{last} of {total}", scroll + 1));
    }
    status
}

fn help_lines(state: &SelectorState, width: usize) -> Vec<String> {
    let mut lines = vec![
        clip(&format!("Papyrus init · {}", state.project_name), width),
        clip(&"─".repeat(width), width),
        String::new(),
    ];
    for line in [
        "Keys",
        "",
        "j, down          move down",
        "k, up            move up",
        "space            toggle row",
        "a                select all",
        "n                clear all",
        "enter, ctrl-d    confirm",
        "?                help",
        "ctrl-c           cancel",
        "",
        "Press any key to close",
    ] {
        lines.push(centre(line, width));
    }
    lines
}

fn centre(text: &str, width: usize) -> String {
    let clipped = clip(text, width);
    let padding = width.saturating_sub(clipped.chars().count()) / 2;
    format!("{}{clipped}", " ".repeat(padding))
}

fn pad_to_height(lines: &mut Vec<String>, height: usize) {
    if lines.len() < height {
        lines.resize(height, String::new());
    } else {
        lines.truncate(height);
    }
}

#[cfg(test)]
mod tests;
