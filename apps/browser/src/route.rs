//! The fixed browser route table and its single-pass percent decoding.

/// One resolved browser route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// `GET /types/<slug>/records`, with the named expanded groups.
    List {
        /// Configured document-type slug.
        slug: String,
        /// Groups named by the repeatable `expanded` query value.
        expanded: Vec<String>,
    },
    /// `GET /records/{id}`, the single-record view.
    Record {
        /// Decoded record identifier.
        id: String,
    },
    /// A bundled asset under `/assets/`.
    Asset(String),
    /// No route matches; the shared not-found page is served.
    NotFound,
}

/// Resolves a request target against the fixed route table.
///
/// The target is percent-decoded in a single pass before lookup. A decoded
/// value is only ever matched against the table or the configured slug set; it
/// is never joined to a filesystem path.
#[must_use]
pub fn parse(target: &str) -> Route {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let Some(decoded) = percent_decode(path) else {
        return Route::NotFound;
    };
    if let Some(slug) = list_slug(&decoded) {
        return Route::List {
            slug,
            expanded: expanded_groups(query),
        };
    }
    if let Some(id) = record_id(&decoded) {
        return Route::Record { id };
    }
    match asset_name(&decoded) {
        Some(name) => Route::Asset(name),
        None => Route::NotFound,
    }
}

fn expanded_groups(query: &str) -> Vec<String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .filter(|(key, _)| *key == "expanded")
        .filter_map(|(_, value)| percent_decode(value))
        .collect()
}

fn list_slug(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/types/")?;
    let slug = rest.strip_suffix("/records")?;
    (!slug.is_empty() && !slug.contains('/')).then(|| slug.to_owned())
}

fn record_id(path: &str) -> Option<String> {
    let id = path.strip_prefix("/records/")?;
    (!id.is_empty() && !id.contains('/')).then(|| id.to_owned())
}

fn asset_name(path: &str) -> Option<String> {
    let name = path.strip_prefix("/assets/")?;
    (!name.is_empty() && !name.contains('/')).then(|| name.to_owned())
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = hex(bytes.get(index + 1)?)?;
            let low = hex(bytes.get(index + 2)?)?;
            decoded.push(high * 16 + low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

fn hex(byte: &u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Route, parse};

    #[test]
    fn should_resolve_a_list_route_from_the_configured_slug() {
        assert_eq!(
            parse("/types/widget/records"),
            Route::List {
                slug: "widget".to_owned(),
                expanded: Vec::new(),
            }
        );
    }

    #[test]
    fn should_percent_decode_the_path_in_a_single_pass() {
        assert_eq!(
            parse("/types/wid%67et/records?expanded=x"),
            Route::List {
                slug: "widget".to_owned(),
                expanded: vec!["x".to_owned()],
            }
        );
    }

    #[test]
    fn should_collect_every_expanded_query_value() {
        assert_eq!(
            parse("/types/widget/records?expanded=A&sort=id&expanded=B"),
            Route::List {
                slug: "widget".to_owned(),
                expanded: vec!["A".to_owned(), "B".to_owned()],
            }
        );
    }

    #[test]
    fn should_return_not_found_for_an_unknown_route_or_bad_encoding() {
        assert_eq!(parse("/nowhere"), Route::NotFound);
        assert_eq!(parse("/types/widget"), Route::NotFound);
        assert_eq!(parse("/types/a%2Fb/records"), Route::NotFound);
        assert_eq!(parse("/types/%zz/records"), Route::NotFound);
    }

    #[test]
    fn should_resolve_a_single_record_route_without_joining_a_path() {
        assert_eq!(
            parse("/records/WGT-001"),
            Route::Record {
                id: "WGT-001".to_owned(),
            }
        );
        assert_eq!(
            parse("/records/PNG%0A001"),
            Route::Record {
                id: "PNG\n001".to_owned(),
            }
        );
        assert_eq!(parse("/records/a%2Fb"), Route::NotFound);
        assert_eq!(parse("/records/"), Route::NotFound);
        assert_eq!(parse("/records/a/b"), Route::NotFound);
    }

    #[test]
    fn should_resolve_a_bundled_asset() {
        assert_eq!(parse("/assets/app.css"), Route::Asset("app.css".to_owned()));
        assert_eq!(parse("/assets/a/b.css"), Route::NotFound);
    }
}
