//! `fs-movie-service`: the module movie as a service (one process per person) over fs-rpc. It serves the form source of the module
//! `movie` as `Guarded<MovieCore<R>>` (rights: the owner only): the forms `rows@1.0.0` (the list) and `single-record@1.2.0` (one
//! movie, with its credits resolved to references on request) and the commands `movie.list`, `movie.get` and `movie.open`.
//! The movies are the port `Movies`, here the memory store `MemoryMovies` seeded with the sample movies (the store over the object
//! model is a card in CHECKLIST.md).
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). First slice: nothing is created, edited or deleted.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod credits;
mod errors;
mod forms;
mod limits;
mod rows;
mod scope;
mod service;
mod start;

pub use catalog::{COMMANDS, FORMS};
pub use compose::{build, build_over};
pub use core::MovieCore;
pub use forms::{
    COMMAND_GET, COMMAND_LIST, COMMAND_OPEN, FORM_CREDITS, FORM_RECORD, FORM_ROWS, LEVEL, PROGRAM,
    PROVIDER,
};
pub use limits::{Limits, PageSize};
pub use service::MovieService;
pub use start::MovieModule;
