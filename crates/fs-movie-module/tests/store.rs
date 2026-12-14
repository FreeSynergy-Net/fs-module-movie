//! The memory store passes the rows of the kit.
//!
//! Pattern: Conformance suite (the rows of the port run against the memory store).

use fs_movie_module::{MemoryMovies, kit};

#[tokio::test(flavor = "current_thread")]
async fn the_memory_store_passes_the_kit() {
    kit::run(|movies| async move { MemoryMovies::seeded(movies) }).await;
}
