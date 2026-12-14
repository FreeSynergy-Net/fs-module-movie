//! The id and the title of a movie.
//!
//! Pattern: Value Object - each is checked where it is made (parse, do not validate) and never handed out as a bare text. The title is
//! a text object (all languages inside), never one string.

use std::fmt;

use fs_kernel_types::{BasicValue, Language, LanguageChain, Line, Text};

use crate::MovieProblem;

/// The identity of a movie: a text the store (or the sample data) made, never chosen by a caller of the module.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MovieId(String);

impl MovieId {
    /// An id read from outside (a command argument, the sample data); whether a movie of that id exists is the store's answer.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MovieId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The title of a movie: a text in one or more languages, never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieTitle(Line);

impl MovieTitle {
    /// The title given as a text object.
    ///
    /// # Errors
    /// [`MovieProblem::TitleEmpty`] when the text object holds no language.
    pub fn new(line: Line) -> Result<Self, MovieProblem> {
        if line.is_empty() {
            return Err(MovieProblem::TitleEmpty);
        }
        Ok(Self(line))
    }

    /// A title in one language.
    ///
    /// # Errors
    /// [`MovieProblem::TitleEmpty`], or what the language tag or the text refuse.
    pub fn in_language(language: &str, text: &str) -> Result<Self, MovieProblem> {
        let mut line = Line::default();
        line.set(Some(Language::parse(language)?), Text::parse(text)?);
        Self::new(line)
    }

    /// The text object.
    #[must_use]
    pub fn line(&self) -> &Line {
        &self.0
    }

    /// The title for a reader whose languages are `chain` (the nearest one the title has, else any).
    #[must_use]
    pub fn shown(&self, chain: &LanguageChain) -> Option<String> {
        self.0.show(chain).value().map(|text| text.canonical())
    }
}
