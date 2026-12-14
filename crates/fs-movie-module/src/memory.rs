//! The movies in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use async_trait::async_trait;

use crate::{Movie, MovieId, MoviePage, MovieProblem, Movies, PageRequest};

/// Movies in a `Vec`, in the order they were given (the sample loader seeds it).
#[derive(Debug)]
pub struct MemoryMovies {
    all: Vec<Movie>,
}

impl MemoryMovies {
    /// A store holding `movies`.
    #[must_use]
    pub fn seeded(movies: Vec<Movie>) -> Self {
        Self { all: movies }
    }
}

#[async_trait]
impl Movies for MemoryMovies {
    async fn get(&self, id: &MovieId) -> Result<Movie, MovieProblem> {
        self.all
            .iter()
            .find(|m| m.id() == id)
            .cloned()
            .ok_or_else(|| MovieProblem::NotFound(id.clone()))
    }

    async fn list(&self, page: PageRequest) -> Result<MoviePage, MovieProblem> {
        Ok(MoviePage {
            items: self
                .all
                .iter()
                .skip(page.skip)
                .take(page.take)
                .cloned()
                .collect(),
            total: self.all.len(),
        })
    }
}
