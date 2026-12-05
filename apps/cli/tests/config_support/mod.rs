//! Shared fixtures for the `config` CLI integration tests.

use std::fs;

use crate::common::TempProject;

/// The baseline configuration document written before each test body.
pub const BASE: &str = include_str!("../../../test-fixtures/config/base.yml");

/// Writes the baseline configuration followed by `body`.
pub fn write_config(project: &TempProject, body: &str) {
    fs::write(project.config_path(), format!("{BASE}{body}")).expect("configuration is written");
}
