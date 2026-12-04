use laravel::errors::Status;

use crate::SocialInteractionsConfig;

/// An interaction the configuration doesn't allow, mirroring the PHP package's
/// `InvalidInteractionException`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
pub enum Error {
    /// The reaction is neither a boolean, a reaction position, nor a reaction name.
    #[error("{0}")]
    #[status(422)]
    InvalidReaction(String),

    #[error("Dislike are disabled.")]
    #[status(422)]
    DislikeDisabled,

    #[error("Saving to lists is disabled.")]
    #[status(422)]
    SaveListDisabled,

    #[error("Reactions are disabled.")]
    #[status(422)]
    ReactionsDisabled,
}

impl Error {
    pub(crate) fn invalid_reaction(config: &SocialInteractionsConfig) -> Self {
        if !config.enable_reactions {
            return Self::InvalidReaction(
                "Invalid Reaction: Send \"true\" to like or \"false\" to unlike.".into(),
            );
        }

        let reactions = config
            .available_reactions
            .iter()
            .enumerate()
            .map(|(index, reaction)| format!("{}: {reaction}", index + 1))
            .collect::<Vec<_>>()
            .join(", ");

        Self::InvalidReaction(format!(
            "Invalid reaction, supported reactions include: {reactions}"
        ))
    }
}
