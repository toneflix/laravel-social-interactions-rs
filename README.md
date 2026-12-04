# Laravel Social Interactions for Rust

Saves, votes, likes, dislikes and reactions between [Laravel Rust](https://laravel.com/rust) models. It's the Rust port of [toneflix/laravel-social-interactions](https://github.com/toneflix/laravel-social-interactions), with the same tables, options, events and error messages.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.1, with a database driver enabled
- Models whose key is an `i64`

## Installation

```shell
cargo add laravel-social-interactions
```

The crate uses whichever database driver your application enables on `laravel-rust`. You can also pick one through the crate's `sqlite`, `postgres` or `mysql` feature.

Register the provider in `src/app.rs`. It adds the `social_interactions` and `social_interaction_saves` migrations, so run `migrate` afterwards:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(social_interactions::SocialInteractionsServiceProvider);
    })
```

## Configuration

`SocialInteractionsConfig` holds the same options as the PHP `social-interactions.php` file, with the same defaults. Change them in `with_config`:

```rust
use social_interactions::SocialInteractionsConfig;

.with_config(|config, _| {
    let social = config.section_mut::<SocialInteractionsConfig>();

    social.enable_reactions = true;
    social.enable_dislikes = true;
    social.enable_save_lists = true;
    social.key_maps.vote = "star".into();
})
```

| Option | Default |
| --- | --- |
| `multiple_votes`, `enable_unvote`, `enable_dislikes`, `enable_reactions`, `enable_save_lists` | `false` |
| `available_reactions` | `like`, `love`, `haha`, `wow`, `sad`, `angry` |
| `key_maps` | `vote`, `like`, `save`, `react`, `dislike`, `reaction` |
| `icon_classes` | Font Awesome classes, as `Icon::Single` or an `Icon::Pair` of inactive and active classes |
| `reaction_colors` | `like` is blue, `love` red, `angry` orange, the rest yellow |

## Usage

Implement `CanSocialInteract` for the model that interacts, and `HasSocialInteractions` for the model it interacts with. A model may implement both.

```rust
use social_interactions::{CanSocialInteract, HasSocialInteractions};

impl CanSocialInteract for User {}
impl HasSocialInteractions for Post {}
```

```rust
// Likes, dislikes and reactions. Leaving the same like or dislike again removes it.
user.leave_reaction(&post, true).await?;
user.leave_reaction(&post, "dislike").await?;
user.leave_reaction(&post, "love").await?;
user.leave_reaction(&post, 2).await?;

post.is_liked(&user).await?;
post.is_disliked(&user).await?;
post.is_reacted(&user).await?;

// Votes
post.give_vote(&user, true).await?;
post.is_voted(&user).await?;

// Saves and lists
post.toggle_save(&user, true).await?;
post.toggle_save_to_list(&user, true, "default", false).await?;
post.is_saved(&user, Some("default")).await?;

let lists = user.saved_social_lists(50).await?;
user.delete_saved_social_list("default").await?;
user.delete_saved_social_list(true).await?;

// Relationships, as query builders you can filter and paginate
let interactions = post.social_interactions().paginate(10).await?;
let saves = user.saved_social_interacts().filter(SocialInteractionSave::list("default")).get().await?;
let interaction = post.model_interaction(&user).await?;

// Interaction data
let totals = post.social_interaction_data().await?;
let data = post.social_interaction_data_for(&user).await?;
let voted = &data["voted"];
```

Every interaction dispatches `SocialInteractionDone`, with the written record in `interaction` and the action (`liked`, `disliked`, `reaction`, `saved`, `save_list` or `votes`) in `action`.

| PHP | Rust |
| --- | --- |
| `CanSocialInteract`, `HasSocialInteractions` traits | traits of the same names |
| `SocialInteractible` trait | implement both traits |
| `leaveReaction`, `giveVote`, `toggleSave`, `toggleSaveToList` | `leave_reaction`, `give_vote`, `toggle_save`, `toggle_save_to_list`, all `async` |
| `isSaved`, `isVoted`, `isLiked`, `isDisliked`, `isReacted` | `is_saved`, `is_voted`, `is_liked`, `is_disliked`, `is_reacted` |
| `socialInteractions`, `socialInteractionSaves`, `socialInteracts`, `savedSocialInteracts` | the same names in snake case, returning query builders |
| `$interaction->reaction` | `interaction.reaction()` |
| `$interaction->savedItem` | `interaction.saved_item().first().await?` |
| `socialInteractionData($user)` | `social_interaction_data_for(&user)` |
| `InvalidInteractionException` | `social_interactions::Error` |

### Differences from the PHP package

- The table names are fixed as `social_interactions` and `social_interaction_saves`, because a Rust model's table is set at compile time. The `tables` option doesn't exist.
- Interacting with a model that doesn't implement `HasSocialInteractions` fails to compile, rather than throwing `InvalidInteractionException`. There's no `SocialInteractions` facade, because the traits already give every method.
- The morph type column stores the model's morph name, such as `post`, rather than the PHP class name.
- `saved`, `votes`, `liked` and `disliked` aren't nullable.
- `saved_social_lists` takes a limit, returns the names in alphabetical order and leaves out saves without a list name. `delete_saved_social_list` returns how many saves it deleted, rather than the remaining lists, and unsaves every interaction the deleted lists held. The PHP package unsaved only the first.
- `is_reacted` and the `reactions` total count a like or a stored reaction. The PHP package also counted interactions whose reaction column held `0`, such as a vote.
- The `state_icons` show the active class when the state is on, for the saved, voted and disliked states, as the PHP README documents. The PHP package picked the icon from the saved state for all three.
- `model_interaction` returns `None` when there's no interaction, rather than an unsaved model.
- `social_interaction_data_for` without an interaction returns the states of an empty interaction.
- Interaction errors respond with a `422` status.

## Testing

```shell
cargo test
```

The tests run against an in-memory SQLite database.

## Releasing

Publishing a GitHub release or pushing a version tag, such as `v0.2.0` or `0.2.0`, sets that version in `Cargo.toml`, commits the bump to the default branch, runs the tests and publishes the crate to crates.io with the `CARGO_REGISTRY_TOKEN` repository secret.

## License

MIT. See [LICENSE.md](LICENSE.md).
