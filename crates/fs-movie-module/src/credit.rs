//! A credit: one person in one role on one movie.
//!
//! Pattern: Value Object (a role entry, schema.org `Role`) - it holds a `PersonRef` (the identity of the person, in the person module)
//! and never the data of the person: not a name, not a contact. A person who has no account yet is a written-down contact: a
//! `PersonRef` of the art `Profile`, which the person module matches and attaches when the real account comes.

use fs_kernel_types::{Line, PersonRef};

use crate::Role;

/// A person in a role on a movie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credit {
    person: PersonRef,
    role: Role,
    character: Option<Line>,
}

impl Credit {
    /// A credit. `character` is the name of the part an actor plays (a text object), if the role has one.
    #[must_use]
    pub fn new(person: PersonRef, role: Role, character: Option<Line>) -> Self {
        Self {
            person,
            role,
            character,
        }
    }

    /// The person, by reference.
    #[must_use]
    pub fn person(&self) -> &PersonRef {
        &self.person
    }

    /// The role.
    #[must_use]
    pub fn role(&self) -> &Role {
        &self.role
    }

    /// The part played, if there is one.
    #[must_use]
    pub fn character(&self) -> Option<&Line> {
        self.character.as_ref()
    }
}
