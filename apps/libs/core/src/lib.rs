//! Shared core library for Papyrus: configuration model, Seed, and initialization.

pub mod backlog;
pub mod config;
pub mod document;
pub mod error;
pub mod init;
pub mod model;
pub mod sanitize;
pub mod seed;
mod storage;
#[cfg(feature = "test-instrumentation")]
#[doc(hidden)]
pub mod test_instrumentation;
pub mod validation;

#[cfg(test)]
pub(crate) mod test_support;

pub use error::InitError;
pub use init::{
    InitOutcome, InitRequest, InitSelection, initialize, initialize_selected,
    initialize_selected_prompted,
};
