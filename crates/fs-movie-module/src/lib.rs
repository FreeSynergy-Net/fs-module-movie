//! `fs-movie-module`: what the module `movie` knows about its kinds `Movie` (a `CreativeWork` with a release year, a runtime, genres
//! and a synopsis) and `Credit` (a role entry that links a movie to a person profile by reference and never holds person data):
//! the keys of its commands, the roles (data), the port `Movies` (list, get) with a memory store, the sample movies (data) and the
//! conformance kit. The service on top (forms, catalog, texts) takes its rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod commands;
mod credit;
mod date;
mod kind;
#[cfg(feature = "conformance")]
pub mod kit;
mod memory;
mod movie;
mod names;
mod problem;
mod role;
mod samples;
mod store;
mod words;

pub use commands::MovieCommands;
pub use credit::Credit;
pub use date::ReleaseDate;
pub use kind::{CreditKind, MovieKind};
pub use memory::MemoryMovies;
pub use movie::Movie;
pub use names::{MovieId, MovieTitle};
pub use problem::MovieProblem;
pub use role::{Role, Roles};
pub use samples::{SAMPLE_SOURCE, SamplePerson, Samples};
pub use store::{MoviePage, Movies, PageRequest};
