use laravel::event::Event;

use crate::{SocialInteraction, SocialInteractionSave};

/// The record an interaction wrote.
#[derive(Debug, Clone)]
pub enum Interacted {
    Interaction(SocialInteraction),
    Save(SocialInteractionSave),
}

/// Dispatched after each interaction, with the action it performed: `liked`, `disliked`,
/// `reaction`, `saved`, `save_list` or `votes`.
#[derive(Debug, Clone, Event)]
pub struct SocialInteractionDone {
    pub interaction: Interacted,
    pub action: String,
}

impl SocialInteractionDone {
    pub(crate) async fn dispatch_for(
        interaction: Interacted,
        action: impl Into<String>,
    ) -> laravel::Result<()> {
        Self {
            interaction,
            action: action.into(),
        }
        .dispatch()
        .await
    }
}
