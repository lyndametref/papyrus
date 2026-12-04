//! Unit tests for the full-screen selector loop.

use std::collections::VecDeque;
use std::io;

use super::{ScreenGuard, run};
use crate::error::InitError;
use crate::init::selection::InitSelection;
use crate::init::selector::keys::{Key, KeySource};
use crate::init::selector::state::SelectorState;
use crate::init::selector::terminal::{Size, SizeSource, TerminalMode};
use crate::test_support::demo_config;

#[derive(Default)]
struct ScriptedKeys {
    keys: VecDeque<Key>,
    errors: VecDeque<io::Error>,
}

impl ScriptedKeys {
    fn new(keys: &[Key]) -> Self {
        Self {
            keys: keys.iter().copied().collect(),
            errors: VecDeque::new(),
        }
    }

    fn with_errors(errors: Vec<io::Error>, keys: &[Key]) -> Self {
        Self {
            keys: keys.iter().copied().collect(),
            errors: errors.into(),
        }
    }
}

impl KeySource for ScriptedKeys {
    fn next_key(&mut self) -> io::Result<Key> {
        if let Some(error) = self.errors.pop_front() {
            return Err(error);
        }
        Ok(self.keys.pop_front().unwrap_or(Key::EndOfInput))
    }
}

#[derive(Default)]
struct FakeMode {
    enters: u32,
    restores: u32,
    fail_enter: bool,
    fail_restore: bool,
}

impl TerminalMode for FakeMode {
    fn enter(&mut self) -> io::Result<()> {
        self.enters += 1;
        if self.fail_enter {
            Err(io::Error::other("enter failed"))
        } else {
            Ok(())
        }
    }

    fn restore(&mut self) -> io::Result<()> {
        self.restores += 1;
        if self.fail_restore {
            Err(io::Error::other("restore failed"))
        } else {
            Ok(())
        }
    }
}

struct ScriptedSizes {
    sizes: VecDeque<Size>,
}

impl ScriptedSizes {
    fn new(sizes: &[Size]) -> Self {
        Self {
            sizes: sizes.iter().copied().collect(),
        }
    }
}

impl SizeSource for ScriptedSizes {
    fn size(&mut self) -> io::Result<Size> {
        Ok(self.sizes.pop_front().unwrap_or_default())
    }
}

fn state() -> SelectorState {
    SelectorState::from_config(&demo_config())
}

fn run_keys(
    state: &mut SelectorState,
    keys: &mut ScriptedKeys,
    sizes: &[Size],
) -> (Result<Option<InitSelection>, InitError>, FakeMode, String) {
    let mut mode = FakeMode::default();
    let mut size_source = ScriptedSizes::new(sizes);
    let mut out = Vec::new();
    let result = run(state, keys, &mut mode, &mut size_source, &mut out, false);
    (
        result,
        mode,
        String::from_utf8(out).expect("frame is UTF-8"),
    )
}

#[test]
fn should_enter_and_restore_the_screen_when_enter_confirms() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Confirm]);
    let (result, mode, out) = run_keys(&mut state, &mut keys, &[Size { rows: 24, cols: 80 }]);
    let selection = result.expect("selector succeeds").expect("screen path");
    assert_eq!(mode.enters, 1);
    assert_eq!(mode.restores, 1);
    assert!(selection.contains_document("audit"));
    assert!(out.starts_with("\x1b[?1049h\x1b[?25l"));
    assert!(out.contains("\x1b[?25h\x1b[?1049l"));
    assert!(out.contains("Papyrus init · Demo"));
}

#[test]
fn should_confirm_when_the_input_ends() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[]);
    let (result, _, _) = run_keys(&mut state, &mut keys, &[Size::default()]);
    assert!(result.expect("selector succeeds").is_some());
}

#[test]
fn should_restore_and_interrupt_on_ctrl_c() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Interrupt]);
    let (result, mode, out) = run_keys(&mut state, &mut keys, &[Size::default()]);
    assert!(matches!(result, Err(InitError::Interrupted)));
    assert_eq!(mode.restores, 1);
    assert!(out.contains("\x1b[?25h\x1b[?1049l"));
}

