//! Detecting destination conflicts before a folder move.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::ConfigError;

use super::{io_error, validation};

/// Rejects a destination that exists but is not a folder.
pub(super) fn ensure_destination_directory(
    destination: &Path,
    selector: &str,
) -> Result<(), ConfigError> {
    if destination.is_dir() {
        return Ok(());
    }
    Err(validation(selector, "the destination is not a directory"))
}

/// Rejects any source entry whose relative path already exists at the destination.
pub(super) fn ensure_no_conflicts(
    source: &Path,
    destination: &Path,
    selector: &str,
) -> Result<(), ConfigError> {
    let mut entries = Vec::new();
    collect_relative(source, Path::new(""), &mut entries)
        .map_err(|error| io_error(selector, source, error))?;
    for relative in entries {
        if entry_exists(&destination.join(&relative)) {
            return Err(validation(
                selector,
                &format!(
                    "conflict: {} already exists at the destination",
                    relative.display()
                ),
            ));
        }
    }
    Ok(())
}

fn collect_relative(directory: &Path, prefix: &Path, entries: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let relative = prefix.join(entry.file_name());
        entries.push(relative.clone());
        if entry.file_type()?.is_dir() {
            collect_relative(&entry.path(), &relative, entries)?;
        }
    }
    Ok(())
}

fn entry_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}
