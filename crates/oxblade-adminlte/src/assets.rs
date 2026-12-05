use crate::SafeUrl;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const PRESETS: &str = include_str!("../resources/config/presets.json");

#[derive(Deserialize)]
struct Upstream {
    assets: AssetConfig,
    plugins: Plugins,
}

/// The core asset delivery mode, corresponding to PHP's assets.mode.
///
/// ```
/// assert_eq!(oxblade_adminlte::AssetMode::default(), oxblade_adminlte::AssetMode::Local);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetMode {
    /// Prefer a published local file.
    #[default]
    Local,
    /// Prefer the configured CDN URL.
    Cdn,
}

/// The application's public asset bindings, equivalent to PHP's asset() and public-path check.
///
/// ```
/// use oxblade_adminlte::AssetHost;
/// struct Public;
/// impl AssetHost for Public {
///     fn published(&self, _: &str) -> bool { false }
///     fn url(&self, path: &str) -> String { format!("/{path}") }
/// }
/// assert!(!Public.published("adminlte.css"));
/// ```
pub trait AssetHost {
    /// Whether a local path has been published by the application.
    ///
    /// ```
    /// # use oxblade_adminlte::AssetHost;
    /// # struct Public;
    /// # impl AssetHost for Public {
    /// # fn published(&self, _: &str) -> bool { false }
    /// # fn url(&self, path: &str) -> String { format!("/{path}") }
    /// # }
    /// assert!(!Public.published("missing.css"));
    /// ```
    fn published(&self, path: &str) -> bool;

    /// Generates the public URL of a local path, which is validated before rendering.
    ///
    /// ```
    /// # use oxblade_adminlte::AssetHost;
    /// # struct Public;
    /// # impl AssetHost for Public {
    /// # fn published(&self, _: &str) -> bool { false }
    /// # fn url(&self, path: &str) -> String { format!("/{path}") }
    /// # }
    /// assert_eq!(Public.url("adminlte.css"), "/adminlte.css");
    /// ```
    fn url(&self, path: &str) -> String;
}

/// Overrides for PHP's core AdminLTE asset locations.
///
/// A missing location uses the shipped preset. An explicit JSON null disables that location.
///
/// ```
/// use oxblade_adminlte::AssetConfig;
/// let config: AssetConfig = serde_json::from_str(r#"{"mode":"cdn"}"#)?;
/// assert_eq!(config.version("v4.10.4"), "4.10");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct AssetConfig {
    mode: AssetMode,
    cdn_fallback: bool,
    adminlte_version: Option<String>,
    extended_colors: bool,
    extended_colors_v3_aliases: bool,
    palette: Palette,
    bootstrap_js: bool,
    bootstrap_icons: bool,
    fonts: bool,
    overlayscrollbars: bool,
    local: BTreeMap<String, Option<String>>,
    cdn: BTreeMap<String, Option<String>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Palette {
    primary: Option<String>,
    contrast: Option<serde_json::Value>,
}

impl Default for AssetConfig {
    fn default() -> Self {
        Self {
            mode: AssetMode::Local,
            cdn_fallback: true,
            adminlte_version: None,
            extended_colors: false,
            extended_colors_v3_aliases: false,
            palette: Palette::default(),
            bootstrap_js: true,
            bootstrap_icons: true,
            fonts: true,
            overlayscrollbars: true,
            local: BTreeMap::new(),
            cdn: BTreeMap::new(),
        }
    }
}

impl AssetConfig {
    pub(crate) fn palette_attributes(&self) -> (Option<String>, Option<&'static str>) {
        const BOOTSTRAP: &[&str] = &[
            "secondary",
            "success",
            "danger",
            "warning",
            "info",
            "light",
            "dark",
        ];
        const EXTENDED: &[&str] = &[
            "amber", "fuchsia", "graphite", "indigo", "midnight", "navy", "olive", "orange", "pink", "sky",
            "slate", "steel", "teal", "violet",
        ];
        const LEGACY: &[&str] = &[
            "blue",
            "cyan",
            "fuchsia",
            "gray",
            "gray-dark",
            "green",
            "indigo",
            "lightblue",
            "lime",
            "maroon",
            "navy",
            "olive",
            "orange",
            "pink",
            "purple",
            "red",
            "teal",
            "yellow",
        ];
        let extended = if self.extended_colors_v3_aliases {
            LEGACY
        } else {
            EXTENDED
        };
        let primary = self
            .palette
            .primary
            .as_ref()
            .filter(|color| {
                self.extended_colors
                    && (BOOTSTRAP.contains(&color.as_str()) || extended.contains(&color.as_str()))
            })
            .cloned();
        let contrast = match &self.palette.contrast {
            None if self.extended_colors && self.extended_colors_v3_aliases => Some("aa"),
            Some(value) if value.as_str() == Some("aa") => Some("aa"),
            _ => None,
        };
        (primary, contrast)
    }

