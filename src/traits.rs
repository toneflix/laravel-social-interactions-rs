use std::future::{Future, IntoFuture};

use laravel::db::Builder;
use laravel::model::{Model, Relation, create, update};

use crate::data::InteractionData;
use crate::event::{Interacted, SocialInteractionDone};
use crate::models::morph_of;
use crate::{Error, Reaction, SocialInteraction, SocialInteractionSave, SocialInteractionsConfig};

/// Which saved lists [`CanSocialInteract::delete_saved_social_list`] removes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedList {
    Named(String),
    All,
}

impl From<&str> for SavedList {
    fn from(name: &str) -> Self {
        Self::Named(name.into())
    }
}

impl From<bool> for SavedList {
    fn from(_: bool) -> Self {
        Self::All
    }
}

/// A model that interacts with other models, such as a user. The counterpart of the PHP
/// `CanSocialInteract` trait.
pub trait CanSocialInteract: Model<Key = i64> {
    /// The interactions this model left on other models.
    fn social_interacts(&self) -> Builder<SocialInteraction> {
        SocialInteraction::query().filter(SocialInteraction::by(self))
    }

    /// The models this model saved to lists.
    fn saved_social_interacts(&self) -> Builder<SocialInteractionSave> {
        SocialInteractionSave::query().filter(SocialInteractionSave::by(self))
    }

    /// Up to `limit` names of the lists this model saved to, in alphabetical order.
    fn saved_social_lists(
        &self,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        let names = self
            .saved_social_interacts()
            .filter(SocialInteractionSave::list_name.is_not_null())
            .distinct()
            .order_by(SocialInteractionSave::list_name)
            .limit(limit)
            .pluck(SocialInteractionSave::list_name);

        async move { Ok(names.await?.into_iter().flatten().collect()) }
    }

    /// Delete one saved list, or all of them, and unsave the interactions they held. Returns the
    /// number of saves deleted.
    fn delete_saved_social_list(
        &self,
        list: impl Into<SavedList>,
    ) -> impl Future<Output = laravel::Result<u64>> + Send {
        let mut saves = SocialInteractionSave::by(self);

        if let SavedList::Named(name) = list.into() {
            saves &= SocialInteractionSave::list(&name);
        }

        async move {
            let held = SocialInteraction::query()
                .filter(SocialInteraction::saved_item.exists_where(saves.clone()));

            update!(held { saved: false }).await?;

            SocialInteractionSave::query().filter(saves).delete().await
        }
    }

    /// Leave a reaction on a model. The counterpart of the PHP `leaveReaction`.
    fn leave_reaction<M: HasSocialInteractions>(
        &self,
        interactable: &M,
        reaction: impl Into<Reaction>,
    ) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send {
        interactable.react(self, reaction)
    }
}

/// A model that other models interact with, such as a post. The counterpart of the PHP
/// `HasSocialInteractions` trait.
pub trait HasSocialInteractions: Model<Key = i64> {
    /// The interactions left on this model.
    fn social_interactions(&self) -> Builder<SocialInteraction> {
        SocialInteraction::query().filter(SocialInteraction::on(self))
    }

    /// The saves of this model in interactors' lists.
    fn social_interaction_saves(&self) -> Builder<SocialInteractionSave> {
        SocialInteractionSave::query().filter(SocialInteractionSave::of(self))
    }

    /// The totals of this model's votes, likes, dislikes and reactions.
    fn social_interaction_data(
        &self,
    ) -> impl Future<Output = laravel::Result<InteractionData>> + Send {
        InteractionData::totals(self.social_interactions())
    }

    /// The totals of this model's interactions, with the interactor's own interaction states.
    fn social_interaction_data_for<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<InteractionData>> + Send {
        let totals = InteractionData::totals(self.social_interactions());
        let interaction = self.model_interaction(interactor);

        async move {
            let interaction = interaction.await?;
            let saved_item = match &interaction {
                Some(interaction) => interaction.saved_item().first().await?,
                None => None,
            };

            Ok(totals
                .await?
                .with_states(interaction.as_ref(), saved_item.as_ref()))
        }
    }

    /// Leave a reaction on this model.
    fn react<I: CanSocialInteract>(
        &self,
        interactor: &I,
        reaction: impl Into<Reaction>,
    ) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send {
        let reaction = reaction.into();
        let interaction = first_or_create(self, interactor);

        async move {
            let config = SocialInteractionsConfig::current();
            let resolved = reaction.resolve(&config)?;
            let mut interaction = interaction.await?;

            let liked = !resolved.is_dislike && resolved.toggles_like && !interaction.liked;
            let disliked = resolved.is_dislike && !interaction.disliked;

            interaction
                .update()
                .liked(liked)
                .disliked(disliked)
                .reaction_position(resolved.stored)
                .await?;

            SocialInteractionDone::dispatch_for(
                Interacted::Interaction(interaction.clone()),
                resolved.action,
            )
            .await?;

            Ok(interaction)
        }
    }

    /// Save or unsave this model.
    fn toggle_save<I: CanSocialInteract>(
        &self,
        interactor: &I,
        save: bool,
    ) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send {
        let interaction = save_interaction(self, interactor, save);

        async move {
            let interaction = interaction.await?;

            SocialInteractionDone::dispatch_for(
                Interacted::Interaction(interaction.clone()),
                "saved",
            )
            .await?;

            Ok(interaction)
        }
    }

