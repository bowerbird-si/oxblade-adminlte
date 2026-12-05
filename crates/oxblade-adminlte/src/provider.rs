use laravel::{container::Registrar, foundation::ServiceProvider};

/// Mounts the built-in AdminLTE views under the adminlte namespace.
///
/// Register this provider along with oxblade_laravel's BladeServiceProvider.
///
/// ```
/// use oxblade_adminlte::AdminLteServiceProvider;
/// let _provider = AdminLteServiceProvider;
/// ```
pub struct AdminLteServiceProvider;

impl ServiceProvider for AdminLteServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.views()
            .namespace("adminlte", laravel::embed!("resources/views"));
    }
}
