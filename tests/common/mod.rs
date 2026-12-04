#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::model::{create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use social_interactions::{
    CanSocialInteract, HasSocialInteractions, SocialInteractionsConfig,
    SocialInteractionsServiceProvider,
};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl CanSocialInteract for User {}
impl HasSocialInteractions for Post {}

laravel::db::migrations!(fn migrations = "tests/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(SocialInteractionsServiceProvider);
        })
        .with_migrations(migrations())
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// A test application with the configuration changed by `change`.
pub fn with(change: impl Fn(&mut SocialInteractionsConfig) + Send + Sync + 'static) -> Application {
    configure()
        .with_config(move |config, _| change(config.section_mut::<SocialInteractionsConfig>()))
        .create()
}

pub async fn user() -> User {
    create!(User { name: "Obi" }).await.unwrap()
}

pub async fn post() -> Post {
    create!(Post { title: "Hello" }).await.unwrap()
}
