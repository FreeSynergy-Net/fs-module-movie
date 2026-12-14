//! A movie.
//!
//! Pattern: Value Object (the kind `Movie` of the module) - tells itself who took part in a role: the caller says the role it wants
//! and gets the credits; the rule of the selection lives here, never in the caller (Tell, don't ask).

use fs_kernel_types::{Duration, Keywords, Line};

use crate::{Credit, MovieId, MovieTitle, ReleaseDate, Role};

/// A movie as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movie {
    id: MovieId,
    title: MovieTitle,
    released: ReleaseDate,
    runtime: Duration,
    genres: Keywords,
    synopsis: Line,
    credits: Vec<Credit>,
}

impl Movie {
    /// A movie. Only a store (or the sample loader) makes one.
    #[must_use]
    pub fn kept(
        id: MovieId,
        title: MovieTitle,
        released: ReleaseDate,
        runtime: Duration,
        genres: Keywords,
        synopsis: Line,
        credits: Vec<Credit>,
    ) -> Self {
        Self {
            id,
            title,
            released,
            runtime,
            genres,
            synopsis,
            credits,
        }
    }

    /// The identity.
    #[must_use]
    pub fn id(&self) -> &MovieId {
        &self.id
    }

    /// The title.
    #[must_use]
    pub fn title(&self) -> &MovieTitle {
        &self.title
    }

    /// The date of release, as exactly as it is known (a year stays a year).
    #[must_use]
    pub fn released(&self) -> ReleaseDate {
        self.released
    }

    /// The runtime.
    #[must_use]
    pub fn runtime(&self) -> &Duration {
        &self.runtime
    }

    /// The genres.
    #[must_use]
    pub fn genres(&self) -> &Keywords {
        &self.genres
    }

    /// The short synopsis, a text object.
    #[must_use]
    pub fn synopsis(&self) -> &Line {
        &self.synopsis
    }

    /// Every credit, in the order they were given.
    #[must_use]
    pub fn credits(&self) -> &[Credit] {
        &self.credits
    }

    /// The credits in one role.
    pub fn credits_in<'a>(&'a self, role: &'a Role) -> impl Iterator<Item = &'a Credit> {
        self.credits.iter().filter(move |c| c.role() == role)
    }
}
