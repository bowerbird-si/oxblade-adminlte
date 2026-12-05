//! Rust port of jeroennoten/laravel-adminlte: adminLTE dashboard layouts, menus and plugins for Laravel for Rust.
//!
//! Upstream: <https://github.com/jeroennoten/Laravel-AdminLTE>
//!
//! ```
//! assert_eq!(oxblade_adminlte::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!oxblade_adminlte::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
