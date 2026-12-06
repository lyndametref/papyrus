//! Shared filesystem fixture for core unit tests.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// The baseline configuration document written before each test body.
pub(crate) const BASE_CONFIG: &str = include_str!("../../../test-fixtures/config/base.yml");

/// Writes the baseline configuration followed by `body`.
pub(crate) fn write_config(dir: &TestDir, body: &str) -> PathBuf {
    let path = dir.path().join("papyrus.config.yml");
    std::fs::write(&path, format!("{BASE_CONFIG}{body}")).expect("configuration is written");
    path
}

/// Parses the compiled Seed for a unit test.
pub(crate) fn seed_config() -> crate::model::Config {
    crate::seed::seed_config().expect("Seed must parse")
}

/// Parses the compiled Seed with a recognizable display name.
pub(crate) fn demo_config() -> crate::model::Config {
    let mut config = seed_config();
    config.project_name = "Demo".to_owned();
    config
}

/// Asserts that a rendered view parses to the expected JSON value.
pub(crate) fn assert_json(
    rendered: Result<String, crate::backlog::record::RecordError>,
    expected: serde_json::Value,
) {
    let rendered = rendered.expect("view renders");
    let value: serde_json::Value = serde_json::from_str(&rendered).expect("output is json");
    assert_eq!(value, expected);
}

/// A unique temporary directory removed when dropped.
pub struct TestDir {
    path: PathBuf,
}

/// Writes a text file under the test directory, creating its parent folders.
pub(crate) fn write_text(dir: &TestDir, relative: &str, text: &str) -> PathBuf {
    let path = dir.path().join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("fixture folder must be created");
    }
    std::fs::write(&path, text).expect("fixture file must be written");
    path
}

/// Writes a managed decision file with a front-matter identifier.
pub(crate) fn write_decision(dir: &TestDir, relative: &str, identifier: &str) -> PathBuf {
    write_text(
        dir,
        relative,
        &format!("---\nid: {identifier}\ntitle: Test\n---\n# Test\n"),
    )
}

impl TestDir {
    /// Creates an empty unique temporary directory.
    #[must_use]
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("papyrus-core-{}-{nanos}-{id}", std::process::id()));
        std::fs::create_dir_all(&path).expect("test directory must be created");
        Self { path }
    }

    /// Returns the directory path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Default for TestDir {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
