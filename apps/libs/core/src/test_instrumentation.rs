//! Test-only, in-memory counters for record reads, parses, and directory scans.
//!
//! The module is compiled only with the `test-instrumentation` feature, which
//! the browser integration tests enable through a dev-dependency. It keeps no
//! persistent state and creates no cache, index, or sidecar file.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

static RECORD_READS: AtomicUsize = AtomicUsize::new(0);
static RECORD_PARSES: AtomicUsize = AtomicUsize::new(0);
static DIRECTORY_SCANS: AtomicUsize = AtomicUsize::new(0);
static ARCHIVE_SCANS: AtomicUsize = AtomicUsize::new(0);

/// A snapshot of the counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Record files read.
    pub record_reads: usize,
    /// Record texts parsed.
    pub record_parses: usize,
    /// Record directories listed.
    pub directory_scans: usize,
    /// Record directories listed under an `archive/` folder.
    pub archive_scans: usize,
}

/// Resets every counter to zero.
pub fn reset() {
    RECORD_READS.store(0, Ordering::Relaxed);
    RECORD_PARSES.store(0, Ordering::Relaxed);
    DIRECTORY_SCANS.store(0, Ordering::Relaxed);
    ARCHIVE_SCANS.store(0, Ordering::Relaxed);
}

/// Returns the current counter values.
#[must_use]
pub fn counts() -> Counts {
    Counts {
        record_reads: RECORD_READS.load(Ordering::Relaxed),
        record_parses: RECORD_PARSES.load(Ordering::Relaxed),
        directory_scans: DIRECTORY_SCANS.load(Ordering::Relaxed),
        archive_scans: ARCHIVE_SCANS.load(Ordering::Relaxed),
    }
}

pub(crate) fn record_read() {
    RECORD_READS.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn record_parse() {
    RECORD_PARSES.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn directory_scan(path: &Path) {
    DIRECTORY_SCANS.fetch_add(1, Ordering::Relaxed);
    if path.file_name().is_some_and(|name| name == "archive") {
        ARCHIVE_SCANS.fetch_add(1, Ordering::Relaxed);
    }
}
