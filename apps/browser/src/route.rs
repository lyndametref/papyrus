//! The fixed browser route table and its single-pass percent decoding.

/// One resolved browser route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// `GET /types/<slug>/records`.
    List(String),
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
    let path = target.split('?').next().unwrap_or_default();
    let Some(decoded) = percent_decode(path) else {
        return Route::NotFound;
    };
    if let Some(slug) = list_slug(&decoded) {
        return Route::List(slug);
    }
    match asset_name(&decoded) {
        Some(name) => Route::Asset(name),
        None => Route::NotFound,
    }
}

fn list_slug(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/types/")?;
    let slug = rest.strip_suffix("/records")?;
    (!slug.is_empty() && !slug.contains('/')).then(|| slug.to_owned())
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
            Route::List("widget".to_owned())
        );
    }

    #[test]
    fn should_percent_decode_the_path_in_a_single_pass() {
        assert_eq!(
            parse("/types/wid%67et/records?expanded=x"),
            Route::List("widget".to_owned())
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
    fn should_resolve_a_bundled_asset() {
        assert_eq!(parse("/assets/app.css"), Route::Asset("app.css".to_owned()));
        assert_eq!(parse("/assets/a/b.css"), Route::NotFound);
    }
}
