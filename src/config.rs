use std::collections::HashMap;

/// The package configuration, the counterpart of the PHP package's `social-interactions.php`.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<social_interactions::SocialInteractionsConfig>().enable_reactions = true;
/// ```
#[derive(Debug, Clone)]
pub struct SocialInteractionsConfig {
    /// Lets an interactor vote for the same model more than once.
    pub multiple_votes: bool,
    /// Lets `give_vote(.., false)` reset an interactor's votes.
    pub enable_unvote: bool,
    /// Allows the `dislike` reaction.
    pub enable_dislikes: bool,
    /// Stores named reactions instead of plain likes.
    pub enable_reactions: bool,
    /// Allows saving models to named lists.
    pub enable_save_lists: bool,
    /// The reactions an interactor may leave, stored by their position starting from 1.
    pub available_reactions: Vec<String>,
    /// The names used for the keys of the interaction data.
    pub key_maps: KeyMaps,
    /// The icon for each reaction and interaction state.
    pub icon_classes: HashMap<String, Icon>,
    /// The color for each reaction.
    pub reaction_colors: HashMap<String, String>,
}

/// The names used for the keys of the interaction data.
#[derive(Debug, Clone)]
pub struct KeyMaps {
    pub vote: String,
    pub like: String,
    pub save: String,
    pub react: String,
    pub dislike: String,
    pub reaction: String,
}

/// An icon class, either one class or an `(inactive, active)` pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Icon {
    Single(String),
    Pair(String, String),
}

impl Icon {
    fn pair(inactive: &str, active: &str) -> Self {
        Self::Pair(inactive.into(), active.into())
    }

    /// The first class of the icon.
    pub fn first(&self) -> &str {
        match self {
            Self::Single(class) | Self::Pair(class, _) => class,
        }
    }

    /// The second class of a pair, or the only class of a single icon.
    pub fn second(&self) -> &str {
        match self {
            Self::Single(class) | Self::Pair(_, class) => class,
        }
    }
}

impl Default for KeyMaps {
    fn default() -> Self {
        Self {
            vote: "vote".into(),
            like: "like".into(),
            save: "save".into(),
            react: "react".into(),
            dislike: "dislike".into(),
            reaction: "reaction".into(),
        }
    }
}

impl Default for SocialInteractionsConfig {
    fn default() -> Self {
        let single = |class: &str| Icon::Single(class.into());

        Self {
            multiple_votes: false,
            enable_unvote: false,
            enable_dislikes: false,
            enable_reactions: false,
            enable_save_lists: false,
            available_reactions: ["like", "love", "haha", "wow", "sad", "angry"]
                .map(String::from)
                .to_vec(),
            key_maps: KeyMaps::default(),
            icon_classes: HashMap::from([
                ("love".into(), single("fas fa-heart")),
                ("haha".into(), single("fas fa-face-laugh")),
                ("wow".into(), single("fas fa-face-surprise")),
                ("sad".into(), single("fas fa-face-sad-tear")),
                ("angry".into(), single("fas fa-face-angry")),
                (
                    "like".into(),
                    Icon::pair("far fa-thumbs-up", "fas fa-thumbs-up"),
                ),
                (
                    "save".into(),
                    Icon::pair("far fa-bookmark", "fas fa-bookmark"),
                ),
                (
                    "vote".into(),
                    Icon::pair("far fa-check-circle", "fas fa-check-circle"),
                ),
                (
                    "dislike".into(),
                    Icon::pair("far fa-thumbs-down", "fas fa-thumbs-down"),
                ),
            ]),
            reaction_colors: HashMap::from(
                [
                    ("like", "blue"),
                    ("love", "red"),
                    ("haha", "yellow"),
                    ("wow", "yellow"),
                    ("sad", "yellow"),
                    ("angry", "orange"),
                ]
                .map(|(reaction, color)| (reaction.into(), color.into())),
            ),
        }
    }
}

impl SocialInteractionsConfig {
    /// The configuration the application registered.
    pub fn current() -> Self {
        laravel::config().section::<Self>().clone()
    }

    /// The name of a stored reaction position, which starts from 1.
    pub fn reaction_name(&self, position: i64) -> Option<&str> {
        let index = usize::try_from(position).ok()?.checked_sub(1)?;

        self.available_reactions.get(index).map(String::as_str)
    }

    /// The stored position of a named reaction, which starts from 1.
    pub fn reaction_position(&self, name: &str) -> Option<i64> {
        let index = self.available_reactions.iter().position(|r| r == name)?;

        i64::try_from(index + 1).ok()
    }
}
