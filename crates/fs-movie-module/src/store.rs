//! The port of the movies: what the module needs from a store, and nothing about where the movies live.
//!
//! Pattern: Repository - one async trait; the memory store (and, later, the object-model store) stand behind it. The credits are
//! parts of a movie and come with it. No create or edit yet (cards in the checklist).

use async_trait::async_trait;

use crate::{Movie, MovieId, MovieProblem};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many movies to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A page of movies and how many there are in all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoviePage {
    /// The movies of the page, in the order they were made.
    pub items: Vec<Movie>,
    /// All movies of the store.
    pub total: usize,
}

/// The store of movies. Every call is one unit.
#[async_trait]
pub trait Movies: Send + Sync {
    /// One movie with its credits.
    ///
    /// # Errors
    /// [`MovieProblem::NotFound`].
    async fn get(&self, id: &MovieId) -> Result<Movie, MovieProblem>;

    /// A page of movies.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<MoviePage, MovieProblem>;
}
