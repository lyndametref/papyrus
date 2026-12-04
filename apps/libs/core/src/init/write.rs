//! Configuration validation, layout creation, and the atomic write path.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::InitError;
use crate::model::Config;
use crate::validation;

use super::{CONFIG_FILE_NAME, InitOutcome, InitRequest, preflight, runtime};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) fn persist_configuration(
    request: InitRequest,
    configuration: Config,
) -> Result<InitOutcome, InitError> {
    validation::validate(&configuration).map_err(InitError::Validation)?;
    let InitRequest {
        project_dir, force, ..
    } = request;
    let requested_configuration = project_dir.join(CONFIG_FILE_NAME);
    if configuration_entry_exists(&requested_configuration) && !force {
        return Err(InitError::Conflict {
            path: requested_configuration,
        });
    }

    fs::create_dir_all(&project_dir).map_err(runtime)?;
    let project_dir = fs::canonicalize(&project_dir).map_err(runtime)?;
    let configuration_path = project_dir.join(CONFIG_FILE_NAME);
    let layout = preflight::layout_paths(&project_dir, &configuration);
    preflight::check(&project_dir, &layout, &configuration_path)?;
    create_layout(&layout)?;
    write_configuration(&project_dir, &configuration_path, &configuration)?;
    Ok(InitOutcome {
        project_dir,
        configuration,
        configuration_path,
    })
}

fn configuration_entry_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn create_layout(layout: &[PathBuf]) -> Result<(), InitError> {
    for path in layout {
        fs::create_dir_all(path).map_err(runtime)?;
    }
    Ok(())
}

fn write_configuration(project_dir: &Path, path: &Path, config: &Config) -> Result<(), InitError> {
    let yaml = serde_yaml::to_string(config)
        .map_err(|error| InitError::Runtime(format!("cannot serialize configuration: {error}")))?;
    let temporary = temporary_path(project_dir);
    write_atomically(&temporary, path, yaml.as_bytes())
}

pub(super) fn write_atomically(
    temporary: &Path,
    destination: &Path,
    contents: &[u8],
) -> Result<(), InitError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(runtime)?;
    let result = file
        .write_all(contents)
        .and_then(|()| fs::rename(temporary, destination));
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result.map_err(runtime)
}

fn temporary_path(project_dir: &Path) -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    project_dir.join(format!(
        ".{CONFIG_FILE_NAME}.{}.{sequence}.tmp",
        std::process::id()
    ))
}
