//! The rows every store of the port `Movies` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on a store seeded with the sample movies; the rows say
//! what the port promises and nothing about where the movies live. Behind the feature `conformance`.

use std::future::Future;

use crate::{Movie, MovieId, MovieProblem, Movies, PageRequest, Roles, Samples};

/// The sample movies a store of the kit is seeded with.
#[must_use]
pub fn seed() -> Vec<Movie> {
    Samples::standard(&Roles::standard()).movies
}

/// Runs every row; `make` gives a fresh store holding exactly the movies it is given.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<M, F, Fut>(make: F)
where
    M: Movies,
    F: Fn(Vec<Movie>) -> Fut,
    Fut: Future<Output = M>,
{
    seeded_movie_reads_back(&make(seed()).await).await;
    unknown_id_is_not_found(&make(seed()).await).await;
    list_is_paged_in_order(&make(seed()).await).await;
    credits_come_with_the_movie_as_references(&make(seed()).await).await;
}

async fn seeded_movie_reads_back(store: &impl Movies) {
    let first = seed().remove(0);
    assert_eq!(store.get(first.id()).await.unwrap(), first);
}

async fn unknown_id_is_not_found(store: &impl Movies) {
    let id = MovieId::read("movie-nobody-filmed");
    assert_eq!(store.get(&id).await.err(), Some(MovieProblem::NotFound(id)));
}

async fn list_is_paged_in_order(store: &impl Movies) {
    let all = seed();
    let page = store.list(PageRequest { skip: 1, take: 2 }).await.unwrap();
    assert_eq!(page.total, all.len());
    assert_eq!(page.items, all[1..3]);
    let beyond = store
        .list(PageRequest { skip: 500, take: 2 })
        .await
        .unwrap();
    assert_eq!(beyond.items.len(), 0);
    assert_eq!(beyond.total, all.len());
}

async fn credits_come_with_the_movie_as_references(store: &impl Movies) {
    for was in seed() {
        let got = store.get(was.id()).await.unwrap();
        assert_ne!(got.credits(), []);
        assert_eq!(got.credits(), was.credits());
    }
}
