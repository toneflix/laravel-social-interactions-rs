use std::ops::Index;

use laravel::db::Builder;
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::helpers::past_tense;
use crate::{SocialInteraction, SocialInteractionSave, SocialInteractionsConfig};

/// A model's interaction totals, and optionally one interactor's interaction states, keyed by
/// the names in [`KeyMaps`](crate::KeyMaps).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct InteractionData(Map<String, Value>);

impl InteractionData {
    /// The value under a key, such as `votes` or `liked`.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key)
    }

    /// Whether the data has a key.
    pub fn contains_key(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// The data as a JSON object.
    pub fn into_inner(self) -> Map<String, Value> {
        self.0
    }

    /// Sums and counts the interactions in the database.
    pub(crate) async fn totals(interactions: Builder<SocialInteraction>) -> laravel::Result<Self> {
        let keys = &SocialInteractionsConfig::current().key_maps;

        let votes: Option<i64> = interactions.sum(SocialInteraction::votes).await?;
        let likes = interactions
            .clone()
            .filter(SocialInteraction::liked.eq(true))
            .count()
            .await?;
        let dislikes = interactions
            .clone()
            .filter(SocialInteraction::disliked.eq(true))
            .count()
            .await?;
        let reactions = interactions
            .filter(SocialInteraction::reaction_position.gt(0))
            .count()
            .await?;

        let mut data = Map::new();

        data.insert(keys.vote.plural(), json!(votes.unwrap_or(0)));
        data.insert(keys.like.plural(), json!(likes));
        data.insert(keys.dislike.plural(), json!(dislikes));
        data.insert(keys.reaction.plural(), json!(reactions));

        Ok(Self(data))
    }

    /// Adds the interactor's own states, as the PHP `interactionData` attribute does.
    pub(crate) fn with_states(
        mut self,
        interaction: Option<&SocialInteraction>,
        saved_item: Option<&SocialInteractionSave>,
    ) -> Self {
        let config = SocialInteractionsConfig::current();
        let keys = &config.key_maps;

        let saved = interaction.is_some_and(|i| i.saved);
        let votes = interaction.map_or(0, |i| i.votes);
        let liked = interaction.is_some_and(|i| i.liked);
        let disliked = interaction.is_some_and(|i| i.disliked);
        let reaction = interaction.and_then(SocialInteraction::reaction);

        let icon = |name: &str, active: bool| {
            config
                .icon_classes
                .get(name)
                .map(|icon| if active { icon.second() } else { icon.first() })
                .unwrap_or_default()
                .to_owned()
        };

        let shown = reaction.as_deref().unwrap_or("like");
        let reaction_icon = config
            .icon_classes
            .get(shown)
            .map(|icon| icon.first().to_owned());
        let reaction_color = config.reaction_colors.get(shown).cloned();

        let (saved_key, voted_key) = (past_tense(&keys.save), past_tense(&keys.vote));
        let (liked_key, reacted_key) = (past_tense(&keys.like), past_tense(&keys.react));
        let disliked_key = past_tense(&keys.dislike);

        let states = [
            (saved_key.clone(), json!(saved)),
            (
                "list_name".into(),
                json!(saved_item.and_then(|item| item.list_name.clone())),
            ),
            (voted_key.clone(), json!(votes > 0)),
            (liked_key, json!(liked)),
            (reacted_key, json!(liked || reaction.is_some())),
            (format!("own{}", keys.vote.plural()), json!(votes)),
            (disliked_key.clone(), json!(disliked)),
            (keys.reaction.clone(), json!(reaction)),
            (format!("{}_color", keys.reaction), json!(reaction_color)),
            (
                "state_icons".into(),
                json!({
                    saved_key: icon("save", saved),
                    voted_key: icon("vote", votes > 0),
                    disliked_key: icon("dislike", disliked),
                    (keys.reaction.clone()): reaction_icon,
                }),
            ),
        ];

        self.0.extend(states);

        self
    }
}

impl Index<&str> for InteractionData {
    type Output = Value;

    fn index(&self, key: &str) -> &Value {
        self.0.get(key).unwrap_or(&Value::Null)
    }
}
