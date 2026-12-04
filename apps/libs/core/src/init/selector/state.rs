//! Cursor, selection, and viewport state for the record-type selector.

use crate::model::Config;

use super::super::selection::InitSelection;
use super::row::{Row, RowGroup, build_rows, display_index, display_len};

/// The cursor, selection, and viewport of the record-type selector.
#[derive(Debug, Clone)]
pub struct SelectorState {
    pub(crate) project_name: String,
    pub(crate) rows: Vec<Row>,
    pub(crate) selected: Vec<bool>,
    pub(crate) cursor: usize,
    pub(crate) scroll: usize,
    pub(crate) help: bool,
}

impl SelectorState {
    /// Builds the selector state from the compiled Seed.
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        let rows = build_rows(config);
        let selected = vec![true; rows.len()];
        let cursor = rows.iter().position(|row| !row.locked).unwrap_or(0);
        Self {
            project_name: config.project_name.clone(),
            rows,
            selected,
            cursor,
            scroll: 0,
            help: false,
        }
    }

    /// Returns whether the help overlay is open.
    #[must_use]
    pub fn help_open(&self) -> bool {
        self.help
    }

    /// Opens or closes the help overlay.
    pub fn toggle_help(&mut self) {
        self.help = !self.help;
    }

    /// Closes the help overlay.
    pub fn close_help(&mut self) {
        self.help = false;
    }

    /// Returns the selection represented by the current rows.
    #[must_use]
    pub fn selection(&self) -> InitSelection {
        let mut selection = InitSelection::none();
        for (row, selected) in self.rows.iter().zip(&self.selected) {
            if !selected {
                continue;
            }
            let Some(slug) = &row.slug else {
                continue;
            };
            match row.group {
                RowGroup::Decisions => selection.insert_decision(slug.clone()),
                RowGroup::Documents => selection.insert_document(slug.clone()),
                RowGroup::Backlog => {}
            }
        }
        selection
    }

    /// Returns the number of selected selectable rows.
    #[must_use]
    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|selected| **selected).count()
    }

    pub(crate) fn move_up(&mut self) {
        if let Some(index) = self.rows[..self.cursor].iter().rposition(|row| !row.locked) {
            self.cursor = index;
        }
    }

    pub(crate) fn move_down(&mut self) {
        if let Some(offset) = self.rows[self.cursor + 1..]
            .iter()
            .position(|row| !row.locked)
        {
            self.cursor += offset + 1;
        }
    }

    pub(crate) fn toggle(&mut self) {
        if !self.rows[self.cursor].locked {
            self.selected[self.cursor] = !self.selected[self.cursor];
        }
    }

    pub(crate) fn select_all(&mut self) {
        self.selected.fill(true);
    }

    pub(crate) fn select_none(&mut self) {
        for (row, selected) in self.rows.iter().zip(&mut self.selected) {
            *selected = row.locked;
        }
    }

    pub(crate) fn display_index(&self, row_index: usize) -> usize {
        display_index(&self.rows, row_index)
    }

    pub(crate) fn display_len(&self) -> usize {
        display_len(&self.rows)
    }

    pub(crate) fn ensure_visible(&mut self, area: usize) {
        if area == 0 {
            self.scroll = 0;
            return;
        }
        let position = self.display_index(self.cursor);
        if position < self.scroll {
            self.scroll = position;
        } else if position >= self.scroll + area {
            self.scroll = position + 1 - area;
        }
        self.scroll = self.scroll.min(self.display_len().saturating_sub(area));
    }
}

#[cfg(test)]
mod tests {
    use super::SelectorState;
    use crate::init::selector::row::RowGroup;
    use crate::test_support::seed_config;

    fn state() -> SelectorState {
        SelectorState::from_config(&seed_config())
    }

    #[test]
    fn should_start_on_the_first_selectable_row() {
        let state = state();
        let row = &state.rows[state.cursor];
        assert_eq!(row.group, RowGroup::Decisions);
        assert!(!row.locked);
    }

    #[test]
    fn should_keep_backlog_rows_selected_and_locked() {
        let state = state();
        let backlog = state.rows.iter().filter(|row| row.locked).count();
        assert_eq!(backlog, 3);
        assert!(
            state.rows[..3]
                .iter()
                .enumerate()
                .all(|(index, row)| row.locked && state.selected[index])
        );
    }

    #[test]
    fn should_clamp_navigation_to_selectable_rows() {
        let mut state = state();
        state.move_up();
        assert_eq!(state.cursor, 3);
        for _ in 0..50 {
            state.move_down();
        }
        assert_eq!(state.cursor, state.rows.len() - 1);
        assert!(!state.rows[state.cursor].locked);
    }

    #[test]
    fn should_toggle_only_selectable_rows() {
        let mut state = state();
        state.toggle();
        assert!(!state.selected[state.cursor]);
        state.selected[0] = false;
        state.cursor = 0;
        state.toggle();
        assert!(!state.selected[0]);
    }

    #[test]
    fn should_select_all_and_clear_all_selectable_rows() {
        let mut state = state();
        state.select_none();
        assert!(state.selected.iter().take(3).all(|selected| *selected));
        assert!(state.selected.iter().skip(3).all(|selected| !*selected));
        state.select_all();
        assert!(state.selected.iter().all(|selected| *selected));
    }

    #[test]
    fn should_convert_selected_rows_to_an_init_selection() {
        let mut state = state();
        state.select_none();
        state.cursor = 3;
        state.toggle();
        state.move_down();
        state.move_down();
        state.toggle();
        let selection = state.selection();
        assert!(selection.contains_decision("adr"));
        assert!(!selection.contains_decision("bdr"));
        assert!(selection.contains_document("audit"));
        assert!(!selection.contains_document("glossary"));
    }

    #[test]
    fn should_scroll_to_keep_the_cursor_visible() {
        let mut state = state();
        state.cursor = state.rows.len() - 1;
        state.ensure_visible(4);
        assert!(state.display_index(state.cursor) >= state.scroll);
        assert!(state.display_index(state.cursor) < state.scroll + 4);
    }
}
