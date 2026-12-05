//! Atomic UTF-8 file writes shared by every persisted configuration path.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Writes `contents` to `destination` through a temporary file and a rename.
pub(crate) fn write_file(destination: &Path, contents: &[u8]) -> std::io::Result<()> {
    let temporary = temporary_path(destination);
    write_new_then_rename(&temporary, destination, contents)
}

/// Writes `contents` to an exclusively created temporary file, then renames it.
///
/// A pre-existing temporary file is never overwritten, and a failed write
/// removes the temporary file so the destination keeps its old content.
pub(crate) fn write_new_then_rename(
    temporary: &Path,
    destination: &Path,
    contents: &[u8],
) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)?;
    let result = file
        .write_all(contents)
        .and_then(|()| fs::rename(temporary, destination));
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn temporary_path(destination: &Path) -> PathBuf {
    let directory = destination.parent().unwrap_or_else(|| Path::new("."));
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("configuration");
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    directory.join(format!(".{name}.{}.{sequence}.tmp", std::process::id()))
}
