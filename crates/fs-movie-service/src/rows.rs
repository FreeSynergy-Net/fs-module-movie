//! A movie as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the movie of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text, one `genre` value per genre and one value per credit in the field of its role (`director`, `actor`, `author`) in the order of the movie, and lists what
//! it offers on the record. A credit is shown as the role and the REFERENCE of the person (the person module resolves the name).

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_types::{BasicValue as _, Language, LanguageChain, Line};
use fs_movie_module::{Credit, Movie};

use crate::forms::COMMAND_OPEN;

/// The language the texts of a record are shown in until the connection says its reader's (a card: the reader's language chain).
const SHOWN_IN: &str = "en";

fn chain() -> LanguageChain {
    LanguageChain::new(vec![Language::parse(SHOWN_IN).expect("a language tag")])
}

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn shown(line: &Line) -> String {
    line.show(&chain())
        .value()
        .map(|t| t.canonical())
        .unwrap_or_default()
}

fn shell(movie: &Movie, mut values: Vec<Value>) -> RecordView {
    let mut view = RecordView::default();
    movie.id().as_str().clone_into(&mut view.id);
    let head = [
        value("name", &movie.title().shown(&chain()).unwrap_or_default()),
        value("datePublished", &movie.released().to_string()),
        value("duration", &movie.runtime().canonical()),
        value("description", &shown(movie.synopsis())),
    ];
    for (at, v) in head.into_iter().enumerate() {
        values.insert(at, v);
    }
    view.values = values;
    view.may = vec![COMMAND_OPEN.to_owned()];
    view
}

/// The line of a movie in the list: title, year and runtime.
#[must_use]
pub(crate) fn row(movie: &Movie) -> RecordView {
    shell(movie, Vec::new())
}

fn body(movie: &Movie) -> Vec<Value> {
    movie.genres().iter().map(|g| value("genre", g)).collect()
}

/// The movie as it stands in the list, with its genres.
#[must_use]
pub(crate) fn whole(movie: &Movie) -> RecordView {
    shell(movie, body(movie))
}

/// One credit: the reference of the person (its field is the schema.org property of the role), and the part played when there is one.
fn credit(credit: &Credit) -> String {
    let who = credit.person().id.canonical();
    match credit.character() {
        Some(part) => format!("{who} as {}", shown(part)),
        None => who,
    }
}

/// The movie with its credits resolved to references, one value per credit in the field of its role (`director`, `actor`, `author`); nothing more can be opened from it.
#[must_use]
pub(crate) fn opened(movie: &Movie) -> RecordView {
    let mut values = body(movie);
    values.extend(
        movie
            .credits()
            .iter()
            .map(|c| value(c.role().property(), &credit(c))),
    );
    let mut view = shell(movie, values);
    view.may.clear();
    view
}

/// The credits of a movie as rows of the form `credits`: the id is `<movie id>#<n>` (n counts the credits of the movie from 1), the
/// columns are the schema.org-like `person` (the REFERENCE of the person: the display name is the business of the module person and
/// is not asked here yet, a card), `roleName`, `characterName` (when the role has a part) and `movie` (its title).
#[must_use]
pub(crate) fn credit_rows(movie: &Movie) -> Vec<RecordView> {
    let title = movie.title().shown(&chain()).unwrap_or_default();
    movie
        .credits()
        .iter()
        .enumerate()
        .map(|(at, c)| {
            let mut view = RecordView::default();
            view.id = format!("{}#{}", movie.id().as_str(), at + 1);
            let mut values = vec![
                value("person", &c.person().id.canonical()),
                value("roleName", c.role().key()),
            ];
            if let Some(part) = c.character() {
                values.push(value("characterName", &shown(part)));
            }
            values.push(value("movie", &title));
            view.values = values;
            view
        })
        .collect()
}
