//! Configuration validation, layout creation, and the atomic write path.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::InitError;
use crate::model::Config;
use crate::validation;

use super::{CONFIG_FILE_NAME, InitOutcome, InitRequest, preflight, runtime};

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
    write_configuration(&configuration_path, &configuration)?;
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

fn write_configuration(path: &Path, config: &Config) -> Result<(), InitError> {
    let yaml = serde_yaml::to_string(config)
        .map_err(|error| InitError::Runtime(format!("cannot serialize configuration: {error}")))?;
    crate::storage::write_file(path, yaml.as_bytes()).map_err(runtime)
}
