//! Error types for project initialization.

use std::fmt;
use std::path::PathBuf;

/// A failure while initializing a project.
#[derive(Debug)]
pub enum InitError {
    /// The configuration file already exists and `--force` was not supplied.
    Conflict {
        /// Path of the existing configuration file.
        path: PathBuf,
    },
    /// The project name, path, or generated configuration is invalid.
    Validation(Vec<String>),
    /// The command line is incomplete or malformed.
    Usage(String),
    /// The user cancelled the interactive walkthrough.
    Interrupted,
    /// A filesystem or serialization operation failed.
    Runtime(String),
}

impl InitError {
    /// Returns the process exit code for this failure.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Conflict { .. } | Self::Validation(_) => 4,
            Self::Usage(_) => 2,
            Self::Interrupted | Self::Runtime(_) => 1,
        }
    }
}

impl fmt::Display for InitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict { path } => write!(
                formatter,
                "{} already exists; use --force to replace it",
                path.display()
            ),
            Self::Validation(diagnostics) => formatter.write_str(&diagnostics.join("; ")),
            Self::Interrupted => formatter.write_str("interrupted"),
            Self::Usage(message) | Self::Runtime(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for InitError {}

#[cfg(test)]
mod tests {
    use super::InitError;

    #[test]
    fn should_report_an_interrupt_with_code_one_and_the_interrupted_message() {
        let error = InitError::Interrupted;
        assert_eq!(error.exit_code(), 1);
        assert_eq!(error.to_string(), "interrupted");
    }
}
