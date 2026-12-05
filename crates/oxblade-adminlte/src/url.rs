use std::{fmt, str::FromStr};

/// An application-resolved link or asset URL safe to put into a quoted HTML attribute.
///
/// This is a conservative replacement for the PHP asset and menu URL helpers'
/// permissive output. Only HTTP(S), single-slash rooted paths and fragments are
/// accepted. Escape the value for HTML separately; this type does not mark HTML as trusted.
///
/// ```
/// use oxblade_adminlte::SafeUrl;
/// let asset: SafeUrl = "/assets/adminlte.css".parse()?;
/// assert_eq!(asset.as_str(), "/assets/adminlte.css");
/// # Ok::<(), oxblade_adminlte::InvalidUrl>(())
/// ```
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct SafeUrl(String);

impl SafeUrl {
    /// Returns the validated URL before HTML escaping.
    ///
    /// ```
    /// let page: oxblade_adminlte::SafeUrl = "#main-content".parse()?;
    /// assert_eq!(page.as_str(), "#main-content");
    /// # Ok::<(), oxblade_adminlte::InvalidUrl>(())
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A URL outside the accepted forms for a PHP menu link or asset reference.
///
/// ```
/// assert!("//example.test/app.js".parse::<oxblade_adminlte::SafeUrl>().is_err());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidUrl;

impl fmt::Display for InvalidUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("expected an HTTP(S) URL, a rooted path, or a fragment")
    }
}

impl std::error::Error for InvalidUrl {}

impl FromStr for SafeUrl {
    type Err = InvalidUrl;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if raw
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        {
            return Err(InvalidUrl);
        }
        if raw.starts_with('#') || (raw.starts_with('/') && !raw.starts_with("//")) {
            return Ok(Self(raw.to_owned()));
        }
        let (scheme, rest) = raw.split_once("://").ok_or(InvalidUrl)?;
        if !(scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
            || rest.starts_with('/')
            || rest.is_empty()
        {
            return Err(InvalidUrl);
        }
        let parsed = ::url::Url::parse(raw).map_err(|_| InvalidUrl)?;
        if parsed.host().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(InvalidUrl);
        }
        Ok(Self(raw.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::SafeUrl;

    #[test]
    fn restricts_menu_and_asset_urls_to_supported_forms() {
        for valid in [
            "#navigation",
            "/dashboard?view=weekly&sort=asc",
            "HTTPS://example.test/asset.css",
        ] {
            assert!(valid.parse::<SafeUrl>().is_ok(), "{valid}");
        }
        for invalid in [
            "",
            "example.test",
            "ftp://example.test",
            "//example.test",
            "/\\example.test",
            " https://example.test",
            "https:///example.test",
            "https://user@example.test",
        ] {
            assert!(invalid.parse::<SafeUrl>().is_err(), "{invalid}");
        }
    }
}
