//! Full-screen lifecycle and key-driven selector loop.

use std::io::{self, Write};

use crate::error::InitError;
use crate::init::selection::InitSelection;

use super::keys::{Key, KeySource};
use super::render::{render, viewport_height};
use super::state::SelectorState;
use super::terminal::{RESTORE_HINT, Size, SizeSource, TerminalMode};

const ENTER_SCREEN: &str = "\x1b[?1049h\x1b[?25l";
const LEAVE_SCREEN: &str = "\x1b[?25h\x1b[?1049l";

/// Runs the full-screen selector, or returns `None` when the fallback must run.
///
/// The terminal is restored before this function returns for confirmation,
/// interruption, degradation, an I/O error, or `Drop`.
///
/// # Errors
///
/// Returns [`InitError::Interrupted`] on Ctrl-C and [`InitError::Runtime`] when
/// the screen cannot be written or a key cannot be read.
pub fn run<K, M, S, W>(
    state: &mut SelectorState,
    keys: &mut K,
    mode: &mut M,
    sizes: &mut S,
    out: &mut W,
    color: bool,
) -> Result<Option<InitSelection>, InitError>
where
    K: KeySource,
    M: TerminalMode,
    S: SizeSource,
    W: Write,
{
    let Some(size) = usable_size(sizes) else {
        return Ok(None);
    };
    let mut screen = ScreenGuard::new(mode, out);
    if let Err(error) = screen.enter() {
        let restore_failed = error.to_string().contains(RESTORE_HINT);
        screen.abort_mode();
        return if restore_failed {
            Err(runtime(error))
        } else {
            Ok(None)
        };
    }
    if let Err(error) = screen.out().write_all(ENTER_SCREEN.as_bytes()) {
        let _ = screen.restore();
        return Err(runtime(error));
    }
    let outcome = run_loop(state, keys, sizes, screen.out(), color, size);
    let restore = screen.restore();
    finish(state, outcome, restore)
}

enum RunOutcome {
    Confirmed,
    Interrupted,
    Degraded,
}

fn run_loop<K, S, W>(
    state: &mut SelectorState,
    keys: &mut K,
    sizes: &mut S,
    out: &mut W,
    color: bool,
    initial: Size,
) -> io::Result<RunOutcome>
where
    K: KeySource,
    S: SizeSource,
    W: Write,
{
    let mut size = initial;
    loop {
        state.ensure_visible(viewport_height(size));
        out.write_all(render(state, size, color).as_bytes())?;
        out.flush()?;
        let key = next_key(keys)?;
        if let Some(outcome) = handle_help_or_key(state, key) {
            return Ok(outcome);
        }
        let Some(next) = usable_size(sizes) else {
            return Ok(RunOutcome::Degraded);
        };
        size = next;
    }
}

fn handle_help_or_key(state: &mut SelectorState, key: Key) -> Option<RunOutcome> {
    if !state.help_open() {
        return handle_key(state, key);
    }
    if key == Key::Interrupt {
        return Some(RunOutcome::Interrupted);
    }
    state.close_help();
    None
}

fn handle_key(state: &mut SelectorState, key: Key) -> Option<RunOutcome> {
    match key {
        Key::Up => state.move_up(),
        Key::Down => state.move_down(),
        Key::Toggle => state.toggle(),
        Key::SelectAll => state.select_all(),
        Key::SelectNone => state.select_none(),
        Key::Help => state.toggle_help(),
        Key::Confirm | Key::EndOfInput => return Some(RunOutcome::Confirmed),
        Key::Interrupt => return Some(RunOutcome::Interrupted),
        Key::Ignore => {}
    }
    None
}

fn next_key<K: KeySource>(keys: &mut K) -> io::Result<Key> {
    loop {
        match keys.next_key() {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => return result,
        }
    }
}

fn usable_size<S: SizeSource>(sizes: &mut S) -> Option<Size> {
    match sizes.size() {
        Ok(size) if size.is_usable() => Some(size),
        _ => None,
    }
}

fn finish(
    state: &SelectorState,
    outcome: io::Result<RunOutcome>,
    _restore: io::Result<()>,
) -> Result<Option<InitSelection>, InitError> {
    match outcome {
        Ok(RunOutcome::Confirmed) => Ok(Some(state.selection())),
        Ok(RunOutcome::Interrupted) => Err(InitError::Interrupted),
        Ok(RunOutcome::Degraded) => Ok(None),
        Err(error) => Err(runtime(error)),
    }
}

struct ScreenGuard<'a, M: TerminalMode, W: Write> {
    mode: &'a mut M,
    out: &'a mut W,
    active: bool,
}

impl<'a, M: TerminalMode, W: Write> ScreenGuard<'a, M, W> {
    fn new(mode: &'a mut M, out: &'a mut W) -> Self {
        Self {
            mode,
            out,
            active: true,
        }
    }

    fn out(&mut self) -> &mut W {
        self.out
    }

    fn enter(&mut self) -> io::Result<()> {
        self.mode.enter()
    }

    fn abort_mode(&mut self) {
        self.active = false;
        if self.mode.restore().is_err() {
            let _ = writeln!(self.out, "{RESTORE_HINT}");
        }
    }

    fn restore(&mut self) -> io::Result<()> {
        if !self.active {
            return Ok(());
        }
        self.active = false;
        let written = self.out.write_all(LEAVE_SCREEN.as_bytes());
        let restored = self.mode.restore();
        let result = written.and(restored);
        if result.is_err() {
            let _ = writeln!(self.out, "{RESTORE_HINT}");
        }
        result
    }
}

impl<M: TerminalMode, W: Write> Drop for ScreenGuard<'_, M, W> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

fn runtime(error: io::Error) -> InitError {
    InitError::Runtime(error.to_string())
}

#[cfg(test)]
mod tests;
