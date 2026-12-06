//! The identifier index that resolves route identifiers and reference values.
//!
//! The index is built from the configured type directories and their
//! `archive/` subfolders; it is never a path lookup of a request value.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use papyrus_core::backlog::record::RecordError;
use papyrus_core::model::{Config, RecordModel};

/// One identifier and the configured type that owns it.
#[derive(Debug)]
pub struct RecordIndex {
    entries: HashMap<String, String>,
}

impl RecordIndex {
    /// Builds the index from the active and archived files of every configured
    /// document type.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError::Io`] when a configured directory or one of its
    /// entries cannot be read.
    pub fn build(project_root: &Path, config: &Config) -> Result<Self, RecordError> {
        let mut entries = HashMap::new();
        for (slug, entry) in &config.document_types {
            let extension = match entry.model {
                RecordModel::Simple | RecordModel::Grouped => "md",
                RecordModel::Formatted => "html",
                RecordModel::Other(_) => continue,
            };
            let base = project_root
                .join(&config.doc_directory)
                .join(&entry.directory);
            collect(&base, extension, slug, &mut entries)?;
            collect(&base.join("archive"), extension, slug, &mut entries)?;
        }
        Ok(Self { entries })
    }

    /// Returns the canonical identifier and configured slug of `id`, if any
    /// record resolves.
    #[must_use]
    pub fn resolve(&self, id: &str) -> Option<(&str, &str)> {
        self.entries
            .get_key_value(id)
            .map(|(id, slug)| (id.as_str(), slug.as_str()))
    }
}

fn collect(
    directory: &Path,
    extension: &str,
    slug: &str,
    entries: &mut HashMap<String, String>,
) -> Result<(), RecordError> {
    let Some(listing) = listing(directory)? else {
        return Ok(());
    };
    for entry in listing {
        let entry =
            entry.map_err(|error| RecordError::Io(format!("{}: {error}", directory.display())))?;
        if let Some(id) = identifier(&entry.path(), extension) {
            entries
                .entry(id.to_owned())
                .or_insert_with(|| slug.to_owned());
        }
    }
    Ok(())
}

fn listing(directory: &Path) -> Result<Option<fs::ReadDir>, RecordError> {
    match fs::read_dir(directory) {
        Ok(listing) => Ok(Some(listing)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(RecordError::Io(format!("{}: {error}", directory.display()))),
    }
}

fn identifier<'a>(path: &'a Path, extension: &str) -> Option<&'a str> {
    if !path.is_file() || path.extension() != Some(OsStr::new(extension)) {
        return None;
    }
    path.file_stem().and_then(OsStr::to_str)
}