#[test]
fn should_degrade_without_touching_the_terminal_when_it_is_too_small() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Confirm]);
    let (result, mode, out) = run_keys(&mut state, &mut keys, &[Size { rows: 17, cols: 80 }]);
    assert!(result.expect("selector succeeds").is_none());
    assert_eq!(mode.enters, 0);
    assert_eq!(mode.restores, 0);
    assert!(out.is_empty());
}

#[test]
fn should_degrade_when_the_terminal_mode_cannot_enter() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Confirm]);
    let mut mode = FakeMode {
        fail_enter: true,
        ..FakeMode::default()
    };
    let mut sizes = ScriptedSizes::new(&[Size::default()]);
    let mut out = Vec::new();
    let result = run(
        &mut state, &mut keys, &mut mode, &mut sizes, &mut out, false,
    );
    assert!(result.expect("selector succeeds").is_none());
    assert_eq!(mode.enters, 1);
    assert_eq!(mode.restores, 1);
    assert!(out.is_empty());
}

#[test]
fn should_print_a_reset_hint_when_entering_fails_and_restoration_fails() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Confirm]);
    let mut mode = FakeMode {
        fail_enter: true,
        fail_restore: true,
        ..FakeMode::default()
    };
    let mut sizes = ScriptedSizes::new(&[Size::default()]);
    let mut out = Vec::new();
    let result = run(
        &mut state, &mut keys, &mut mode, &mut sizes, &mut out, false,
    );
    assert!(result.expect("selector succeeds").is_none());
    assert_eq!(mode.restores, 1);
    let out = String::from_utf8(out).expect("output is UTF-8");
    assert!(out.contains("reset"));
    assert!(out.contains("stty sane"));
}

#[test]
fn should_restore_and_degrade_when_a_resize_is_too_small() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Down]);
    let (result, mode, _) = run_keys(
        &mut state,
        &mut keys,
        &[Size::default(), Size { rows: 10, cols: 20 }],
    );
    assert!(result.expect("selector succeeds").is_none());
    assert_eq!(mode.enters, 1);
    assert_eq!(mode.restores, 1);
    assert_eq!(state.cursor, 4);
}

#[test]
fn should_close_help_on_any_key_without_changing_the_selection() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Help, Key::Toggle, Key::Confirm]);
    let (result, _, out) = run_keys(&mut state, &mut keys, &[Size::default()]);
    let selection = result.expect("selector succeeds").expect("screen path");
    assert!(selection.contains_decision("adr"));
    assert!(out.contains("Press any key to close"));
}

#[test]
fn should_retry_a_read_interrupted_by_a_signal() {
    let mut state = state();
    let mut keys = ScriptedKeys::with_errors(
        vec![io::Error::from(io::ErrorKind::Interrupted)],
        &[Key::Confirm],
    );
    let (result, _, _) = run_keys(&mut state, &mut keys, &[Size::default()]);
    assert!(result.expect("selector succeeds").is_some());
}

#[test]
fn should_restore_and_report_an_io_error() {
    let mut state = state();
    let mut keys = ScriptedKeys::with_errors(vec![io::Error::other("read failed")], &[]);
    let (result, mode, _) = run_keys(&mut state, &mut keys, &[Size::default()]);
    assert!(matches!(result, Err(InitError::Runtime(_))));
    assert_eq!(mode.restores, 1);
}

#[test]
fn should_restore_from_drop() {
    let mut mode = FakeMode::default();
    let mut out = Vec::new();
    {
        let _guard = ScreenGuard::new(&mut mode, &mut out);
    }
    assert_eq!(mode.restores, 1);
    let out = String::from_utf8(out).expect("frame is UTF-8");
    assert!(out.contains("\x1b[?25h\x1b[?1049l"));
}

#[test]
fn should_print_a_reset_hint_when_restoration_fails() {
    let mut state = state();
    let mut keys = ScriptedKeys::new(&[Key::Confirm]);
    let mut mode = FakeMode {
        fail_restore: true,
        ..FakeMode::default()
    };
    let mut sizes = ScriptedSizes::new(&[Size::default()]);
    let mut out = Vec::new();
    let result = run(
        &mut state, &mut keys, &mut mode, &mut sizes, &mut out, false,
    );
    assert!(result.expect("selector succeeds").is_some());
    let out = String::from_utf8(out).expect("frame is UTF-8");
    assert!(out.contains("reset"));
    assert!(out.contains("stty sane"));
}
