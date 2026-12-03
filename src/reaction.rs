use crate::{Error, SocialInteractionsConfig};

/// A reaction to leave on a model: `true` or `false` to like or unlike, a reaction position
/// starting from 1, or a reaction name such as `"love"` or `"dislike"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reaction {
    Like(bool),
    Position(i64),
    Name(String),
}

impl From<bool> for Reaction {
    fn from(value: bool) -> Self {
        Self::Like(value)
    }
}

impl From<i64> for Reaction {
    fn from(value: i64) -> Self {
        Self::Position(value)
    }
}

impl From<i32> for Reaction {
    fn from(value: i32) -> Self {
        Self::Position(value.into())
    }
}

impl From<&str> for Reaction {
    fn from(value: &str) -> Self {
        Self::Name(value.into())
    }
}

impl From<String> for Reaction {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

/// The column values a validated reaction writes, and the action its event reports.
pub(crate) struct Resolved {
    pub toggles_like: bool,
    pub is_dislike: bool,
    pub stored: Option<i64>,
    pub action: String,
}

impl Reaction {
    fn is_dislike(&self) -> bool {
        matches!(self, Self::Name(name) if name == "dislike")
    }

    /// Validates the reaction against the configuration, in the PHP package's order.
    pub(crate) fn resolve(&self, config: &SocialInteractionsConfig) -> Result<Resolved, Error> {
        let reactions = config.available_reactions.len() as i64;

        let known = match self {
            Self::Like(_) => true,
            Self::Position(position) => (0..=reactions).contains(position),
            Self::Name(name) => name == "dislike" || config.reaction_position(name).is_some(),
        };

        if !known {
            return Err(Error::invalid_reaction(config));
        }

        if self.is_dislike() && !config.enable_dislikes {
            return Err(Error::DislikeDisabled);
        }

        let needs_reactions = match self {
            Self::Like(_) => false,
            Self::Position(position) => *position >= 2,
            Self::Name(name) => name != "like" && name != "dislike",
        };

        if needs_reactions && !config.enable_reactions {
            return Err(Error::ReactionsDisabled);
        }

        Ok(Resolved {
            toggles_like: matches!(self, Self::Like(true) | Self::Position(1))
                || matches!(self, Self::Name(name) if name == "like"),
            is_dislike: self.is_dislike(),
            stored: self.stored(config),
            action: self.action(config),
        })
    }

    fn stored(&self, config: &SocialInteractionsConfig) -> Option<i64> {
        if !config.enable_reactions {
            return None;
        }

        Some(match self {
            Self::Like(like) => i64::from(*like),
            Self::Position(position) => *position,
            Self::Name(name) => config.reaction_position(name).unwrap_or(0),
        })
    }

    fn action(&self, config: &SocialInteractionsConfig) -> String {
        match self {
            Self::Like(_) => "liked".into(),
            _ if config.enable_reactions => "reaction".into(),
            Self::Position(0) => String::new(),
            Self::Position(1) => "liked".into(),
            Self::Position(position) => format!("{position}d"),
            Self::Name(name) => format!("{name}d"),
        }
    }
}
