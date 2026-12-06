//! Loading and rendering the Markdown document models.
//!
//! A document record is projected from its YAML front matter and its body
//! sections. The console view renders the declared fields in field-sequence
//! order and never writes to the project.

mod front_matter;
pub(crate) mod markdown;
mod members;
mod projection;
mod record;
mod render;
mod types;

pub use types::{DocumentRecord, FieldValue, Member, Section};
