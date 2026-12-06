//! The `papyrus-browser` binary: serve the local document browser.

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;

use papyrus_browser::{Browser, serve};
use papyrus_core::config::{LoadMode, load};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let root = project_root()?;
    let config_path = root.join("papyrus.config.yml");
    let loaded = load(&root, &config_path, LoadMode::Strict).map_err(|error| error.to_string())?;
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|error| format!("cannot bind a loopback port: {error}"))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("cannot read the listener address: {error}"))?;
    println!("http://{address}/");
    serve(listener, Browser::new(&root, loaded.effective()))
        .map_err(|error| format!("the server stopped: {error}"))
}

fn project_root() -> Result<PathBuf, String> {
    let mut arguments = std::env::args().skip(1);
    if let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--dir" => {
                let value = arguments
                    .next()
                    .ok_or_else(|| "--dir requires a project path".to_owned())?;
                return Ok(PathBuf::from(value));
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    match std::env::var_os("PAPYRUS_DIR") {
        Some(value) => Ok(PathBuf::from(value)),
        None => std::env::current_dir().map_err(|error| error.to_string()),
    }
}
