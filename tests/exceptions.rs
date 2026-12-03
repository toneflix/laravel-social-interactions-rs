mod common;

use common::{post, user};
use laravel::testing::prelude::*;
use social_interactions::{CanSocialInteract, Error, HasSocialInteractions};

fn error(result: laravel::Result<impl std::fmt::Debug>) -> Error {
    result
        .unwrap_err()
        .downcast_ref::<Error>()
        .cloned()
        .unwrap()
}

#[laravel::test(app = common::create)]
async fn saving_to_a_list_fails_when_save_lists_are_disabled(_app: Application) {
    let result = post()
        .await
        .toggle_save_to_list(&user().await, true, "default", false)
        .await;

    assert_eq!(error(result), Error::SaveListDisabled);
    assert_eq!(
        Error::SaveListDisabled.to_string(),
        "Saving to lists is disabled."
    );
}

#[laravel::test(app = common::create)]
async fn disliking_fails_when_dislikes_are_disabled(_app: Application) {
    let result = user().await.leave_reaction(&post().await, "dislike").await;

    assert_eq!(error(result), Error::DislikeDisabled);
    assert_eq!(Error::DislikeDisabled.to_string(), "Dislike are disabled.");
}

#[laravel::test(app = common::create)]
async fn reacting_fails_when_reactions_are_disabled(_app: Application) {
    let result = user().await.leave_reaction(&post().await, "love").await;

    assert_eq!(error(result), Error::ReactionsDisabled);
    assert_eq!(
        Error::ReactionsDisabled.to_string(),
        "Reactions are disabled."
    );
}

#[laravel::test(app = common::create)]
async fn an_unknown_reaction_is_invalid(_app: Application) {
    let result = user().await.leave_reaction(&post().await, "meh").await;

    assert_eq!(
        error(result).to_string(),
        "Invalid Reaction: Send \"true\" to like or \"false\" to unlike."
    );
}

fn reactions() -> Application {
    common::with(|config| config.enable_reactions = true)
}

#[laravel::test(app = reactions)]
async fn an_unknown_reaction_lists_the_available_reactions(_app: Application) {
    let result = user().await.leave_reaction(&post().await, 9).await;

    assert_eq!(
        error(result).to_string(),
        "Invalid reaction, supported reactions include: 1: like, 2: love, 3: haha, 4: wow, 5: sad, 6: angry"
    );
}
