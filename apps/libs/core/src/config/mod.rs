//! Loading the effective project configuration.

mod decisions;
mod defaults;
mod list;
mod path;
mod relocate;
mod selector;
mod unknown;
mod unset;
mod write;

#[cfg(test)]
mod registry_tests;
#[cfg(test)]
mod relocate_tests;
#[cfg(test)]
mod set_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unset_tests;

use std::fmt;
use std::path::Path;

use crate::model::Config;

pub(crate) use defaults::display_name;

/// How strictly the loader treats an invalid configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadMode {
    /// Reject an invalid configuration with a validation outcome.
    Strict,
    /// Return the effective configuration with its diagnostics for repair commands.
    Tolerant,
}

/// A failure while loading the project configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The configuration or a decision-corpus file or folder could not be read,
    /// or a path could not be resolved inside the project.
    Io(String),
    /// The configuration is not a valid document and cannot be listed.
    Parse(String),
    /// The effective configuration or the decision corpus is invalid.
    Validation(Vec<String>),
    /// The effective configuration cannot be serialized for output.
    Serialization(String),
}

impl ConfigError {
    /// Returns the process exit code for this failure.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Io(_) | Self::Serialization(_) => 1,
            Self::Parse(_) | Self::Validation(_) => 4,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) | Self::Parse(message) | Self::Serialization(message) => {
                formatter.write_str(message)
            }
            Self::Validation(diagnostics) => formatter.write_str(&diagnostics.join("; ")),
        }
    }
}

impl std::error::Error for ConfigError {}

/// A configuration loaded from disk with every declared default resolved.
#[derive(Debug)]
pub struct LoadedConfig {
    source: serde_yaml::Value,
    effective: Config,
    warnings: Vec<String>,
}

impl LoadedConfig {
    /// Returns the source document exactly as parsed from the file.
    #[must_use]
    pub fn source(&self) -> &serde_yaml::Value {
        &self.source
    }

    /// Returns the effective configuration with defaults resolved.
    #[must_use]
    pub fn effective(&self) -> &Config {
        &self.effective
    }

    /// Returns one warning location per unknown attribute.
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Returns one line per effective configuration leaf.
    #[must_use]
    pub fn list_lines(&self) -> Vec<String> {
        list::leaves(&self.effective, &self.source)
            .iter()
            .map(list::Leaf::line)
            .collect()
    }

    /// Returns the effective leaves as a JSON array of path and value objects.
    ///
    /// # Errors
    ///
    /// Returns a serialization error when the leaves cannot be encoded.
    pub fn list_json(&self) -> Result<String, serde_json::Error> {
        let leaves: Vec<_> = list::leaves(&self.effective, &self.source)
            .into_iter()
            .map(|leaf| serde_json::json!({ "path": leaf.selector, "value": leaf.value }))
            .collect();
        serde_json::to_string(&leaves)
    }

    /// Returns the effective value of one leaf as display text.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Validation`] when `selector` does not resolve to
    /// exactly one configuration leaf.
    pub fn get_text(&self, selector: &str) -> Result<String, ConfigError> {
        selector::resolve(&self.effective, &self.source, selector)
            .map(|value| list::display(&value))
    }

    /// Returns the effective value of one leaf as machine-readable JSON.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Validation`] when `selector` does not resolve to
    /// exactly one configuration leaf, and [`ConfigError::Serialization`] when
    /// the value cannot be encoded.
    pub fn get_json(&self, selector: &str) -> Result<String, ConfigError> {
        let value = selector::resolve(&self.effective, &self.source, selector)?;
        serde_json::to_string(&value).map_err(|error| ConfigError::Serialization(error.to_string()))
    }

    /// Sets one scalar leaf or the document-type slot list, validates the
    /// resulting configuration, and writes it.
    ///
    /// The source document is preserved apart from the addressed key, so
    /// unknown attributes and untouched keys survive the write. A comma-separated
    /// value for `document_types.<slug>.slots` is stored as an ordered list.
    /// Nothing is written when the selector does not resolve, the value is not a
    /// writable shape, or the resulting configuration is invalid.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Validation`] when the selector does not resolve
    /// to a writable leaf or list key, the value cannot be parsed, the value does
    /// not fit the leaf, or the resulting configuration is invalid.
    /// [`ConfigError::Serialization`] and [`ConfigError::Io`] report a failure
    /// to encode or write the updated document.
    pub fn set(
        &mut self,
        project_root: &Path,
        path: &Path,
        selector: &str,
        value: &str,
    ) -> Result<ConfigOutcome, ConfigError> {
        write::set(self, project_root, path, selector, value)
    }

