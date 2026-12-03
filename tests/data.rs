mod common;

use common::{post, user};
use laravel::testing::prelude::*;
use serde_json::json;
use social_interactions::{CanSocialInteract, HasSocialInteractions};

fn everything() -> Application {
    common::with(|config| {
        config.enable_dislikes = true;
        config.enable_reactions = true;
        config.multiple_votes = true;
    })
}

#[laravel::test(app = everything)]
async fn it_builds_the_interaction_data(_app: Application) {
    let post = post().await;

    let first = user().await;
    first.leave_reaction(&post, "like").await.unwrap();
    post.toggle_save(&first, true).await.unwrap();
    post.give_vote(&first, true).await.unwrap();

    let second = user().await;
    second.leave_reaction(&post, "love").await.unwrap();
    post.give_vote(&second, true).await.unwrap();
    post.give_vote(&second, true).await.unwrap();

    let third = user().await;
    third.leave_reaction(&post, "dislike").await.unwrap();
    for _ in 0..3 {
        post.give_vote(&third, true).await.unwrap();
    }

    let totals = post.social_interaction_data().await.unwrap();

    assert_eq!(
        serde_json::to_value(&totals).unwrap(),
        json!({ "votes": 6, "likes": 1, "dislikes": 1, "reactions": 2 })
    );
    assert!(!totals.contains_key("voted"));

    let third = post.social_interaction_data_for(&third).await.unwrap();

    assert_eq!(third["votes"], 6);
    assert_eq!(third["voted"], true);
    assert_eq!(third["ownvotes"], 3);
    assert_eq!(third["disliked"], true);
    assert_eq!(third["reacted"], false);
    assert_eq!(third["state_icons"]["disliked"], "fas fa-thumbs-down");

    let second = post.social_interaction_data_for(&second).await.unwrap();

    assert_eq!(second["reaction"], "love");
    assert_eq!(second["reaction_color"], "red");
    assert_eq!(second["reacted"], true);
    assert_eq!(second["state_icons"]["reaction"], "fas fa-heart");

    let first = post.social_interaction_data_for(&first).await.unwrap();

    assert_eq!(first["saved"], true);
    assert_eq!(first["liked"], true);
    assert_eq!(first["state_icons"]["saved"], "fas fa-bookmark");
}

fn stars() -> Application {
    common::with(|config| config.key_maps.vote = "star".into())
}

#[laravel::test(app = stars)]
async fn it_uses_the_key_maps(_app: Application) {
    let (user, post) = (user().await, post().await);

    post.give_vote(&user, true).await.unwrap();

    let data = post.social_interaction_data_for(&user).await.unwrap();

    assert_eq!(data["stars"], 1);
    assert_eq!(data["starred"], true);
    assert_eq!(data["ownstars"], 1);
}

#[laravel::test(app = common::create)]
async fn an_interactor_without_interactions_has_empty_states(_app: Application) {
    let data = post()
        .await
        .social_interaction_data_for(&user().await)
        .await
        .unwrap();

    assert_eq!(data["saved"], false);
    assert_eq!(data["reaction"], serde_json::Value::Null);
    assert_eq!(data["reaction_color"], "blue");
}
