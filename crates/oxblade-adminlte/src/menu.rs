use crate::SafeUrl;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A strict PHP menu key. Integer keys do not match strings of digits.
///
/// ```
/// use oxblade_adminlte::MenuKey;
/// assert_ne!(MenuKey::Integer(7), MenuKey::Text("7".into()));
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MenuKey {
    /// An integer key.
    Integer(i64),
    /// A string key.
    Text(String),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Item {
    Header(String),
    Entry(Box<Entry>),
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Entry {
    key: Option<MenuKey>,
    text: Option<String>,
    header: Option<String>,
    label: Option<String>,
    url: Option<String>,
    route: Option<Route>,
    can: Option<Abilities>,
    model: Value,
    restricted: bool,
    active: Option<Active>,
    submenu: Option<Vec<Item>>,
    classes: String,
    data: Map<String, Value>,
    icon: Option<String>,
    topnav: bool,
    topnav_right: bool,
    topnav_user: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Route {
    Name(String),
    WithArguments(String, Value),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Abilities {
    One(String),
    Any(Vec<String>),
}

impl Abilities {
    fn is_restricted(&self) -> bool {
        match self {
            Self::One(name) => !name.is_empty() && name != "0",
            Self::Any(names) => !names.is_empty(),
        }
    }

    fn names(&self) -> impl Iterator<Item = &str> {
        (match self {
            Self::One(name) => std::slice::from_ref(name),
            Self::Any(names) => names.as_slice(),
        })
        .iter()
        .map(String::as_str)
        .filter(|name| !name.is_empty() && *name != "0")
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
enum Active {
    Boolean(bool),
    One(String),
    Any(Vec<Value>),
}

/// Request-local equivalents of Laravel's URL, route, gate and translation bindings.
///
/// ```
/// use oxblade_adminlte::MenuBindings;
/// struct Guest;
/// impl MenuBindings for Guest {}
/// assert_eq!(Guest.authorized("edit", &serde_json::Value::Null), None);
/// ```
pub trait MenuBindings {
    /// Resolves an application-relative URL, as Laravel's URL generator does.
    ///
    /// ```
    /// # use oxblade_adminlte::MenuBindings;
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert_eq!(Guest.url("reports"), "/reports");
    /// ```
    fn url(&self, value: &str) -> String {
        if value.starts_with(['/', '#']) || value.contains(':') {
            value.to_owned()
        } else {
            format!("/{value}")
        }
    }

    /// Resolves a PHP route name and its arguments, or returns no URL.
    ///
    /// ```
    /// # use oxblade_adminlte::MenuBindings;
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert!(Guest.route("unknown", &serde_json::Value::Null).is_none());
    /// ```
    fn route(&self, _name: &str, _arguments: &Value) -> Option<String> {
        None
    }

    /// Checks one ability with the original model arguments. None means unavailable or failed.
    ///
    /// ```
    /// # use oxblade_adminlte::MenuBindings;
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert_ne!(Guest.authorized("admin", &serde_json::Value::Null), Some(true));
    /// ```
    fn authorized(&self, _ability: &str, _model: &Value) -> Option<bool> {
        None
    }

    /// Resolves translated PHP menu text. The result remains plain text.
    ///
    /// ```
    /// # use oxblade_adminlte::MenuBindings;
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert_eq!(Guest.translate("Reports"), "Reports");
    /// ```
    fn translate(&self, text: &str) -> String {
        text.to_owned()
    }
}

/// A keyed mutation corresponding to PHP's addBefore, addAfter, addIn and remove.
///
/// ```
/// let edit = oxblade_adminlte::MenuEdit::Remove;
/// assert_eq!(edit, oxblade_adminlte::MenuEdit::Remove);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuEdit {
    /// Insert before the first matching item.
    Before,
    /// Insert after the first matching item.
    After,
    /// Append to children of the first matching submenu (or create one on a text entry).
    Inside,
    /// Remove the first matching item.
    Remove,
}

/// Ordered AdminLTE menu settings analogous to PHP's Menu Builder.
///
/// Deserialize the PHP-shaped array, then compile it with request-local bindings.
///
/// ```
/// use oxblade_adminlte::{MenuBindings, MenuBuilder};
/// struct Guest;
/// impl MenuBindings for Guest {}
/// let menu: MenuBuilder = serde_json::from_str(r#"[{"text":"Home","url":"/"}]"#)?;
/// assert_eq!(menu.compile("/", false, &Guest).items().len(), 1);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(transparent)]
pub struct MenuBuilder(Vec<Item>);

impl MenuBuilder {
    /// Appends menu entries, analogous to PHP's Builder::add.
    ///
    /// ```
    /// use oxblade_adminlte::MenuBuilder;
    /// let mut builder = MenuBuilder::default();
    /// builder.add(serde_json::from_str(r#"["Reports"]"#)?);
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn add(&mut self, items: Self) {
        self.0.extend(items.0);
    }

    /// Tests for a strict menu key, as in PHP's itemKeyExists.
    ///
    /// ```
    /// assert!(!oxblade_adminlte::MenuBuilder::default().contains_key(
    ///     &oxblade_adminlte::MenuKey::Integer(1)
    /// ));
    /// ```
    pub fn contains_key(&self, key: &MenuKey) -> bool {
        contains(&self.0, key)
    }

    /// Edits the first depth-first match. Missing keys are no-ops.
    ///
    /// ```
    /// use oxblade_adminlte::{MenuBuilder, MenuEdit, MenuKey};
    /// let mut builder = MenuBuilder::default();
    /// assert!(!builder.edit(&MenuKey::Integer(1), MenuEdit::Remove, MenuBuilder::default()));
    /// ```
    pub fn edit(&mut self, key: &MenuKey, edit: MenuEdit, items: Self) -> bool {
        mutate(&mut self.0, key, edit, &mut Some(items.0))
    }

    /// Compiles a request-local menu from the complete request URL.
    ///
    /// ```
    /// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert!(MenuBuilder::default().compile("https://example.test/", true, &Guest).items().is_empty());
    /// ```
    pub fn compile(&self, current_url: &str, topnav: bool, bindings: &impl MenuBindings) -> Menu {
        let request = RequestUrl::new(current_url);
        Menu {
            items: compile_items(&self.0, &request, bindings),
            topnav,
        }
    }
}

fn contains(items: &[Item], key: &MenuKey) -> bool {
    items.iter().any(|item| match item {
        Item::Header(_) => false,
        Item::Entry(entry) => {
            entry.key.as_ref() == Some(key)
                || entry
                    .submenu
                    .as_ref()
                    .is_some_and(|children| contains(children, key))
        }
    })
}

fn mutate(items: &mut Vec<Item>, key: &MenuKey, edit: MenuEdit, additions: &mut Option<Vec<Item>>) -> bool {
    for index in 0..items.len() {
        let Item::Entry(entry) = &mut items[index] else {
            continue;
        };
        if entry.key.as_ref() != Some(key) {
            if let Some(children) = &mut entry.submenu
                && mutate(children, key, edit, additions)
            {
                return true;
            }
            continue;
        }
        let extra = additions.take().unwrap_or_default();
        match edit {
            MenuEdit::Before => {
                items.splice(index..index, extra);
            }
            MenuEdit::After => {
                items.splice(index + 1..index + 1, extra);
            }
            MenuEdit::Inside => entry.submenu.get_or_insert_with(Vec::new).extend(extra),
            MenuEdit::Remove => {
                items.remove(index);
            }
        }
        return true;
    }
    false
}

#[derive(Clone, Copy)]
struct RequestUrl<'a> {
    full: &'a str,
    base: &'a str,
    path: &'a str,
}

impl<'a> RequestUrl<'a> {
    fn new(raw: &'a str) -> Self {
        let full = raw.split('#').next().unwrap_or(raw);
        let base = full.split('?').next().unwrap_or(full);
        let path = base.split_once("://").map_or(base, |(_, tail)| {
            tail.split_once('/').map_or("", |(_, path)| path)
        });
        Self {
            full,
            base,
            path: path.trim_matches('/'),
        }
    }

    fn matches(self, pattern: &str, bindings: &impl MenuBindings) -> bool {
        if let Some(pattern) = pattern.strip_prefix("regex:") {
            return regex_match(pattern, if self.path.is_empty() { "/" } else { self.path });
        }
        let target = bindings.url(pattern);
        let request = if target.contains('?') {
            self.full
        } else {
            self.base
        };
        let target = if let Some((scheme, remainder)) = target.split_once("://")
            && (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
        {
            format!("*{remainder}")
        } else {
            if request.contains("://") && target.starts_with('/') {
                return self.matches_relative(&target, request);
            }
            target
        };
        glob_match(&target, request)
    }

    fn matches_relative(self, target: &str, request: &str) -> bool {
        let relative = request
            .split_once("://")
            .and_then(|(_, tail)| tail.find('/').map(|index| &tail[index..]))
            .unwrap_or("/");
        glob_match(target, relative)
    }
}

fn regex_match(value: &str, path: &str) -> bool {
    let Some(delimiter) = value.as_bytes().first().copied() else {
        return false;
    };
    if !matches!(delimiter, b'/' | b'#' | b'~' | b'%') {
        return false;
    }
    let delimiter = char::from(delimiter);
    let Some((pattern, flags)) = value[1..].rsplit_once(delimiter) else {
        return false;
    };
    if flags
        .bytes()
        .any(|flag| !matches!(flag, b'i' | b'm' | b's' | b'u'))
    {
        return false;
    }
    RegexBuilder::new(&pattern.replace(&format!("\\{delimiter}"), &delimiter.to_string()))
        .case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .dot_matches_new_line(flags.contains('s'))
        .build()
        .is_ok_and(|regex| regex.is_match(path))
}

fn glob_match(pattern: &str, value: &str) -> bool {
    if !pattern.contains('*') {
        return pattern == value;
    }
    let regex = pattern
        .split('*')
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join(".*");
    Regex::new(&format!(r"\A{regex}\z")).is_ok_and(|regex| regex.is_match(value))
}

/// A compiled request-local menu with the same four section tokens as PHP.
///
/// ```
/// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
/// # struct Guest;
/// # impl MenuBindings for Guest {}
/// let menu = MenuBuilder::default().compile("/", false, &Guest);
/// assert_eq!(menu.section("navbar-user").count(), 0);
/// ```
#[derive(Clone, Debug, Serialize)]
pub struct Menu {
    items: Vec<MenuItem>,
    topnav: bool,
}

impl Menu {
    /// All visible entries, in compilation order, as in AdminLte::menu().
    ///
    /// ```
    /// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// assert!(MenuBuilder::default().compile("/", false, &Guest).items().is_empty());
    /// ```
    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    /// Filters entries by PHP section. Unknown tokens return the whole menu.
    ///
    /// ```
    /// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// let menu: MenuBuilder = serde_json::from_str(r#"["Reports"]"#)?;
    /// assert_eq!(menu.compile("/", false, &Guest).section("sidebar").count(), 1);
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn section<'a>(&'a self, section: &'a str) -> impl Iterator<Item = &'a MenuItem> + 'a {
        self.items.iter().filter(move |item| match section {
            "sidebar" => item.sidebar,
            "navbar-left" => item.navbar && (item.topnav || (self.topnav && item.sidebar)),
            "navbar-right" => item.navbar && item.topnav_right,
            "navbar-user" => item.navbar && item.topnav_user,
            _ => true,
        })
    }
    /// Serializes the four PHP sections for the built-in dashboard views.
    ///
    /// ```
    /// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// let menu = MenuBuilder::default().compile("/", false, &Guest);
    /// assert_eq!(serde_json::to_value(menu.view())?["sidebar"], serde_json::json!([]));
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn view(&self) -> impl Serialize + '_ {
        #[derive(Serialize)]
        struct Sections<'a> {
            sidebar: Vec<&'a MenuItem>,
            navbar_left: Vec<&'a MenuItem>,
            navbar_right: Vec<&'a MenuItem>,
            navbar_user: Vec<&'a MenuItem>,
        }
        Sections {
            sidebar: self.section("sidebar").collect(),
            navbar_left: self.section("navbar-left").collect(),
            navbar_right: self.section("navbar-right").collect(),
            navbar_user: self.section("navbar-user").collect(),
        }
    }
}

/// One compiled PHP menu entry. The serialized data contains plain text and validated URLs.
///
/// ```
/// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
/// # struct Guest;
/// # impl MenuBindings for Guest {}
/// let builder: MenuBuilder = serde_json::from_str(r#"["Reports"]"#)?;
/// let menu = builder.compile("/", false, &Guest);
/// assert_eq!(menu.items()[0].text(), "Reports");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Serialize)]
pub struct MenuItem {
    key: Option<MenuKey>,
    text: String,
    label: Option<String>,
    href: Option<SafeUrl>,
    active: bool,
    class: String,
    submenu_class: String,
    children: Vec<Self>,
    data: Vec<(String, String)>,
    icon: Option<String>,
    header: bool,
    #[serde(skip)]
    sidebar: bool,
    #[serde(skip)]
    navbar: bool,
    #[serde(skip)]
    topnav: bool,
    #[serde(skip)]
    topnav_right: bool,
    #[serde(skip)]
    topnav_user: bool,
}

impl MenuItem {
    /// Returns the PHP item's visible label. This text is not HTML.
    ///
    /// ```
    /// # use oxblade_adminlte::{MenuBindings, MenuBuilder};
    /// # struct Guest;
    /// # impl MenuBindings for Guest {}
    /// let builder: MenuBuilder = serde_json::from_str(r#"["Reports"]"#)?;
    /// assert_eq!(builder.compile("/", false, &Guest).items()[0].text(), "Reports");
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn text(&self) -> &str {
        &self.text
    }
}

fn compile_items(items: &[Item], request: &RequestUrl<'_>, bindings: &impl MenuBindings) -> Vec<MenuItem> {
    items
        .iter()
        .filter_map(|item| compile_item(item, request, bindings))
        .collect()
}

fn compile_item(item: &Item, request: &RequestUrl<'_>, bindings: &impl MenuBindings) -> Option<MenuItem> {
    let header_entry;
    let entry = match item {
        Item::Header(header) => {
            if header.is_empty() || header == "0" {
                return None;
            }
            header_entry = Entry {
                header: Some(header.clone()),
                ..Entry::default()
            };
            &header_entry
        }
        Item::Entry(entry) => entry,
    };
    let submenu = entry.text.is_some() && entry.submenu.is_some();
    let children = entry
        .submenu
        .as_ref()
        .map_or_else(Vec::new, |items| compile_items(items, request, bindings));
    if entry.restricted || (submenu && children.is_empty()) {
        return None;
    }
    if let Some(abilities) = &entry.can {
        let names = abilities.names().collect::<Vec<_>>();
        let mut allowed = !abilities.is_restricted();
        for name in names {
            match bindings.authorized(name, &entry.model) {
                Some(true) => {
                    allowed = true;
                    break;
                }
                Some(false) => {}
                None => return None,
            }
        }
        if !allowed {
            return None;
        }
    }
    let header = entry.header.is_some();
    let href = (!header)
        .then(|| {
            entry
                .url
                .as_deref()
                .filter(|url| !url.is_empty() && *url != "0")
                .map(|url| bindings.url(url))
                .or_else(|| match &entry.route {
                    Some(Route::Name(name)) => bindings.route(name, &Value::Null),
                    Some(Route::WithArguments(name, args)) => bindings.route(name, args),
                    None => None,
                })
                .and_then(|value| value.parse::<SafeUrl>().ok())
                .or_else(|| "#".parse().ok())
        })
        .flatten();
    let active = match &entry.active {
        Some(Active::Boolean(active)) => *active,
        Some(Active::One(pattern)) => request.matches(pattern, bindings),
        Some(Active::Any(patterns)) => patterns
            .iter()
            .filter_map(Value::as_str)
            .any(|p| request.matches(p, bindings)),
        None => false,
    } || children.iter().any(|item| item.active)
        || href
            .as_ref()
            .is_some_and(|href| request.matches(href.as_str(), bindings))
        || entry
            .url
            .as_ref()
            .is_some_and(|url| request.matches(url, bindings));
    let nav = submenu || (entry.text.is_some() && (entry.url.is_some() || entry.route.is_some()));
    let sidebar = (nav || header) && !(entry.topnav || entry.topnav_right || entry.topnav_user);
    let class = match (entry.classes.as_str(), active) {
        ("" | "0", true) => "active".into(),
        (class, true) => format!("{class} active"),
        ("0", false) => String::new(),
        (class, false) => class.into(),
    };
    let data = entry
        .data
        .iter()
        .filter(|(key, value)| {
            !key.is_empty()
                && key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                && !value.is_array()
                && !value.is_object()
        })
        .filter_map(|(key, value)| {
            let text = match value {
                Value::Null | Value::Bool(false) => String::new(),
                Value::Bool(true) => "1".into(),
                Value::String(value) => value.clone(),
                Value::Number(value) => value.to_string(),
                Value::Array(_) | Value::Object(_) => return None,
            };
            Some((key.clone(), text))
        })
        .collect();
    Some(MenuItem {
        key: entry.key.clone(),
        text: bindings.translate(
            entry
                .header
                .as_deref()
                .or(entry.text.as_deref())
                .unwrap_or_default(),
        ),
        label: entry.label.as_deref().map(|value| bindings.translate(value)),
        href,
        active,
        class,
        submenu_class: if sidebar && submenu && active {
            "menu-open".into()
        } else {
            String::new()
        },
        children,
        data,
        icon: entry.icon.clone(),
        header,
        sidebar,
        navbar: nav,
        topnav: entry.topnav,
        topnav_right: entry.topnav_right,
        topnav_user: entry.topnav_user,
    })
}

#[cfg(test)]
mod tests {
    use super::{MenuBindings, MenuBuilder, MenuEdit, MenuKey};
    use serde_json::Value;

    struct Access {
        role: Option<bool>,
    }

    impl MenuBindings for Access {
        fn authorized(&self, ability: &str, model: &Value) -> Option<bool> {
            self.role
                .map(|allowed| allowed && ability == "reports" && model[0] == 41)
        }
    }

    #[test]
    fn permission_binding_is_request_local_and_fails_closed() -> Result<(), serde_json::Error> {
        let builder: MenuBuilder = serde_json::from_str(
            r#"[
                {"text":"Public","url":"/"},
                {"text":"Parent","submenu":[
                    {"text":"Reports","url":"/reports","can":["edit","reports"],"model":[41]}
                ]},
                {"text":"Denied parent","can":"edit","submenu":[
                    {"text":"Public child","url":"/child"}
                ]}
            ]"#,
        )?;
        std::thread::scope(|scope| {
            let yes = scope.spawn(|| {
                let menu = builder.compile("/reports", false, &Access { role: Some(true) });
                assert_eq!(menu.items().len(), 2);
                assert!(menu.items()[1].active);
                assert_eq!(menu.items()[1].submenu_class, "menu-open");
            });
            let no = scope.spawn(|| {
                assert_eq!(
                    builder
                        .compile("/reports", false, &Access { role: Some(false) })
                        .items()
                        .len(),
                    1
                );
            });
            assert!(yes.join().is_ok());
            assert!(no.join().is_ok());
        });
        assert_eq!(
            builder
                .compile("/reports", false, &Access { role: None })
                .items()
                .len(),
            1
        );
        Ok(())
    }

    #[test]
    fn strict_depth_first_edit() -> Result<(), serde_json::Error> {
        let mut builder: MenuBuilder = serde_json::from_str(
            r#"[{"text":"Group","submenu":[{"key":7,"text":"First"}]},{"key":7,"text":"Second","url":"/second"}]"#,
        )?;
        let key = MenuKey::Integer(7);
        assert!(builder.contains_key(&key));
        assert!(!builder.contains_key(&MenuKey::Text("7".into())));
        assert!(builder.edit(&key, MenuEdit::Remove, MenuBuilder::default()));
        let menu = builder.compile("/", false, &Access { role: None });
        assert_eq!(menu.items().len(), 1);
        assert_eq!(menu.items()[0].text(), "Second");
        Ok(())
    }
}
