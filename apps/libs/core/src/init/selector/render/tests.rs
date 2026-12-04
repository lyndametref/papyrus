//! Unit tests for the pure selector frame renderer.

use super::{CLEAR, render, render_plain, viewport_height};
use crate::init::selector::state::SelectorState;
use crate::init::selector::terminal::Size;
use crate::test_support::{demo_config, seed_config};

fn render_state(state: &SelectorState, size: Size) -> String {
    render(state, size, false)
}

fn lines(frame: &str) -> Vec<String> {
    let body = frame
        .strip_prefix(CLEAR)
        .expect("frame starts with the clear sequence");
    body.split("\x1b[")
        .skip(1)
        .map(|part| {
            part.split_once('H')
                .expect("each frame line starts with a cursor address")
                .1
                .to_owned()
        })
        .collect()
}

fn char_index(line: &str, needle: &str) -> usize {
    let byte = line.find(needle).expect("needle is rendered");
    line[..byte].chars().count()
}

#[test]
fn should_render_the_title_rule_header_groups_and_footer() {
    let state = SelectorState::from_config(&demo_config());
    let frame = render_state(&state, Size { rows: 24, cols: 80 });
    assert!(frame.starts_with(CLEAR));
    let lines = lines(&frame);
    assert_eq!(lines.len(), 24);
    assert_eq!(lines[0], "Papyrus init · Demo");
    assert_eq!(lines[1], "─".repeat(80));
    assert_eq!(lines[3].find("Name"), Some(6));
    assert_eq!(lines[3].find("Kind"), Some(28));
    assert_eq!(lines[3].find("Prefix"), Some(40));
    assert_eq!(lines[3].find("Folder"), Some(50));
    assert!(frame.contains("Backlog"));
    assert!(frame.contains("Decisions"));
    assert!(frame.contains("Documents"));
    assert!(frame.contains("j/k move · space toggle"));
    assert!(frame.contains("ctrl-c"));
}

#[test]
fn should_draw_every_frame_line_with_cursor_addressing_and_no_trailing_newline() {
    let state = SelectorState::from_config(&demo_config());
    let size = Size { rows: 24, cols: 80 };
    let frame = render_state(&state, size);
    assert!(!frame.contains('\n'));
    assert!(frame.contains("\x1b[1;1H"));
    assert!(frame.contains("\x1b[24;1H"));
    assert_eq!(frame.matches("\x1b[24;1H").count(), 1);
    assert!(lines(&frame).iter().all(|line| line.chars().count() <= 80));
}

#[test]
fn should_mark_selection_cursor_and_locked_rows() {
    let state = SelectorState::from_config(&demo_config());
    let frame = render_state(&state, Size { rows: 24, cols: 80 });
    assert!(frame.contains("> [x] ADR"));
    assert!(frame.contains("[x] Task"));
    assert!(frame.contains("locked"));
    assert!(!frame.contains("> [x] Task"));
}

#[test]
fn should_render_an_unselected_row_with_an_empty_marker() {
    let mut state = SelectorState::from_config(&demo_config());
    state.toggle();
    let frame = render_state(&state, Size { rows: 24, cols: 80 });
    assert!(frame.contains("> [ ] ADR"));
}

#[test]
fn should_add_reverse_video_only_when_colour_is_enabled() {
    let state = SelectorState::from_config(&demo_config());
    let size = Size { rows: 24, cols: 80 };
    assert!(render(&state, size, true).contains("\x1b[7m"));
    assert!(!render(&state, size, false).contains("\x1b[7m"));
}

#[test]
fn should_clip_every_line_to_the_terminal_width_with_an_ellipsis() {
    let mut config = demo_config();
    config.project_name = "A very long project name that cannot fit on the title line".to_owned();
    let state = SelectorState::from_config(&config);
    let frame = render_state(&state, Size { rows: 24, cols: 40 });
    assert!(frame.contains('…'));
    assert!(lines(&frame).iter().all(|line| line.chars().count() <= 40));
}

#[test]
fn should_align_each_row_to_the_fixed_header_at_eighty_columns() {
    let state = SelectorState::from_config(&seed_config());
    let frame = render_state(&state, Size { rows: 24, cols: 80 });
    let lines = lines(&frame);
    let row = lines
        .iter()
        .find(|line| line.contains("Non-Functional"))
        .expect("the long Seed name is rendered");
    assert!(row.chars().count() <= 80);
    assert!(row.contains('…'));
    assert_eq!(char_index(row, "Non-Functional"), 6);
    assert_eq!(char_index(row, "simple-reco"), 28);
    assert_eq!(char_index(row, "NFR"), 40);
    assert_eq!(char_index(row, "docs/requirements"), 50);
    assert_eq!(row.find("locked"), None);
}

#[test]
fn should_render_a_centred_help_overlay() {
    let mut state = SelectorState::from_config(&demo_config());
    state.toggle_help();
    let frame = render_state(&state, Size { rows: 24, cols: 80 });
    assert!(frame.contains("Keys"));
    assert!(frame.contains("space"));
    assert!(frame.contains("Press any key to close"));
    assert!(!frame.contains("Backlog"));
}

#[test]
fn should_scroll_the_viewport_and_report_the_visible_range() {
    let mut state = SelectorState::from_config(&demo_config());
    let size = Size { rows: 18, cols: 80 };
    state.cursor = state.rows.len() - 1;
    state.ensure_visible(viewport_height(size));
    let frame = render_state(&state, size);
    assert!(frame.contains(&state.rows[state.cursor].name));
    assert!(frame.contains("rows "));
}

#[test]
fn should_render_a_plain_list_without_control_sequences_or_blank_padding() {
    let state = SelectorState::from_config(&demo_config());
    let text = render_plain(&state, 80);
    assert!(!text.contains('\x1b'));
    assert!(!text.contains('\r'));
    assert!(text.lines().all(|line| !line.trim().is_empty()));
    assert!(text.contains("[x] Task"));
    assert!(text.contains("Papyrus init · Demo"));
    assert!(text.contains("Backlog"));
    assert!(text.contains("Documents"));
}
