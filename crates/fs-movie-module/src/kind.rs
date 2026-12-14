//! The kinds `Movie` and `Credit` as descriptions of fs-kernel-types.
//!
//! Pattern: Builder (a `KindSheet` resolved against the published base kinds) - `Movie` extends `CreativeWork` (so it has its name,
//! description, date of publication, language and licence) and adds only what a movie is: its duration and genres (the release year is the `datePublished` of `CreativeWork`).
//! `Credit` extends `Object` and adds the person (a reference, never a copy of person data), the role and the name of the character.

use fs_kernel_types::{
    BaseKinds, BasicType, CheckedName as _, DescriptionProblem, FieldDescription, KindName,
    KindSheet, TypeDescription, TypeRegistry,
};

/// The standard the kind `Movie` is mapped to (schema.org `Movie`).
pub const MOVIE_STANDARD: &str = "https://schema.org/Movie";
/// The standard the kind `Credit` is mapped to (schema.org `Role`: a person in a role, with the role name).
pub const CREDIT_STANDARD: &str = "https://schema.org/Role";

/// The kind `Movie`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MovieKind;

impl MovieKind {
    /// The name of the kind.
    ///
    /// # Panics
    /// Never: `Movie` is a valid kind name.
    #[must_use]
    pub fn name() -> KindName {
        KindName::parse("Movie").expect("`Movie` is a valid kind name")
    }

    /// The kind it extends.
    #[must_use]
    pub fn parent() -> KindName {
        KindName::creative_work()
    }

    /// The sheet: the own fields only, with the parent named.
    ///
    /// # Errors
    /// What the description refuses (never for this sheet).
    pub fn sheet() -> Result<KindSheet, DescriptionProblem> {
        let own = TypeDescription::new("Movie", "movie", MOVIE_STANDARD, "movie")
            .field(FieldDescription::new("copyrightYear", BasicType::Whole).label("movie.year"))
            .field(FieldDescription::new("duration", BasicType::Duration).label("movie.duration"))
            .field(FieldDescription::new("genre", BasicType::Keywords).label("movie.genre"));
        Ok(KindSheet::new(own)?.extends(Self::parent()))
    }

    /// The kind resolved against the base kinds (fields of `Object` and `CreativeWork` first, then its own).
    ///
    /// # Errors
    /// What the resolving refuses (never for this sheet).
    pub fn registry() -> Result<TypeRegistry, DescriptionProblem> {
        let mut registry = TypeRegistry::new();
        registry.resolve(vec![Self::sheet()?], &BaseKinds)?;
        Ok(registry)
    }
}

/// The kind `Credit`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CreditKind;

impl CreditKind {
    /// The name of the kind.
    ///
    /// # Panics
    /// Never: `Credit` is a valid kind name.
    #[must_use]
    pub fn name() -> KindName {
        KindName::parse("Credit").expect("`Credit` is a valid kind name")
    }

    /// The sheet: the own fields only, with the parent `Object` named.
    ///
    /// # Errors
    /// What the description refuses (never for this sheet).
    pub fn sheet() -> Result<KindSheet, DescriptionProblem> {
        let own = TypeDescription::new("Credit", "movie", CREDIT_STANDARD, "movie.credit")
            .field(
                FieldDescription::new("person", BasicType::Reference)
                    .required()
                    .target("Profile")
                    .label("movie.person"),
            )
            .field(
                FieldDescription::new("roleName", BasicType::Key)
                    .required()
                    .label("movie.role-name"),
            )
            .field(
                FieldDescription::new("characterName", BasicType::Text)
                    .label("movie.character-name"),
            );
        Ok(KindSheet::new(own)?.extends(KindName::object()))
    }

    /// The kind resolved against the base kinds.
    ///
    /// # Errors
    /// What the resolving refuses (never for this sheet).
    pub fn registry() -> Result<TypeRegistry, DescriptionProblem> {
        let mut registry = TypeRegistry::new();
        registry.resolve(vec![Self::sheet()?], &BaseKinds)?;
        Ok(registry)
    }
}