    /// Save this model to, or remove it from, one of the interactor's lists.
    fn toggle_save_to_list<I: CanSocialInteract>(
        &self,
        interactor: &I,
        save: bool,
        list_name: &str,
        public: bool,
    ) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send {
        let interaction = save_interaction(self, interactor, save);
        let list = SocialInteractionSave::list(list_name)
            & SocialInteractionSave::of(self)
            & SocialInteractionSave::by(interactor);

        async move {
            if !SocialInteractionsConfig::current().enable_save_lists {
                return Err(Error::SaveListDisabled.into());
            }

            let interaction = interaction.await?;
            let list = list & SocialInteractionSave::interaction_id.eq(interaction.id);
            let mut item =
                SocialInteractionSave::first_or_create(list, create!(SocialInteractionSave { .. }))
                    .await?;

            if save {
                update!(item { public }).await?;
            } else {
                item.clone().delete().await?;
            }

            SocialInteractionDone::dispatch_for(Interacted::Save(item), "save_list").await?;

            SocialInteraction::find_or_fail(interaction.id).await
        }
    }

    /// Vote for this model, or reset the interactor's votes when `vote` is `false` and unvoting
    /// is enabled.
    fn give_vote<I: CanSocialInteract>(
        &self,
        interactor: &I,
        vote: bool,
    ) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send {
        let interaction = first_or_create(self, interactor);

        async move {
            let config = SocialInteractionsConfig::current();
            let mut interaction = interaction.await?;

            if vote && (interaction.votes < 1 || config.multiple_votes) {
                update!(interaction { votes += 1 }).await?;
            } else if config.enable_unvote {
                update!(interaction { votes: 0 }).await?;
            }

            SocialInteractionDone::dispatch_for(
                Interacted::Interaction(interaction.clone()),
                "votes",
            )
            .await?;

            Ok(interaction)
        }
    }

    /// The interactor's interaction with this model, if it has one.
    fn model_interaction<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<Option<SocialInteraction>>> + Send {
        self.social_interactions()
            .filter(SocialInteraction::by(interactor))
            .first()
    }

    /// Whether the interactor saved this model, or saved it to the named list.
    fn is_saved<I: CanSocialInteract>(
        &self,
        interactor: &I,
        list: Option<&str>,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        let mut saved = SocialInteraction::saved.eq(true);

        if let Some(list) = list {
            saved |= SocialInteraction::saved_item.exists_where(SocialInteractionSave::list(list));
        }

        self.social_interactions()
            .filter(SocialInteraction::by(interactor) & saved)
            .exists()
    }

    /// Whether the interactor voted for this model.
    fn is_voted<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.social_interactions()
            .filter(SocialInteraction::by(interactor) & SocialInteraction::has_votes())
            .exists()
    }

    /// Whether the interactor liked this model or left a reaction on it.
    fn is_reacted<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.social_interactions()
            .filter(SocialInteraction::by(interactor) & SocialInteraction::has_reaction())
            .exists()
    }

    /// Whether the interactor liked this model.
    fn is_liked<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.social_interactions()
            .filter(SocialInteraction::by(interactor) & SocialInteraction::liked.eq(true))
            .exists()
    }

    /// Whether the interactor disliked this model.
    fn is_disliked<I: CanSocialInteract>(
        &self,
        interactor: &I,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.social_interactions()
            .filter(SocialInteraction::by(interactor) & SocialInteraction::disliked.eq(true))
            .exists()
    }
}

/// The interactor's interaction with the model, created when it has none.
fn first_or_create<M, I>(
    interactable: &M,
    interactor: &I,
) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send + use<M, I>
where
    M: Model<Key = i64>,
    I: Model<Key = i64>,
{
    let (interactable_type, interactable_id) = morph_of(interactable);
    let (interactor_type, interactor_id) = morph_of(interactor);

    SocialInteraction::first_or_create(
        SocialInteraction::interactable_type.eq(interactable_type)
            & SocialInteraction::interactable_id.eq(interactable_id)
            & SocialInteraction::interactor_type.eq(interactor_type)
            & SocialInteraction::interactor_id.eq(interactor_id),
        create!(SocialInteraction { .. }),
    )
    .into_future()
}

/// Sets whether the interactor saved the model, creating the interaction when it has none.
fn save_interaction<M, I>(
    interactable: &M,
    interactor: &I,
    saved: bool,
) -> impl Future<Output = laravel::Result<SocialInteraction>> + Send + use<M, I>
where
    M: Model<Key = i64>,
    I: Model<Key = i64>,
{
    let (interactable_type, interactable_id) = morph_of(interactable);
    let (interactor_type, interactor_id) = morph_of(interactor);

    SocialInteraction::update_or_create(
        SocialInteraction::interactable_type.eq(interactable_type)
            & SocialInteraction::interactable_id.eq(interactable_id)
            & SocialInteraction::interactor_type.eq(interactor_type)
            & SocialInteraction::interactor_id.eq(interactor_id),
        create!(SocialInteraction { saved, .. }),
    )
    .into_future()
}
