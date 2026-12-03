//! Saves, votes, likes, dislikes and reactions between [Laravel Rust](https://laravel.com/rust)
//! models.
//!
//! This is the Rust port of the [`toneflix/social-interactions`](https://github.com/toneflix/laravel-social-interactions)
//! PHP package. Register [`SocialInteractionsServiceProvider`], implement [`CanSocialInteract`]
//! for the model that interacts and [`HasSocialInteractions`] for the model it interacts with:
//!
//! ```ignore
//! use social_interactions::{CanSocialInteract, HasSocialInteractions};
//!
//! impl CanSocialInteract for User {}
//! impl HasSocialInteractions for Post {}
//!
//! let interaction = user.leave_reaction(&post, true).await?;
//! let voted = post.give_vote(&user, true).await?;
//! ```

mod config;
mod data;
mod error;
mod event;
mod helpers;
mod models;
mod provider;
mod reaction;
mod traits;

pub use config::{Icon, KeyMaps, SocialInteractionsConfig};
pub use data::InteractionData;
pub use error::Error;
pub use event::{Interacted, SocialInteractionDone};
pub use helpers::past_tense;
pub use models::{SocialInteraction, SocialInteractionSave};
pub use provider::SocialInteractionsServiceProvider;
pub use reaction::Reaction;
pub use traits::{CanSocialInteract, HasSocialInteractions, SavedList};
