//! Moving and copying the entries of a relocated folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::ConfigError;

use super::{MoveReport, io_error};

/// Moves the source folder with one rename, or copy-then-remove across devices.
pub(super) fn move_whole(
    source: &Path,
    destination: &Path,
    selector: &str,
) -> Result<MoveReport, ConfigError> {
    match fs::rename(source, destination) {
        Ok(()) => Ok(MoveReport { non_atomic: false }),
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
            copy_then_remove(source, destination)
                .map_err(|error| io_error(selector, destination, error))?;
            Ok(MoveReport { non_atomic: true })
        }
        Err(error) => Err(io_error(selector, destination, error)),
    }
}

/// Moves every top-level entry into an existing destination, undoing on failure.
pub(super) fn merge(
    source: &Path,
    destination: &Path,
    selector: &str,
) -> Result<MoveReport, ConfigError> {
    let mut moved = Vec::new();
    let mut non_atomic = false;
    for entry in fs::read_dir(source).map_err(|error| io_error(selector, source, error))? {
        let entry = entry.map_err(|error| io_error(selector, source, error))?;
        let from = entry.path();
        let to = destination.join(entry.file_name());
        match move_entry(&from, &to) {
            Ok(copied) => {
                non_atomic |= copied;
                moved.push((to, from, copied));
            }
            Err(error) => {
                return Err(merge_error(selector, &from, &to, error, &moved));
            }
        }
    }
    fs::remove_dir(source)
        .map_err(|error| merge_error(selector, source, destination, error, &moved))?;
    Ok(MoveReport { non_atomic })
}

/// Moves one entry, returning whether a cross-device copy was used.
fn move_entry(from: &Path, to: &Path) -> io::Result<bool> {
    match fs::rename(from, to) {
        Ok(()) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
            copy_tree(from, to)?;
            remove_entry(from)?;
            Ok(true)
        }
        Err(error) => Err(error),
    }
}

/// Copies a folder tree and removes the source, for a cross-device move.
fn copy_then_remove(source: &Path, destination: &Path) -> io::Result<()> {
    copy_tree(source, destination)?;
    fs::remove_dir_all(source)
}

fn copy_tree(source: &Path, destination: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.is_dir() {
        fs::create_dir(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(&entry.path(), &destination.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if metadata.file_type().is_symlink() {
        return copy_symlink(source, destination);
    }
    fs::copy(source, destination).map(|_| ())
}

#[cfg(unix)]
fn copy_symlink(source: &Path, destination: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(source)?, destination)
}

#[cfg(not(unix))]
fn copy_symlink(_source: &Path, _destination: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "copying a symbolic link is unsupported",
    ))
}

fn remove_entry(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Reverts the already-moved entries and returns the first rollback failure.
fn rollback(moved: &[(PathBuf, PathBuf, bool)]) -> Option<String> {
    let mut failure = None;
    for (from, to, copied) in moved.iter().rev() {
        let result = if *copied {
            copy_tree(from, to).and_then(|()| remove_entry(from))
        } else {
            fs::rename(from, to)
        };
        if let Err(error) = result
            && failure.is_none()
        {
            failure = Some(format!("{}: {error}", from.display()));
        }
    }
    failure
}

fn merge_error(
    selector: &str,
    from: &Path,
    to: &Path,
    error: io::Error,
    moved: &[(PathBuf, PathBuf, bool)],
) -> ConfigError {
    let mut message = format!(
        "{selector}: cannot move {} to {}: {error}",
        from.display(),
        to.display()
    );
    if let Some(failure) = rollback(moved) {
        message.push_str(&format!("; rollback failed: {failure}"));
    }
    ConfigError::Io(message)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::test_support::TestDir;

    use super::copy_then_remove;

    #[test]
    fn should_copy_then_remove_the_source_for_a_non_atomic_move() {
        let dir = TestDir::new();
        fs::create_dir_all(dir.path().join("widgets/notes")).expect("notes folder is created");
        fs::write(dir.path().join("widgets/WGT-001.md"), "record").expect("record is written");
        fs::write(dir.path().join("widgets/notes/readme.md"), "note").expect("note is written");
        let source = dir.path().join("widgets");
        let destination = dir.path().join("drafts");

        copy_then_remove(&source, &destination).expect("copy-then-remove succeeds");

        assert_eq!(
            fs::read_to_string(destination.join("WGT-001.md")).expect("record reads"),
            "record"
        );
        assert_eq!(
            fs::read_to_string(destination.join("notes/readme.md")).expect("note reads"),
            "note"
        );
        assert!(!source.exists());
    }
}
