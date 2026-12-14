//! What the movie module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! owner and ports). The wait for the person "me" is the shell's (`serve_late`), not the module's.

#![allow(clippy::unused_async_trait_impl)] // the trait is async, building the memory store has nothing to await

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_movie_module::MemoryMovies;
use fs_rpc::{ServerIdentity, Start};

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::MovieService;

/// The movie module as a service. It has no sample of its own (the sample movies are data of the module) and never starts without
/// its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieModule;

impl ModuleService for MovieModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module movie (forms rows, single-record; commands movie.list, movie.get, movie.open); the actor is the connection.",
        )
    }
}

impl DoorStart for MovieModule {
    type Doors = MovieService<MemoryMovies>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start)
    }
}
