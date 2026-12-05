//! Shared fixtures and helpers for the configuration unit tests.

use super::ConfigError;
use super::list::PathStep;

/// A minimal `widget` document type.
pub(super) const WIDGET: &str =
    "document_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n";

/// A document with unknown, untouched, and to-be-removed attributes.
pub(super) const PRESERVED: &str = "unknown_top: 1\ntask_prefix: PROJ\ndocument_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n    record_name: Term\n    template: x\n  format:\n    prefix: FMT\n    directory: formats/\n";

/// Asserts that `error` is a single validation outcome with exit code 4.
pub(super) fn assert_validation(error: ConfigError) -> Vec<String> {
    let ConfigError::Validation(diagnostics) = error else {
        panic!("expected a validation outcome, got {error:?}");
    };
    assert_eq!(diagnostics.len(), 1, "diagnostics: {diagnostics:?}");
    assert_eq!(ConfigError::Validation(diagnostics.clone()).exit_code(), 4);
    diagnostics
}

/// Builds a source path from `(key, index)` steps.
pub(super) fn path(steps: &[(&str, Option<usize>)]) -> Vec<PathStep> {
    steps
        .iter()
        .map(|(key, index)| match index {
            Some(index) => PathStep::Index(*index),
            None => PathStep::Key((*key).to_owned()),
        })
        .collect()
}
