use laravel::db::Condition;
use laravel::model::{BelongsTo, HasOne, Hooks, Model, model, update};
use laravel::time::Timestamp;

use crate::SocialInteractionsConfig;

/// One interactor's interactions with one model: its save, votes, like, dislike and reaction.
#[model]
pub struct SocialInteraction {
    pub id: i64,
    pub interactor_type: Option<String>,
    pub interactor_id: Option<i64>,
    pub interactable_type: Option<String>,
    pub interactable_id: Option<i64>,
    #[default]
    pub saved: bool,
    #[default]
    pub votes: i64,
    #[default]
    pub liked: bool,
    #[default]
    pub disliked: bool,
    /// The stored reaction position. Read it by name with [`SocialInteraction::reaction`].
    #[default]
    #[column("reaction")]
    pub reaction_position: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_one(foreign_key = "interaction_id")]
    pub saved_item: HasOne<Option<SocialInteractionSave>>,
}

/// A model saved to one of an interactor's lists.
#[model(hooks)]
pub struct SocialInteractionSave {
    pub id: i64,
    pub interactor_type: Option<String>,
    pub interactor_id: Option<i64>,
    pub interaction_id: Option<i64>,
    pub saveable_type: Option<String>,
    pub saveable_id: Option<i64>,
    #[default]
    pub public: bool,
    pub list_name: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub interaction: BelongsTo<Option<SocialInteraction>>,
}

/// The morph name and key of a model taking part in an interaction.
pub(crate) fn morph_of<M: Model<Key = i64>>(model: &M) -> (&'static str, i64) {
    (M::META.morph, *M::META.key.get(model))
}

impl SocialInteraction {
    /// The reaction's name: the stored reaction when reactions are enabled, otherwise `like`
    /// when the model is liked.
    pub fn reaction(&self) -> Option<String> {
        let config = SocialInteractionsConfig::current();

        if !config.enable_reactions {
            return self.liked.then(|| "like".into());
        }

        self.reaction_position
            .and_then(|position| config.reaction_name(position))
            .map(String::from)
    }

    /// Whether the interactor liked the model or left a reaction on it.
    pub fn is_reacted(&self) -> bool {
        self.liked || self.reaction().is_some()
    }

    /// Interactions left by the given interactor.
    pub fn by<I: Model<Key = i64>>(interactor: &I) -> Condition {
        let (morph, key) = morph_of(interactor);

        Self::interactor_type.eq(morph) & Self::interactor_id.eq(key)
    }

    /// Interactions left on the given model.
    pub fn on<M: Model<Key = i64>>(interactable: &M) -> Condition {
        let (morph, key) = morph_of(interactable);

        Self::interactable_type.eq(morph) & Self::interactable_id.eq(key)
    }

    /// Interactions with at least one vote.
    pub fn has_votes() -> Condition {
        Self::votes.gt(0)
    }

    /// Interactions that liked the model or left a reaction on it.
    pub fn has_reaction() -> Condition {
        Self::liked.eq(true) | Self::reaction_position.gt(0)
    }
}

impl SocialInteractionSave {
    /// Saves in the named list.
    pub fn list(name: &str) -> Condition {
        Self::list_name.eq(name)
    }

    /// Saves made by the given interactor.
    pub fn by<I: Model<Key = i64>>(interactor: &I) -> Condition {
        let (morph, key) = morph_of(interactor);

        Self::interactor_type.eq(morph) & Self::interactor_id.eq(key)
    }

    /// Saves of the given model.
    pub fn of<M: Model<Key = i64>>(saveable: &M) -> Condition {
        let (morph, key) = morph_of(saveable);

        Self::saveable_type.eq(morph) & Self::saveable_id.eq(key)
    }
}

impl Hooks for SocialInteractionSave {
    async fn deleting(&self) -> laravel::Result<()> {
        let Some(interaction_id) = self.interaction_id else {
            return Ok(());
        };

        let interaction =
            SocialInteraction::query().filter(SocialInteraction::id.eq(interaction_id));

        update!(interaction { saved: false }).await?;

        Ok(())
    }
}
