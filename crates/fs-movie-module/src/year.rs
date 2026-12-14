//! The year a movie was released.
//!
//! Pattern: Value Object - checked where it is made (parse, do not validate); never a bare number in a signature.

use std::fmt;

use crate::MovieProblem;

/// A release year of four digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseYear(u16);

impl ReleaseYear {
    /// The year as a number.
    ///
    /// # Errors
    /// [`MovieProblem::YearBad`] unless it has four digits (1000 to 9999).
    pub fn new(year: u16) -> Result<Self, MovieProblem> {
        if (1000..=9999).contains(&year) {
            Ok(Self(year))
        } else {
            Err(MovieProblem::YearBad)
        }
    }

    /// The year read from text.
    ///
    /// # Errors
    /// [`MovieProblem::YearBad`].
    pub fn parse(text: &str) -> Result<Self, MovieProblem> {
        text.trim()
            .parse::<u16>()
            .map_err(|_| MovieProblem::YearBad)
            .and_then(Self::new)
    }

    /// The year as a number.
    #[must_use]
    pub fn number(self) -> u16 {
        self.0
    }
}

impl fmt::Display for ReleaseYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
