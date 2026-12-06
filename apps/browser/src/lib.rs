//! The Papyrus browser: a server-rendered document list surface.

mod descriptor;
mod render;
mod route;
mod rows;
mod server;

pub use server::{Browser, Response, serve};
