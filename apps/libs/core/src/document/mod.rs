//! Loading and rendering the document models.
//!
//! A Markdown record is projected from its YAML front matter and its body
//! sections; a `formatted-record` is projected from its HTML title and metadata
//! comment. The console view never writes to the project.

mod formatted;
mod front_matter;
mod list;
pub(crate) mod markdown;
mod members;
mod projection;
mod record;
mod render;
mod types;

pub use types::{DocumentRecord, DocumentRow, FieldValue, FormattedRecord, Member, Section};
