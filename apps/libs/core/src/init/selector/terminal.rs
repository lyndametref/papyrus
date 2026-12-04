//! Terminal detection, size reading, and `stty` mode handling.

use std::ffi::OsStr;
use std::io::{self, IsTerminal};
use std::process::{Command, Stdio};

/// The smallest terminal the full-screen selector can draw in.
pub const MIN_ROWS: u16 = 18;
/// The narrowest terminal the full-screen selector can draw in.
pub const MIN_COLS: u16 = 60;
/// Hint shown when terminal restoration fails.
pub const RESTORE_HINT: &str = "terminal restore failed; run `reset` or `stty sane`";

/// A terminal size in character cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Terminal rows.
    pub rows: u16,
    /// Terminal columns.
    pub cols: u16,
}

impl Size {
    /// Returns whether the size can hold the full-screen selector.
    #[must_use]
    pub fn is_usable(self) -> bool {
        self.rows >= MIN_ROWS && self.cols >= MIN_COLS
    }
}

impl Default for Size {
    fn default() -> Self {
        Self { rows: 24, cols: 80 }
    }
}

/// A source of terminal sizes.
pub trait SizeSource {
    /// Reads the current terminal size.
    ///
    /// # Errors
    ///
    /// Returns the read error when the size cannot be obtained.
    fn size(&mut self) -> io::Result<Size>;
}

/// Changes the terminal mode for the list phase.
pub trait TerminalMode {
    /// Saves the current settings and enters the selector mode.
    ///
    /// # Errors
    ///
    /// Returns the `stty` failure.
    fn enter(&mut self) -> io::Result<()>;

    /// Restores the saved settings.
    ///
    /// # Errors
    ///
    /// Returns the `stty` failure.
    fn restore(&mut self) -> io::Result<()>;
}

/// Returns whether both streams are terminals and `TERM` is usable.
#[must_use]
pub fn supports_screen(stdin_terminal: bool, stdout_terminal: bool, term: Option<&OsStr>) -> bool {
    stdin_terminal && stdout_terminal && term != Some(OsStr::new("dumb"))
}

/// Detects whether the current process can open the full-screen selector.
#[must_use]
pub fn interactive_available() -> bool {
    supports_screen(
        io::stdin().is_terminal(),
        io::stdout().is_terminal(),
        std::env::var_os("TERM").as_deref(),
    )
}

/// Reads the terminal size with `stty size`.
#[derive(Debug, Default)]
pub struct SttySizeSource;

impl SizeSource for SttySizeSource {
    fn size(&mut self) -> io::Result<Size> {
        let output = run_stty(&["size"])?;
        parse_size(&String::from_utf8_lossy(&output))
    }
}

fn parse_size(text: &str) -> io::Result<Size> {
    let mut fields = text.split_whitespace();
    let rows = fields
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| io::Error::other("stty size returned no row count"))?;
    let cols = fields
        .next()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| io::Error::other("stty size returned no column count"))?;
    Ok(Size { rows, cols })
}

/// Saves and changes terminal settings through the `stty` process.
#[derive(Debug, Default)]
pub struct SttyTerminalMode {
    saved: Option<String>,
}

impl SttyTerminalMode {
    /// Creates a terminal mode that has not saved any settings yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl TerminalMode for SttyTerminalMode {
    fn enter(&mut self) -> io::Result<()> {
        let saved = String::from_utf8_lossy(&run_stty(&["-g"])?)
            .trim()
            .to_owned();
        self.saved = Some(saved);
        let mode = [
            "-icanon", "-echo", "-isig", "-ixon", "min", "1", "time", "0",
        ];
        match run_stty(&mode) {
            Ok(_) => Ok(()),
            Err(error) => match self.restore() {
                Ok(()) => Err(error),
                Err(_) => Err(io::Error::other(format!("{error}; {RESTORE_HINT}"))),
            },
        }
    }

    fn restore(&mut self) -> io::Result<()> {
        let Some(saved) = self.saved.take() else {
            return Ok(());
        };
        run_stty(&[&saved]).map(|_| ())
    }
}

fn run_stty(arguments: &[&str]) -> io::Result<Vec<u8>> {
    let child = Command::new("stty")
        .args(arguments)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        let reason = String::from_utf8_lossy(&output.stderr);
        Err(io::Error::other(format!(
            "stty {} failed: {}",
            arguments.join(" "),
            reason.trim()
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::{Size, supports_screen};

    #[test]
    fn should_accept_the_minimum_terminal_size() {
        assert!(Size { rows: 18, cols: 60 }.is_usable());
        assert!(Size { rows: 24, cols: 80 }.is_usable());
    }

    #[test]
    fn should_reject_a_terminal_below_the_minimum_size() {
        assert!(!Size { rows: 17, cols: 60 }.is_usable());
        assert!(!Size { rows: 18, cols: 59 }.is_usable());
    }

    #[test]
    fn should_require_two_terminals_and_a_non_dumb_term() {
        assert!(supports_screen(true, true, Some(OsStr::new("xterm"))));
        assert!(!supports_screen(false, true, Some(OsStr::new("xterm"))));
        assert!(!supports_screen(true, false, Some(OsStr::new("xterm"))));
        assert!(!supports_screen(true, true, Some(OsStr::new("dumb"))));
        assert!(supports_screen(true, true, None));
    }
}
