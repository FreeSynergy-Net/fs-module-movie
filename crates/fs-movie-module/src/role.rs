//! The roles of a credit.
//!
//! Pattern: Registry (data) - the roles are a table that can grow (producer, composer ...), so each is a checked key made only by the
//! table `Roles`, which is read from `data/roles.toml`; no `match` over roles anywhere.

use std::fmt;

use serde::Deserialize;

use crate::MovieProblem;
use crate::words::unreadable;

const STANDARD: &str = include_str!("../data/roles.toml");

/// A role of the table: `director`, `actor`, `writer` ...
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Role {
    key: String,
    standard: String,
}

impl Role {
    /// The role as its key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The schema.org property the role maps to (`director`, `actor`, `author`): the last word of its standard, and the name of the
    /// field a form shows its credits in.
    #[must_use]
    pub fn property(&self) -> &str {
        self.standard.rsplit('/').next().unwrap_or(&self.standard)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.key)
    }
}

#[derive(Deserialize)]
struct Raw {
    role: Vec<RawRole>,
}

#[derive(Deserialize)]
struct RawRole {
    key: String,
    standard: String,
}

/// The table of roles: the only maker of a [`Role`].
#[derive(Clone, Debug)]
pub struct Roles {
    listed: Vec<Role>,
}

impl Roles {
    /// The roles that ship as data with the module.
    ///
    /// # Panics
    /// Never: the shipped file is read by the tests.
    #[must_use]
    pub fn standard() -> Self {
        Self::from_toml(STANDARD).expect("the shipped roles read")
    }

    /// Roles from TOML text.
    ///
    /// # Errors
    /// [`MovieProblem::Data`] for text that is no table of roles, an empty or doubled key.
    pub fn from_toml(text: &str) -> Result<Self, MovieProblem> {
        let raw: Raw = toml::from_str(text).map_err(|e| unreadable("roles", e))?;
        let mut listed: Vec<Role> = Vec::new();
        for r in raw.role {
            let key = r.key.trim();
            if key.is_empty() || key.contains(char::is_whitespace) {
                return Err(unreadable("roles", "a key is empty or has blanks"));
            }
            if listed.iter().any(|known| known.key() == key) {
                return Err(unreadable(
                    "roles",
                    format!("the role {key} is listed twice"),
                ));
            }
            listed.push(Role {
                key: key.to_owned(),
                standard: r.standard,
            });
        }
        Ok(Self { listed })
    }

    /// The role a word names.
    ///
    /// # Errors
    /// [`MovieProblem::RoleUnknown`] for a word the table does not list.
    pub fn admit(&self, word: &str) -> Result<Role, MovieProblem> {
        self.listed
            .iter()
            .find(|role| role.key() == word)
            .cloned()
            .ok_or_else(|| MovieProblem::RoleUnknown(word.to_owned()))
    }

    /// Every role, in the order of the table.
    pub fn all(&self) -> impl Iterator<Item = &Role> {
        self.listed.iter()
    }
}