    /// Removes one scalar or collection key, validates the result, and writes it.
    ///
    /// The source document is preserved apart from the addressed key, so
    /// unknown attributes and untouched keys survive the write. Removing a
    /// scalar restores its declared default; removing `statuses` or `slots`
    /// restores the collection default. Nothing is written when the selector
    /// does not resolve to a removable key or the resulting configuration is
    /// invalid.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Validation`] when the selector does not resolve
    /// to a removable scalar or collection key, or the resulting configuration
    /// is invalid. [`ConfigError::Serialization`] and [`ConfigError::Io`]
    /// report a failure to encode or write the updated document.
    pub fn unset(
        &mut self,
        project_root: &Path,
        path: &Path,
        selector: &str,
    ) -> Result<ConfigOutcome, ConfigError> {
        unset::unset(self, project_root, path, selector)
    }
}

/// The result of setting or unsetting one configuration key.
#[derive(Debug)]
pub struct ConfigOutcome {
    selector: String,
    value: serde_json::Value,
    note: Option<String>,
}

impl ConfigOutcome {
    /// Returns the outcome as one human-readable `selector: value` line.
    #[must_use]
    pub fn line(&self) -> String {
        format!("{}: {}", self.selector, list::display(&self.value))
    }

    /// Returns a diagnostic note, such as a non-atomic folder move.
    #[must_use]
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Returns the outcome as a machine-readable JSON object.
    ///
    /// # Errors
    ///
    /// Returns a serialization error when the value cannot be encoded.
    pub fn json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&serde_json::json!({ "path": self.selector, "value": self.value }))
    }
}

/// Loads a configuration file for a project and resolves its declared defaults.
///
/// `project_root` is the project directory that relative folders resolve
/// against; it is also the root of the decision corpus checked at load.
///
/// # Errors
///
/// Returns [`ConfigError::Io`] when the file or a decision folder cannot be
/// read or the decision root resolves outside the project, and
/// [`ConfigError::Parse`] when the text is not UTF-8 YAML.
/// [`ConfigError::Validation`] is returned only in [`LoadMode::Strict`], when
/// the effective configuration or the decision corpus is invalid;
/// [`LoadMode::Tolerant`] returns the configuration even when validation
/// reports diagnostics.
pub fn load(project_root: &Path, path: &Path, mode: LoadMode) -> Result<LoadedConfig, ConfigError> {
    let source = read_source(path)?;
    let effective = effective_from(&source, path)?;
    let warnings = unknown::collect(&effective);
    let diagnostics = validate_effective(&effective, project_root)?;
    if mode == LoadMode::Strict && !diagnostics.is_empty() {
        return Err(ConfigError::Validation(diagnostics));
    }
    Ok(LoadedConfig {
        source,
        effective,
        warnings,
    })
}

/// Validates an effective configuration and its decision corpus.
fn validate_effective(effective: &Config, project_root: &Path) -> Result<Vec<String>, ConfigError> {
    let mut diagnostics = crate::validation::validate(effective)
        .err()
        .unwrap_or_default();
    decisions::validate(effective, project_root, &mut diagnostics).map_err(|error| {
        ConfigError::Io(format!(
            "{}: {error}",
            project_root.join(&effective.decision_directory).display()
        ))
    })?;
    Ok(diagnostics)
}

fn read_source(path: &Path) -> Result<serde_yaml::Value, ConfigError> {
    let bytes = std::fs::read(path)
        .map_err(|error| ConfigError::Io(format!("{}: {error}", path.display())))?;
    let text = String::from_utf8(bytes)
        .map_err(|error| ConfigError::Parse(format!("{}: {error}", path.display())))?;
    serde_yaml::from_str(&text)
        .map_err(|error| ConfigError::Parse(format!("{}: {error}", path.display())))
}

fn effective_from(source: &serde_yaml::Value, path: &Path) -> Result<Config, ConfigError> {
    // The parsed source is cloned so `LoadedConfig` can keep it verbatim: later
    // writes need the exact source document, including unknown attributes,
    // while deserializing the model consumes its input.
    let mut effective: Config = serde_yaml::from_value(source.clone())
        .map_err(|error| ConfigError::Parse(format!("{}: {error}", path.display())))?;
    defaults::apply(&mut effective);
    Ok(effective)
}
