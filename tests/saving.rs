mod common;

use common::{post, user};
use laravel::testing::prelude::*;
use social_interactions::{CanSocialInteract, HasSocialInteractions, SocialInteractionSave};

fn save_lists() -> Application {
    common::with(|config| config.enable_save_lists = true)
}

#[laravel::test(app = common::create)]
async fn it_saves_an_item(_app: Application) {
    let (user, post) = (user().await, post().await);

    let interaction = post.toggle_save(&user, true).await.unwrap();

    assert!(interaction.saved);
    assert!(post.is_saved(&user, None).await.unwrap());
}

#[laravel::test(app = common::create)]
async fn it_unsaves_a_saved_item(_app: Application) {
    let (user, post) = (user().await, post().await);

    assert!(post.toggle_save(&user, true).await.unwrap().saved);
    assert!(post.is_saved(&user, None).await.unwrap());

    assert!(!post.toggle_save(&user, false).await.unwrap().saved);
    assert!(!post.is_saved(&user, None).await.unwrap());
}

#[laravel::test(app = save_lists)]
async fn it_saves_an_item_to_a_list(_app: Application) {
    let (user, post) = (user().await, post().await);

    let interaction = post
        .toggle_save_to_list(&user, true, "default", false)
        .await
        .unwrap();
    let item = interaction.saved_item().first().await.unwrap().unwrap();

    assert_eq!(item.saveable_id, Some(post.id));
    assert_eq!(item.list_name.as_deref(), Some("default"));
    assert!(post.is_saved(&user, Some("default")).await.unwrap());
}

#[laravel::test(app = save_lists)]
async fn it_unsaves_an_item_from_a_list(_app: Application) {
    let (user, post) = (user().await, post().await);

    post.toggle_save_to_list(&user, true, "default", false)
        .await
        .unwrap();
    assert!(post.is_saved(&user, Some("default")).await.unwrap());

    let interaction = post
        .toggle_save_to_list(&user, false, "default", false)
        .await
        .unwrap();

    assert!(interaction.saved_item().first().await.unwrap().is_none());
    assert!(!interaction.saved);
    assert!(!post.is_saved(&user, Some("default")).await.unwrap());
}

#[laravel::test(app = save_lists)]
async fn it_counts_the_items_in_a_list(_app: Application) {
    let user = user().await;

    for _ in 0..4 {
        post()
            .await
            .toggle_save_to_list(&user, true, "default", false)
            .await
            .unwrap();
    }

    let count = user
        .saved_social_interacts()
        .filter(SocialInteractionSave::list("default"))
        .count()
        .await
        .unwrap();

    assert_eq!(count, 4);
}

#[laravel::test(app = save_lists)]
async fn it_lists_and_deletes_the_saved_lists(_app: Application) {
    let user = user().await;

    for list in [
        "default", "default", "reusable", "reusable", "reusable", "dance",
    ] {
        post()
            .await
            .toggle_save_to_list(&user, true, list, false)
            .await
            .unwrap();
    }

    assert_eq!(
        user.saved_social_lists(10).await.unwrap(),
        ["dance", "default", "reusable"]
    );
    assert_eq!(user.saved_social_lists(1).await.unwrap(), ["dance"]);

    assert_eq!(user.delete_saved_social_list("reusable").await.unwrap(), 3);
    assert_eq!(
        user.saved_social_lists(10).await.unwrap(),
        ["dance", "default"]
    );
    assert_eq!(
        user.social_interacts()
            .filter(social_interactions::SocialInteraction::saved.eq(true))
            .count()
            .await
            .unwrap(),
        3
    );

    assert_eq!(user.delete_saved_social_list(true).await.unwrap(), 3);
    assert!(user.saved_social_lists(10).await.unwrap().is_empty());
}
