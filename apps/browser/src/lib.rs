//! The Papyrus browser: a server-rendered document list surface.

mod descriptor;
mod index;
mod markdown;
mod render;
mod route;
mod rows;
mod server;
mod view;

pub use server::{Browser, Response, serve};
