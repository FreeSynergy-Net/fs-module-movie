//! The rows of the form `rows` for the scopes `credits` and `credits:<movie id>`.
//!
//! Pattern: Adapter (Projection) - the credits of the movies of the port as the rows of the kind `Credit`; the cursor counts credits.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Page, PageQuery, Refusal};
use fs_movie_module::{Movies, PageRequest};

use crate::core::MovieCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::rows::credit_rows;
use crate::scope::RowsScope;

impl<R: Movies + 'static> MovieCore<R> {
    /// The credits of one movie (scope `credits:<id>`) or of all movies (scope `credits`), paged by the cursor over the credits.
    pub(crate) async fn credits_page(
        &self,
        scope: &RowsScope,
        q: &PageQuery,
    ) -> Result<Page, Refusal> {
        let skip = match q.cursor.trim() {
            "" => 0,
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            })?,
        };
        let mut all = Vec::new();
        if let RowsScope::CreditsOf(id) = scope {
            let movie = self.movies.get(id).await.map_err(|e| refusal_of(&e))?;
            all = credit_rows(&movie);
        } else {
            // The port pages by movies; the credits of every movie are gathered page by page (the samples are few).
            let mut from = 0;
            loop {
                let got = self
                    .movies
                    .list(PageRequest {
                        skip: from,
                        take: self.limits.page.of(u32::MAX),
                    })
                    .await
                    .map_err(|e| refusal_of(&e))?;
                if got.items.is_empty() {
                    break;
                }
                from += got.items.len();
                all.extend(got.items.iter().flat_map(credit_rows));
                if from >= got.total {
                    break;
                }
            }
        }
        let total = all.len();
        let take = self.limits.page.of(q.limit);
        let mut page = Page::default();
        page.records = all.into_iter().skip(skip).take(take).collect();
        page.total = Some(total as u64);
        let next = skip + page.records.len();
        if next < total {
            page.next = next.to_string();
        }
        Ok(page)
    }
}
