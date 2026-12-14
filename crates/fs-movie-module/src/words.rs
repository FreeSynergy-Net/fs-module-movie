//! A data file that does not read, as the problem of the module.
//!
//! Pattern: Adapter - one place that words the refusal of the TOML reader.

use crate::MovieProblem;

/// A data file that does not read, as the problem of the module.
pub(crate) fn unreadable(what: &str, why: impl std::fmt::Display) -> MovieProblem {
    MovieProblem::Data(format!("{what}: {why}"))
}
