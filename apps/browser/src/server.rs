//! The minimal server that serves the document list surface over loopback.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use papyrus_core::backlog::record::RecordError;
use papyrus_core::document::{DocumentRecord, FormattedRecord};
use papyrus_core::model::{Config, RecordModel};
use papyrus_core::sanitize::validate_name;

use crate::descriptor::DescriptorSet;
use crate::index::RecordIndex;
use crate::render;
use crate::route::{self, Route};
use crate::rows;
use crate::view;

/// One HTTP response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// HTTP status code.
    pub status: u16,
    /// Response content type.
    pub content_type: &'static str,
    /// Response body.
    pub body: String,
}

impl Response {
    fn ok(content_type: &'static str, body: String) -> Self {
        Self {
            status: 200,
            content_type,
            body,
        }
    }

    fn not_found() -> Self {
        Self {
            status: 404,
            content_type: "text/html; charset=utf-8",
            body: render::not_found(),
        }
    }

    fn internal_error() -> Self {
        Self {
            status: 500,
            content_type: "text/html; charset=utf-8",
            body: render::internal_error(),
        }
    }

    fn bad_request(field: &str, reason: &str) -> Self {
        Self {
            status: 400,
            content_type: "text/html; charset=utf-8",
            body: render::bad_request(field, reason),
        }
    }
}

/// The browser over one validated configuration snapshot.
#[derive(Debug)]
pub struct Browser {
    root: PathBuf,
    config: Config,
    descriptors: DescriptorSet,
}

impl Browser {
    /// Builds the browser from one validated configuration snapshot.
    #[must_use]
    pub fn new(project_root: &Path, config: &Config) -> Self {
        Self {
            root: project_root.to_path_buf(),
            config: config.clone(),
            descriptors: DescriptorSet::from_config(config),
        }
    }

    /// Handles one request target and returns its response.
    #[must_use]
    pub fn handle(&self, target: &str) -> Response {
        match route::parse(target) {
            Route::Asset(name) if name == "app.css" => {
                Response::ok("text/css; charset=utf-8", render::stylesheet().to_owned())
            }
            Route::Asset(name) if name == "app.js" => Response::ok(
                "text/javascript; charset=utf-8",
                render::script().to_owned(),
            ),
            Route::List { slug, expanded } => self.list(&slug, &expanded),
            Route::Record { id } => self.record(&id),
            Route::Asset(_) | Route::NotFound => Response::not_found(),
        }
    }

    fn list(&self, slug: &str, expanded: &[String]) -> Response {
        let Some(descriptor) = self.descriptors.get(slug) else {
            return Response::not_found();
        };
        match rows::load(&self.root, &self.config, descriptor) {
            Ok(rows) => Response::ok(
                "text/html; charset=utf-8",
                render::list(descriptor, &rows, expanded),
            ),
            Err(_) => Response::internal_error(),
        }
    }

    fn record(&self, id: &str) -> Response {
        if let Err(reason) = validate_name(id) {
            return Response::bad_request("identifier", reason);
        }
        let index = match RecordIndex::build(&self.root, &self.config) {
            Ok(index) => index,
            Err(_) => return Response::internal_error(),
        };
        let Some((_, slug)) = index.resolve(id) else {
            return Response::not_found();
        };
        let Some(descriptor) = self.descriptors.get(slug) else {
            return Response::not_found();
        };
        match descriptor.model {
            RecordModel::Simple | RecordModel::Grouped => {
                self.markdown(&descriptor.slug, id, &index)
            }
            RecordModel::Formatted => self.formatted(&descriptor.slug, id),
            RecordModel::Other(_) => Response::not_found(),
        }
    }

    fn markdown(&self, slug: &str, id: &str, index: &RecordIndex) -> Response {
        match DocumentRecord::load(&self.root, &self.config, slug, id) {
            Ok(record) => Response::ok("text/html; charset=utf-8", view::record(&record, index)),
            Err(RecordError::NotFound { .. }) => Response::not_found(),
            Err(_) => Response::internal_error(),
        }
    }

    fn formatted(&self, slug: &str, id: &str) -> Response {
        match FormattedRecord::load(&self.root, &self.config, slug, id) {
            Ok(record) => Response::ok("text/html; charset=utf-8", record.document),
            Err(RecordError::NotFound { .. }) => Response::not_found(),
            Err(_) => Response::internal_error(),
        }
    }
}

/// Serves the browser on `listener` until the listener fails.
///
/// # Errors
///
/// Returns the error from accepting a connection.
pub fn serve(listener: TcpListener, browser: Browser) -> std::io::Result<()> {
    for stream in listener.incoming() {
        let stream = stream?;
        if let Err(error) = respond(stream, &browser) {
            eprintln!("papyrus-browser: {error}");
        }
    }
    Ok(())
}

fn respond(mut stream: TcpStream, browser: &Browser) -> std::io::Result<()> {
    let Some(target) = request_target(&mut stream)? else {
        return write_response(
            &mut stream,
            &Response::bad_request("request", "must be a GET request with a target"),
        );
    };
    write_response(&mut stream, &browser.handle(&target))
}

fn request_target(stream: &mut TcpStream) -> std::io::Result<Option<String>> {
    let mut reader = BufReader::new(stream);
    let mut request = String::new();
    if reader.read_line(&mut request)? == 0 {
        return Ok(None);
    }
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }
    let mut parts = request.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(target)) => Ok(Some(target.to_owned())),
        _ => Ok(None),
    }
}

fn write_response(stream: &mut TcpStream, response: &Response) -> std::io::Result<()> {
    let body = response.body.as_bytes();
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.status,
        reason(response.status),
        response.content_type,
        body.len()
    )?;
    stream.write_all(body)
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Internal Server Error",
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use papyrus_core::model::Config;

    use super::Browser;

    fn browser() -> Browser {
        let config: Config = serde_yaml::from_str(
            "project_name: demo\ndoc_directory: docs/\ndocument_types:\n  widget:\n    prefix: WGT\n    directory: widgets/\n",
        )
        .expect("the test configuration parses");
        Browser::new(Path::new("."), &config)
    }

    #[test]
    fn should_render_a_list_for_a_configured_slug() {
        let response = browser().handle("/types/widget/records");
        assert_eq!(response.status, 200);
        assert!(response.body.contains("class=\"record-list\""));
    }

    #[test]
    fn should_render_the_not_found_page_for_an_unknown_slug() {
        let response = browser().handle("/types/missing/records");
        assert_eq!(response.status, 404);
        assert!(response.body.contains("Page not found"));
    }

    #[test]
    fn should_render_the_not_found_page_for_an_unknown_asset() {
        let response = browser().handle("/assets/missing.css");
        assert_eq!(response.status, 404);
    }
}
