//! The scope of the form `single-record`: which movie, with or without its credits.
//!
//! Pattern: Value Object (parse once at the edge) - `movie-glass-orchard` is the movie as it stands in the list, `movie-glass-orchard@credits`
//! the same movie with its credits resolved to references (the answer of `movie.open` names it). Nothing else reads the text of a scope.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::kinds;
use fs_movie_module::MovieId;

use crate::forms::refuse;

/// The word after the `@` of a scope that asks for the credits.
const CREDITS: &str = "credits";

/// The movie a scope names and whether it wants the credits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MovieScope {
    pub(crate) id: MovieId,
    pub(crate) credits: bool,
}

impl MovieScope {
    /// The scope as the form source got it (a `urn:uuid:` in front does not count).
    pub(crate) fn parse(text: &str) -> Result<Self, Refusal> {
        let bare = text.strip_prefix("urn:uuid:").unwrap_or(text);
        match bare.split_once('@') {
            None => Ok(Self {
                id: MovieId::read(bare),
                credits: false,
            }),
            Some((id, CREDITS)) => Ok(Self {
                id: MovieId::read(id),
                credits: true,
            }),
            Some(_) => Err(refuse(
                kinds::BAD_ARGUMENTS,
                format!("scope: after @ only \"{CREDITS}\" is known"),
            )),
        }
    }

    /// The scope the answer of `movie.open` names.
    pub(crate) fn with_credits(id: &MovieId) -> String {
        format!("{id}@{CREDITS}")
    }
}