    /// Version used by the PHP placeholder. An override wins, else use the installed release line.
    ///
    /// ```
    /// let config = oxblade_adminlte::AssetConfig::default();
    /// assert_eq!(config.version("v4.10.4"), "4.10");
    /// ```
    pub fn version<'a>(&'a self, distribution: &'a str) -> &'a str {
        if let Some(version) = self.adminlte_version.as_deref().filter(|value| !value.is_empty()) {
            return version;
        }
        let distribution = distribution.trim_start_matches('v');
        let Some((major, tail)) = distribution.split_once('.') else {
            return "4.8";
        };
        let minor = tail.bytes().take_while(u8::is_ascii_digit).count();
        if major.is_empty() || !major.bytes().all(|byte| byte.is_ascii_digit()) || minor == 0 {
            return "4.8";
        }
        &distribution[..major.len() + 1 + minor]
    }

    /// Resolves one PHP asset key, with RTL selection and local/CDN fallback.
    ///
    /// ```
    /// # use oxblade_adminlte::{AssetConfig, AssetHost};
    /// # struct Public;
    /// # impl AssetHost for Public {
    /// # fn published(&self, _: &str) -> bool { false }
    /// # fn url(&self, path: &str) -> String { format!("/{path}") }
    /// # }
    /// let url = AssetConfig::default().resolve("adminlte_css", false, "4.10.4", &Public)?;
    /// assert!(url.is_some());
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn resolve(
        &self,
        key: &str,
        rtl: bool,
        distribution: &str,
        host: &impl AssetHost,
    ) -> Result<Option<SafeUrl>, serde_json::Error> {
        let defaults: Upstream = serde_json::from_str(PRESETS)?;
        Ok(self.resolve_with(key, rtl, self.version(distribution), host, &defaults.assets))
    }

    fn resolve_with(
        &self,
        key: &str,
        rtl: bool,
        version: &str,
        host: &impl AssetHost,
        defaults: &Self,
    ) -> Option<SafeUrl> {
        let key = match (rtl, key) {
            (true, "adminlte_css") => "adminlte_rtl_css",
            (true, "colors_css") => "colors_rtl_css",
            (true, "colors_v3_css") => "colors_v3_rtl_css",
            (_, key) => key,
        };
        let cdn = location(&self.cdn, &defaults.cdn, key)
            .and_then(|location| remote_url(&location.replace("{version}", version)));
        let local = location(&self.local, &defaults.local, key).filter(|path| local_path(path));
        let local_url = || local.and_then(|path| remote_url(&host.url(path)));
        if self.mode == AssetMode::Cdn {
            return cdn.or_else(local_url);
        }
        match local {
            None => cdn,
            Some(path) if host.published(path) => local_url(),
            Some(_) if self.cdn_fallback && cdn.is_some() => cdn,
            Some(_) => local_url(),
        }
    }

    /// Builds the ordered base styles and scripts used by the PHP master view.
    ///
    /// ```
    /// # use oxblade_adminlte::{AssetConfig, AssetHost};
    /// # struct Public;
    /// # impl AssetHost for Public {
    /// # fn published(&self, _: &str) -> bool { false }
    /// # fn url(&self, path: &str) -> String { format!("/{path}") }
    /// # }
    /// let assets = AssetConfig::default().page(false, "4.10.4", &Public)?;
    /// assert!(!assets.css().is_empty());
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn page(
        &self,
        rtl: bool,
        distribution: &str,
        host: &impl AssetHost,
    ) -> Result<PageAssets, serde_json::Error> {
        let defaults: Upstream = serde_json::from_str(PRESETS)?;
        let version = self.version(distribution);
        let mut result = PageAssets::default();
        for (key, enabled) in [
            ("fonts_css", self.fonts),
            ("overlayscrollbars_css", self.overlayscrollbars),
            ("bootstrap_icons_css", self.bootstrap_icons),
            ("adminlte_css", true),
            (
                if self.extended_colors_v3_aliases {
                    "colors_v3_css"
                } else {
                    "colors_css"
                },
                self.extended_colors,
            ),
        ] {
            if enabled && let Some(url) = self.resolve_with(key, rtl, version, host, &defaults.assets) {
                result.css.push(url);
            }
        }
        for (key, enabled) in [
            ("overlayscrollbars_js", self.overlayscrollbars),
            ("bootstrap_js", self.bootstrap_js),
            ("adminlte_js", true),
        ] {
            if enabled && let Some(url) = self.resolve_with(key, rtl, version, host, &defaults.assets) {
                result.js.push(Script { url, defer: false });
            }
        }
        Ok(result)
    }
}

