//! Resolving a project-relative path for boundary checks.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Canonicalizes the path or its nearest existing ancestor.
pub(super) fn resolve_existing_ancestor(path: &Path) -> io::Result<PathBuf> {
    let mut current = path;
    loop {
        match fs::canonicalize(current) {
            Ok(resolved) => return Ok(resolved),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                current = current.parent().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::NotFound, "no existing ancestor")
                })?;
            }
            Err(error) => return Err(error),
        }
    }
}
