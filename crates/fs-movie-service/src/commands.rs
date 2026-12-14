//! The three commands of the module: `movie.list`, `movie.get`, `movie.open`.
//!
//! Pattern: Command (one method per command over the port `Movies`) - the text values of the wire checked into the values of the
//! module once, a failure of the port as a `Refusal`. The actor is the connection, never an argument; whether the caller may is asked
//! by `Guarded` (the rules of the owner) before `apply`. None of them changes anything.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};
use fs_movie_module::{Movies, PageRequest};

use crate::args::{ID_ARGS, LIST_ARGS, bad, collect, target};
use crate::core::MovieCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::scope::MovieScope;

fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

impl<R: Movies + 'static> MovieCore<R> {
    pub(crate) async fn list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
            return Err(bad(&c.command, "is about the set: `record` must be empty"));
        }
        let skip = match got
            .get("cursor")
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
        {
            None => 0,
            Some(c) => c
                .parse::<usize>()
                .map_err(|_| bad("cursor", "is the cursor of a page before"))?,
        };
        let asked = match got.get("limit").map(|l| l.trim()).filter(|l| !l.is_empty()) {
            None => 0,
            Some(l) => l.parse::<u32>().map_err(|_| bad("limit", "is a number"))?,
        };
        let page = self
            .movies
            .list(PageRequest {
                skip,
                take: self.limits.page.of(asked),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + page.items.len();
        let more = next < page.total;
        Ok(done(
            &if more {
                next.to_string()
            } else {
                String::new()
            },
            &format!(
                "movie-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &ID_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = self.movies.get(&id).await.map_err(|e| refusal_of(&e))?;
        Ok(done(found.id().as_str(), "movie-found"))
    }

    /// Looks the movie up; the answer names the view with its credits (`<id>@credits`), which the form `single-record` opens.
    pub(crate) async fn open(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &ID_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = self.movies.get(&id).await.map_err(|e| refusal_of(&e))?;
        Ok(done(&MovieScope::with_credits(found.id()), "movie-opened"))
    }
}
