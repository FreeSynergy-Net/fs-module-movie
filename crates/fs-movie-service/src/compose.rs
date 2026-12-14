//! The ONE way the movie module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the owner (ready, never asked for here) and who on a connection is a person come from the composition
//! root; no owner makes no module. The movies are the memory store seeded with the sample movies (data); the store over the object
//! model replaces it (a card in CHECKLIST.md), no other file changes.

use std::io;

use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_movie_module::{MemoryMovies, Movies, Roles, Samples};
use fs_rpc::{Ports, Start};

use crate::core::MovieCore;
use crate::limits::Limits;
use crate::service::MovieService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-movie-service";

/// The module over the sample movies. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made then).
pub fn build(start: &Start) -> io::Result<MovieService<MemoryMovies>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let movies = MemoryMovies::seeded(Samples::standard(&Roles::standard()).movies);
    Ok(build_over(movies, me, ports, Limits::standard()))
}

/// The module over a store of movies (the memory store of a test, or later the object store) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<R: Movies + 'static>(
    movies: R,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> MovieService<R> {
    let core = MovieCore::new(movies, limits, Box::new(OwnerOnly::new(me)));
    MovieService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
