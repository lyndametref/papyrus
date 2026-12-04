//! Prompted value rendering, sanitization, and duplicate rejection.

use std::collections::HashSet;
use std::io::{self, BufRead, Write};

use crate::{sanitize, validation};

const INVALID_PREFIX: &str = "invalid prefix; must not be empty or contain whitespace, control characters, or path separators";
const INVALID_FOLDER: &str = "invalid folder; must be a relative directory inside the project";
const DUPLICATE_PREFIX: &str = "duplicate prefix";
const DUPLICATE_FOLDER: &str = "duplicate folder";

/// The validation applied to one prompted value.
#[derive(Clone, Copy)]
pub(super) enum Rule {
    Prefix,
    Folder,
}

impl Rule {
    fn check(self, value: &str, seen: &HashSet<String>) -> Result<(), &'static str> {
        match self {
            Self::Prefix if !validation::is_valid_prefix(value) => Err(INVALID_PREFIX),
            Self::Prefix if seen.contains(value) => Err(DUPLICATE_PREFIX),
            Self::Folder if !sanitize::is_valid_relative_directory(value) => Err(INVALID_FOLDER),
            Self::Folder if seen.contains(value) => Err(DUPLICATE_FOLDER),
            Self::Prefix | Self::Folder => Ok(()),
        }
    }
}

pub(super) fn ask<R: BufRead, W: Write>(
    reader: &mut R,
    out: &mut W,
    label: &str,
    default: &str,
    rule: Rule,
    seen: &mut HashSet<String>,
) -> io::Result<String> {
    loop {
        write!(out, "{label} [{default}]: ")?;
        out.flush()?;
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "input ended during init prompts",
            ));
        }
        let answer = line.trim_end_matches(['\n', '\r']);
        let value = if answer.is_empty() { default } else { answer };
        match rule.check(value, seen) {
            Ok(()) => {
                seen.insert(value.to_owned());
                return Ok(value.to_owned());
            }
            Err(reason) => writeln!(out, "{reason}; default is {default}")?,
        }
    }
}