fn location<'a>(
    configured: &'a BTreeMap<String, Option<String>>,
    shipped: &'a BTreeMap<String, Option<String>>,
    key: &str,
) -> Option<&'a str> {
    configured
        .get(key)
        .or_else(|| shipped.get(key))
        .and_then(Option::as_deref)
        .filter(|path| !path.is_empty())
}

fn remote_url(value: &str) -> Option<SafeUrl> {
    if value.starts_with("//") {
        return format!("https:{value}").parse().ok();
    }
    if value.starts_with('/')
        || value
            .split_once("://")
            .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("https"))
    {
        value.parse().ok()
    } else {
        None
    }
}

fn local_path(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains(['\\', ':', '\0', '?', '#'])
        && value
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | ".."))
}

/// Per-page activation replacing PHP's raw section override.
///
/// ```
/// assert_eq!(oxblade_adminlte::PluginActivation::default(), oxblade_adminlte::PluginActivation::Inherit);
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginActivation {
    /// Use the plugin's configured default.
    #[default]
    Inherit,
    /// Include the plugin for this page.
    Enable,
    /// Do not include the plugin for this page.
    Disable,
}

/// The original ordered PHP plugin configuration, with typed page activation at render time.
///
/// ```
/// let presets = oxblade_adminlte::Plugins::presets()?;
/// # let _ = presets;
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(transparent)]
pub struct Plugins(IndexMap<String, Plugin>);

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Plugin {
    name: Option<String>,
    active: bool,
    files: Vec<PluginFile>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct PluginFile {
    #[serde(rename = "type")]
    kind: String,
    asset: bool,
    location: Option<String>,
    rtl: Option<String>,
    defer: bool,
}

impl Plugins {
    /// Loads the named runtime presets from the pinned Laravel-AdminLTE configuration.
    ///
    /// ```
    /// assert!(oxblade_adminlte::Plugins::presets().is_ok());
    /// ```
    pub fn presets() -> Result<Self, serde_json::Error> {
        Ok(serde_json::from_str::<Upstream>(PRESETS)?.plugins)
    }

    /// Resolves active CSS and JS references by declaration order.
    ///
    /// ```
    /// # use oxblade_adminlte::{AssetHost, Plugins};
    /// # struct Public;
    /// # impl AssetHost for Public {
    /// # fn published(&self, _: &str) -> bool { false }
    /// # fn url(&self, path: &str) -> String { format!("/{path}") }
    /// # }
    /// assert!(Plugins::default().resolve(&Default::default(), false, "4.10", &Public).css().is_empty());
    /// ```
    pub fn resolve(
        &self,
        page: &BTreeMap<String, PluginActivation>,
        rtl: bool,
        version: &str,
        host: &impl AssetHost,
    ) -> PageAssets {
        let mut result = PageAssets::default();
        for (key, plugin) in &self.0 {
            let name = plugin.name.as_deref().unwrap_or(key);
            let active = match page.get(name).copied().unwrap_or_default() {
                PluginActivation::Inherit => plugin.active,
                PluginActivation::Enable => true,
                PluginActivation::Disable => false,
            };
            if !active {
                continue;
            }
            for file in &plugin.files {
                let rtl = rtl
                    .then_some(file.rtl.as_deref())
                    .flatten()
                    .filter(|value| !value.is_empty() && *value != "0");
                let Some(location) = rtl
                    .or(file.location.as_deref())
                    .filter(|value| !value.is_empty() && *value != "0")
                else {
                    continue;
                };
                let location = if file.asset {
                    if !local_path(location) {
                        continue;
                    }
                    host.url(location)
                } else {
                    location.to_owned()
                };
                let Some(url) = remote_url(&location.replace("{version}", version)) else {
                    continue;
                };
                match file.kind.as_str() {
                    "css" => result.css.push(url),
                    "js" => result.js.push(Script {
                        url,
                        defer: file.defer,
                    }),
                    _ => {}
                }
            }
        }
        result
    }
}

/// Resolved CSS and JS passes for PHP's master or plugins view.
///
/// ```
/// assert!(oxblade_adminlte::PageAssets::default().css().is_empty());
/// ```
#[derive(Clone, Debug, Default, Serialize)]
pub struct PageAssets {
    css: Vec<SafeUrl>,
    js: Vec<Script>,
}

impl PageAssets {
    /// Resolved stylesheet URLs in output order.
    ///
    /// ```
    /// assert!(oxblade_adminlte::PageAssets::default().css().is_empty());
    /// ```
    pub fn css(&self) -> &[SafeUrl] {
        &self.css
    }
}

#[derive(Clone, Debug, Serialize)]
struct Script {
    url: SafeUrl,
    defer: bool,
}
