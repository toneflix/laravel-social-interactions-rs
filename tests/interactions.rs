mod common;

use common::{post, user};
use laravel::event;
use laravel::testing::prelude::*;
use social_interactions::{CanSocialInteract, HasSocialInteractions, SocialInteractionDone};

#[laravel::test(app = common::create)]
async fn it_likes_an_item(_app: Application) {
    let user = user().await;

    assert!(user.leave_reaction(&post().await, 1).await.unwrap().liked);
    assert!(
        user.leave_reaction(&post().await, true)
            .await
            .unwrap()
            .liked
    );
    assert!(
        user.leave_reaction(&post().await, "like")
            .await
            .unwrap()
            .liked
    );
}

#[laravel::test(app = common::create)]
async fn it_unlikes_an_item(_app: Application) {
    let (user, post) = (user().await, post().await);

    assert!(
        !user
            .leave_reaction(&common::post().await, false)
            .await
            .unwrap()
            .liked
    );
    assert!(
        !user
            .leave_reaction(&common::post().await, 0)
            .await
            .unwrap()
            .liked
    );

    assert!(user.leave_reaction(&post, true).await.unwrap().liked);
    assert!(post.is_liked(&user).await.unwrap());
    assert!(!user.leave_reaction(&post, true).await.unwrap().liked);
    assert!(!post.is_liked(&user).await.unwrap());
}

fn dislikes() -> Application {
    common::with(|config| config.enable_dislikes = true)
}

#[laravel::test(app = dislikes)]
async fn it_dislikes_and_undislikes_an_item(_app: Application) {
    let (user, post) = (user().await, post().await);

    let first = user.leave_reaction(&post, "dislike").await.unwrap();
    assert!(first.disliked);
    assert!(post.is_disliked(&user).await.unwrap());

    let second = user.leave_reaction(&post, "dislike").await.unwrap();
    assert!(!second.disliked);
    assert_eq!(first.id, second.id);
}

#[laravel::test(app = common::create)]
async fn it_votes_once_by_default(_app: Application) {
    let (user, post) = (user().await, post().await);

    post.give_vote(&user, true).await.unwrap();
    let interaction = post.give_vote(&user, true).await.unwrap();

    assert_eq!(interaction.votes, 1);
    assert!(post.is_voted(&user).await.unwrap());
}

fn unvotes() -> Application {
    common::with(|config| config.enable_unvote = true)
}

#[laravel::test(app = unvotes)]
async fn it_unvotes_an_item(_app: Application) {
    let (user, post) = (user().await, post().await);

    assert_eq!(post.give_vote(&user, true).await.unwrap().votes, 1);
    assert_eq!(post.give_vote(&user, false).await.unwrap().votes, 0);
    assert!(!post.is_voted(&user).await.unwrap());
}

fn multiple_votes() -> Application {
    common::with(|config| config.multiple_votes = true)
}

#[laravel::test(app = multiple_votes)]
async fn it_votes_an_item_several_times(_app: Application) {
    let (user, post) = (user().await, post().await);

    for _ in 0..3 {
        post.give_vote(&user, true).await.unwrap();
    }

    assert_eq!(post.give_vote(&user, true).await.unwrap().votes, 4);
}

#[laravel::test(app = common::create)]
async fn it_uses_one_interaction_per_interactor_and_model(_app: Application) {
    let (user, post) = (user().await, post().await);

    let liked = user.leave_reaction(&post, 1).await.unwrap();
    let saved = post.toggle_save(&user, true).await.unwrap();

    assert_eq!(liked.id, saved.id);
    assert_eq!(post.social_interactions().count().await.unwrap(), 1);
    assert_eq!(user.social_interacts().count().await.unwrap(), 1);
}

#[laravel::test(app = common::create)]
async fn it_dispatches_the_interaction_event(_app: Application) {
    let events = event::fake();

    user()
        .await
        .leave_reaction(&post().await, true)
        .await
        .unwrap();

    events.assert_dispatched_where::<SocialInteractionDone>(|event| event.action == "liked");
}

#[laravel::test(app = common::create)]
async fn it_reports_reactions_and_likes_as_reacted(_app: Application) {
    let (user, post) = (user().await, post().await);

    assert!(!post.is_reacted(&user).await.unwrap());

    post.give_vote(&user, true).await.unwrap();
    assert!(!post.is_reacted(&user).await.unwrap());

    user.leave_reaction(&post, true).await.unwrap();
    assert!(post.is_reacted(&user).await.unwrap());
}
