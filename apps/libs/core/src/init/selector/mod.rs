//! Full-screen record-type selector used by `init`.

mod degraded;
mod keys;
mod render;
mod row;
mod screen;
mod state;
mod terminal;

pub use degraded::confirm as confirm_degraded;
pub use keys::{ByteKeySource, Key, KeySource};
pub use render::render;
pub use screen::run;
pub use state::SelectorState;
pub use terminal::{
    Size, SizeSource, SttySizeSource, SttyTerminalMode, TerminalMode, interactive_available,
};
