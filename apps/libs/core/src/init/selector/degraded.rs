//! Line-based fallback used when the full-screen selector is unavailable.

use std::io::{self, BufRead, Write};

use crate::init::selection::InitSelection;

use super::render::render_plain;
use super::state::SelectorState;

/// Renders the current selection once and confirms it.
///
/// A line-based confirmation is read only when standard input is a terminal;
/// otherwise the current selection is confirmed immediately. The fallback
/// cannot change the selection: typed text is ignored, and the locked backlog
/// rows stay selected.
///
/// # Errors
///
/// Returns the write error from the supplied output, or the read error when a
/// terminal confirmation line cannot be read.
pub fn confirm<R: BufRead, W: Write>(
    state: &mut SelectorState,
    stdin_terminal: bool,
    reader: &mut R,
    out: &mut W,
    width: usize,
) -> io::Result<InitSelection> {
    state.close_help();
    out.write_all(render_plain(state, width).as_bytes())?;
    if stdin_terminal {
        writeln!(
            out,
            "Press Enter to confirm the selection (end of input also confirms)."
        )?;
        out.flush()?;
        let mut line = String::new();
        reader.read_line(&mut line)?;
    } else {
        out.flush()?;
    }
    Ok(state.selection())
}

#[cfg(test)]
mod tests {
    use std::io::{self, BufReader, Cursor, Read};

    use super::confirm;
    use crate::init::selection::InitSelection;
    use crate::init::selector::state::SelectorState;
    use crate::test_support::demo_config;

    fn state() -> SelectorState {
        SelectorState::from_config(&demo_config())
    }

    fn run(
        state: &mut SelectorState,
        input: &[u8],
        stdin_terminal: bool,
    ) -> (String, InitSelection) {
        let mut reader = Cursor::new(input.to_vec());
        let mut out = Vec::new();
        let selection = confirm(state, stdin_terminal, &mut reader, &mut out, 80)
            .expect("memory streams cannot fail");
        (String::from_utf8(out).expect("frame is UTF-8"), selection)
    }

    #[test]
    fn should_render_the_list_once_and_confirm_on_enter() {
        let mut state = state();
        let (out, selection) = run(&mut state, b"\n", true);
        assert_eq!(out.matches("Papyrus init · Demo").count(), 1);
        assert!(out.contains("Press Enter"));
        assert!(selection.contains_document("audit"));
        assert!(selection.contains_decision("bdr"));
    }

    #[test]
    fn should_confirm_on_empty_input_and_end_of_input() {
        let mut state = state();
        let (_, from_empty) = run(&mut state, b"\n", true);
        let (_, from_eof) = run(&mut state, b"", true);
        assert_eq!(from_empty, from_eof);
    }

    #[test]
    fn should_ignore_a_typed_record_type_token() {
        let mut state = state();
        state.select_none();
        let (_, selection) = run(&mut state, b"audit adr\n", true);
        assert!(!selection.contains_document("audit"));
        assert!(!selection.contains_decision("adr"));
    }

    #[test]
    fn should_draw_the_list_instead_of_the_help_overlay() {
        let mut state = state();
        state.toggle_help();
        let (out, _) = run(&mut state, b"\n", true);
        assert!(out.contains("Backlog"));
        assert!(!out.contains("Press any key to close"));
    }

    #[test]
    fn should_not_read_or_prompt_when_stdin_is_not_a_terminal() {
        let mut state = state();
        let mut reader = BufReader::new(PanicReader);
        let mut out = Vec::new();
        let selection =
            confirm(&mut state, false, &mut reader, &mut out, 80).expect("no read is attempted");
        let out = String::from_utf8(out).expect("list is UTF-8");
        assert!(!out.contains("Press Enter"));
        assert!(selection.contains_document("audit"));
        assert!(selection.contains_decision("adr"));
    }

    struct PanicReader;

    impl Read for PanicReader {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            panic!("must not read when stdin is not a terminal");
        }
    }
}
