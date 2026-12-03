mod common;

use common::{post, user};
use laravel::testing::prelude::*;
use social_interactions::CanSocialInteract;

fn reactions() -> Application {
    common::with(|config| config.enable_reactions = true)
}

#[laravel::test(app = reactions)]
async fn it_reacts_by_position_and_by_name(_app: Application) {
    let user = user().await;

    for (position, name) in ["like", "love", "haha", "wow", "sad", "angry"]
        .into_iter()
        .enumerate()
    {
        let by_position = user
            .leave_reaction(&post().await, position as i64 + 1)
            .await
            .unwrap();
        let by_name = user.leave_reaction(&post().await, name).await.unwrap();

        assert_eq!(by_position.reaction().as_deref(), Some(name));
        assert_eq!(by_name.reaction().as_deref(), Some(name));
    }
}

#[laravel::test(app = reactions)]
async fn reacting_again_replaces_the_reaction(_app: Application) {
    let (user, post) = (user().await, post().await);

    user.leave_reaction(&post, "love").await.unwrap();
    let interaction = user.leave_reaction(&post, "wow").await.unwrap();

    assert_eq!(interaction.reaction().as_deref(), Some("wow"));
    assert!(!interaction.liked);
}
