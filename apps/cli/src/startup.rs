//! Lexical startup scan of the process arguments (TECH-002 Phase 1).

use std::ffi::{OsStr, OsString};

/// The project and configuration paths read from `argv`.
///
/// TECH-002 Phase 1 is a lexical scan, not a parser: it reads only
/// `--dir <path>`, `--dir=<path>`, `--config <path>`, and `--config=<path>`,
/// and stops at `--`.
#[derive(Debug, Default)]
pub(super) struct StartupOptions {
    dir: Option<OsString>,
    config: Option<OsString>,
}

impl StartupOptions {
    /// Scans the process arguments without parsing the invocation.
    pub(super) fn scan<I>(arguments: I) -> Self
    where
        I: IntoIterator<Item = OsString>,
    {
        let mut options = Self::default();
        let mut arguments = arguments
            .into_iter()
            // The first token is the program name, not an option.
            .skip(1)
            // `--` terminates the scan and is never an option value.
            .take_while(|argument| argument.as_os_str() != OsStr::new("--"));
        while let Some(argument) = arguments.next() {
            let Some(text) = argument.to_str() else {
                continue;
            };
            if text == "--dir" {
                options.dir = arguments.next();
            } else if text == "--config" {
                options.config = arguments.next();
            } else if let Some(value) = text.strip_prefix("--dir=") {
                options.dir = Some(OsString::from(value));
            } else if let Some(value) = text.strip_prefix("--config=") {
                options.config = Some(OsString::from(value));
            }
        }
        options
    }

    /// Returns the explicit `--dir` value, if any.
    pub(super) fn dir(&self) -> Option<&OsStr> {
        self.dir.as_deref()
    }

    /// Returns the explicit `--config` value, if any.
    pub(super) fn config(&self) -> Option<&OsStr> {
        self.config.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{OsStr, OsString};

    use super::StartupOptions;

    fn scan(arguments: &[&str]) -> StartupOptions {
        StartupOptions::scan(arguments.iter().map(OsString::from))
    }

    #[test]
    fn should_read_separate_option_values() {
        let options = scan(&["papyrus", "--dir", "/project", "--config", "config.yml"]);
        assert_eq!(options.dir(), Some(OsStr::new("/project")));
        assert_eq!(options.config(), Some(OsStr::new("config.yml")));
    }

    #[test]
    fn should_read_inline_option_values() {
        let options = scan(&["papyrus", "--dir=/project", "--config=config.yml"]);
        assert_eq!(options.dir(), Some(OsStr::new("/project")));
        assert_eq!(options.config(), Some(OsStr::new("config.yml")));
    }

    #[test]
    fn should_stop_at_the_double_dash_separator() {
        let options = scan(&[
            "papyrus", "--dir", "/project", "--", "--dir", "/late", "--config", "late.yml",
        ]);
        assert_eq!(options.dir(), Some(OsStr::new("/project")));
        assert_eq!(options.config(), None);
    }

    #[test]
    fn should_not_treat_the_separator_as_an_option_value() {
        let options = scan(&["papyrus", "--dir", "--", "--config", "late.yml"]);
        assert_eq!(options.dir(), None);
        assert_eq!(options.config(), None);
    }

    #[test]
    fn should_read_options_after_a_subcommand() {
        let options = scan(&["papyrus", "config", "list", "--dir", "/project"]);
        assert_eq!(options.dir(), Some(OsStr::new("/project")));
    }

    #[test]
    fn should_keep_the_last_value_when_an_option_is_repeated() {
        let options = scan(&["papyrus", "--dir", "/first", "--dir=/second"]);
        assert_eq!(options.dir(), Some(OsStr::new("/second")));
    }
}
