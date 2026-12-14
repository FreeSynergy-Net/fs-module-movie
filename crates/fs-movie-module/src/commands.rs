//! The keys of the commands of the kind `Movie`.
//!
//! Pattern: Value Object - the keys are made once from the kind key `movie`, so no caller spells a key by hand.

use fs_kernel_types::{CheckedName as _, CommandKey, KindKey, TypeProblem};

/// The commands of the first slice: list, get and open (all read only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieCommands {
    /// `movie.list`: the movies of a scope, paged.
    pub list: CommandKey,
    /// `movie.get`: one movie.
    pub get: CommandKey,
    /// `movie.open`: one movie with its credits resolved to references.
    pub open: CommandKey,
}

impl MovieCommands {
    /// The keys of the kind `movie`.
    ///
    /// # Errors
    /// What the key types refuse; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        let kind = KindKey::parse("movie")?;
        Ok(Self {
            list: CommandKey::of(&kind, "list")?,
            get: CommandKey::of(&kind, "get")?,
            open: CommandKey::of(&kind, "open")?,
        })
    }

    /// All three, in the order list, get, open.
    #[must_use]
    pub fn all(&self) -> [&CommandKey; 3] {
        [&self.list, &self.get, &self.open]
    }
}
