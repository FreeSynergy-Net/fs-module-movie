//! Why the module refuses a call or a value.
//!
//! Pattern: Value Object (a closed set of refusals, each with what the caller needs to say it).

use std::fmt;

use fs_kernel_types::TypeProblem;

use crate::MovieId;

/// A call or a value the module does not take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MovieProblem {
    /// No movie has this id.
    NotFound(MovieId),
    /// A title is empty.
    TitleEmpty,
    /// A release date that is no `YYYY`, `YYYY-MM` or `YYYY-MM-DD` of a day that exists.
    DateBad,
    /// A role the table of roles does not list.
    RoleUnknown(String),
    /// A credit that refers to something that is not a person, a profile, a group or an organisation of this system.
    PersonRefBad,
    /// A value that is of the wrong form (a name, a reference, a duration).
    Type(TypeProblem),
    /// Data (the roles or the samples) that cannot be read; the text says where.
    Data(String),
    /// The store itself failed; nothing was changed.
    Unavailable(String),
}

impl From<TypeProblem> for MovieProblem {
    fn from(why: TypeProblem) -> Self {
        Self::Type(why)
    }
}

impl fmt::Display for MovieProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no movie {id}"),
            Self::TitleEmpty => f.write_str("the title is empty"),
            Self::DateBad => f.write_str("a release date is YYYY, YYYY-MM or YYYY-MM-DD"),
            Self::RoleUnknown(word) => write!(f, "no role \"{word}\" in the table of roles"),
            Self::PersonRefBad => f.write_str("a credit refers to a person by a valid reference"),
            Self::Type(why) => write!(f, "{why:?}"),
            Self::Data(why) => write!(f, "the data cannot be read: {why}"),
            Self::Unavailable(why) => write!(f, "the store failed: {why}"),
        }
    }
}

impl std::error::Error for MovieProblem {}
