use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::SocialInteractionsConfig;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Registers the default [`SocialInteractionsConfig`] and the package migrations.
pub struct SocialInteractionsServiceProvider;

impl ServiceProvider for SocialInteractionsServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(SocialInteractionsConfig::default());
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}
