//! The sample movies, read from data.
//!
//! Pattern: Factory (from import data) - `data/samples.toml` is TOML; the loader turns each entry into a checked `Movie`. The people
//! are fictional and are listed once, in `data/people.toml` (key -> number of the sample entry in the person directory): a credit names
//! a person by the key, and the loader turns the key into a `PersonRef` (art `Profile`, a written-down contact until it is matched to a
//! real account). This table is the ONLY place the samples take a person id from. The names are display data that moves to the sample
//! set of the person directory; the movies never hold them. No movie text is in code.

use std::collections::BTreeMap;

use fs_kernel_types::{
    BasicValue as _, Duration, Keywords, Language, Line, PersonArt, PersonRef, Reference, Text,
};
use serde::Deserialize;

use crate::words::unreadable;
use crate::{Credit, Movie, MovieId, MovieProblem, MovieTitle, ReleaseDate, Roles};

/// The fixed source id of the shipped set: programs point to it and ship no copy.
pub const SAMPLE_SOURCE: &str = "movie.sample";

const STANDARD: &str = include_str!("../data/samples.toml");
const PEOPLE: &str = include_str!("../data/people.toml");

type Words = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Raw {
    source: String,
    movie: Vec<RawMovie>,
}

#[derive(Deserialize)]
struct RawPeople {
    person: Vec<RawPerson>,
}

#[derive(Deserialize)]
struct RawPerson {
    key: String,
    n: u64,
    name: String,
}

#[derive(Deserialize)]
struct RawMovie {
    id: String,
    name: Words,
    #[serde(rename = "datePublished")]
    date_published: String,
    duration: String,
    genre: String,
    description: Words,
    credits: Vec<RawCredit>,
}

#[derive(Deserialize)]
struct RawCredit {
    role: String,
    person: String,
    character: Option<Words>,
}

/// A fictional person of the samples: the reference the credits hold and the name the module person gets as sample data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SamplePerson {
    /// The reference the credits hold.
    pub person: PersonRef,
    /// The display name, for the sample data of the module person only.
    pub name: String,
}

/// The reference of the sample person number `n`, in the form of the sample set of the person directory.
fn sample_ref(n: u64) -> Result<PersonRef, MovieProblem> {
    Ok(PersonRef {
        id: Reference::parse(&format!("urn:uuid:00000000-0000-7000-8000-{n:012x}"))?,
        art: PersonArt::Profile,
        abzug: None,
    })
}

/// The sample movies and the fictional people they refer to.
#[derive(Clone, Debug)]
pub struct Samples {
    /// The source id of the set (`movie.sample` for the shipped one).
    pub source: String,
    /// The movies, in the order of the file.
    pub movies: Vec<Movie>,
    /// The people of the credits, in the order of the file.
    pub people: Vec<SamplePerson>,
}

fn line_of(words: &Words) -> Result<Line, MovieProblem> {
    let mut line = Line::default();
    for (language, text) in words {
        line.set(Some(Language::parse(language)?), Text::parse(text)?);
    }
    Ok(line)
}

fn movie_of(
    raw: &RawMovie,
    people: &BTreeMap<&str, PersonRef>,
    roles: &Roles,
) -> Result<Movie, MovieProblem> {
    let credits = raw
        .credits
        .iter()
        .map(|c| {
            let person = people
                .get(c.person.as_str())
                .ok_or_else(|| unreadable("samples", format!("no person {}", c.person)))?;
            Ok(Credit::new(
                person.clone(),
                roles.admit(&c.role)?,
                c.character.as_ref().map(line_of).transpose()?,
            ))
        })
        .collect::<Result<Vec<_>, MovieProblem>>()?;
    Ok(Movie::kept(
        MovieId::read(&raw.id),
        MovieTitle::new(line_of(&raw.name)?)?,
        ReleaseDate::parse(&raw.date_published)?,
        Duration::parse(&raw.duration)?,
        Keywords::parse(&raw.genre)?,
        line_of(&raw.description)?,
        credits,
    ))
}

impl Samples {
    /// The samples that ship as data with the module.
    ///
    /// # Panics
    /// Never: the shipped file is read by the tests.
    #[must_use]
    pub fn standard(roles: &Roles) -> Self {
        Self::from_toml(STANDARD, roles).expect("the shipped samples read")
    }

    /// Samples from TOML text.
    ///
    /// # Errors
    /// [`MovieProblem::Data`] for text that is no list of movies, or the problem of the first entry that is no movie.
    pub fn from_toml(text: &str, roles: &Roles) -> Result<Self, MovieProblem> {
        let raw: Raw = toml::from_str(text).map_err(|e| unreadable("samples", e))?;
        let table: RawPeople = toml::from_str(PEOPLE).map_err(|e| unreadable("people", e))?;
        let mut by_key = BTreeMap::new();
        let mut people = Vec::new();
        for p in &table.person {
            let person = sample_ref(p.n)?;
            if by_key.insert(p.key.as_str(), person.clone()).is_some() {
                return Err(unreadable("samples", format!("person {} twice", p.key)));
            }
            people.push(SamplePerson {
                person,
                name: p.name.clone(),
            });
        }
        let movies = raw
            .movie
            .iter()
            .map(|m| movie_of(m, &by_key, roles))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            source: raw.source,
            movies,
            people,
        })
    }
}
