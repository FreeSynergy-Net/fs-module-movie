//! The shipped sample movies read, and what they promise: twenty movies, credits only by reference, every role in the table.
//!
//! Pattern: Data test - the files are the data, the loader the subject.

use std::collections::BTreeSet;

use fs_kernel_types::{BasicValue as _, PersonArt};
use fs_movie_module::{CreditKind, MovieCommands, MovieKind, Roles, Samples};

#[test]
fn twenty_movies_each_with_a_director_a_writer_and_actors() {
    let roles = Roles::standard();
    let samples = Samples::standard(&roles);
    assert_eq!(samples.movies.len(), 20);
    let ids: BTreeSet<_> = samples.movies.iter().map(|m| m.id().clone()).collect();
    assert_eq!(ids.len(), 20, "an id is used twice");
    for m in &samples.movies {
        for word in ["director", "writer"] {
            let role = roles.admit(word).unwrap();
            assert_eq!(m.credits_in(&role).count(), 1, "{}: {word}", m.id());
        }
        let actors = roles.admit("actor").unwrap();
        assert!(m.credits_in(&actors).count() >= 2, "{}", m.id());
    }
}

#[test]
fn every_credit_refers_to_a_listed_person_by_a_profile_reference() {
    let samples = Samples::standard(&Roles::standard());
    let known: Vec<_> = samples.people.iter().map(|p| p.person.clone()).collect();

    for m in &samples.movies {
        for c in m.credits() {
            assert!(known.contains(c.person()), "{}", m.id());
            assert_eq!(c.person().art, PersonArt::Profile);
        }
    }
}

#[test]
fn a_role_the_table_does_not_list_is_refused_and_the_table_is_data() {
    let roles = Roles::standard();
    assert!(roles.admit("producer").is_err());
    let more = Roles::from_toml(
        "[[role]]\nkey = \"producer\"\nstandard = \"https://schema.org/producer\"\n",
    )
    .unwrap();
    assert!(more.admit("producer").is_ok());
    assert!(
        Roles::from_toml(
            "[[role]]\nkey = \"a\"\nstandard = \"x\"\n[[role]]\nkey = \"a\"\nstandard = \"y\"\n"
        )
        .is_err()
    );
}

#[test]
fn the_kinds_extend_their_bases_and_the_commands_have_their_keys() {
    let movie = MovieKind::registry().unwrap();
    assert!(movie.get("Movie").is_some());
    let credit = CreditKind::registry().unwrap();
    assert!(credit.get("Credit").is_some());
    assert_eq!(
        MovieKind::parent(),
        fs_kernel_types::KindName::creative_work()
    );
    let commands = MovieCommands::new().unwrap();
    assert_eq!(commands.all().len(), 3);
}

#[test]
fn the_roles_map_to_schema_org_properties_and_the_set_has_its_source_id() {
    let roles = Roles::standard();
    let props: Vec<_> = roles.all().map(|r| r.property().to_owned()).collect();
    assert_eq!(props, ["director", "actor", "author"]);
    assert_eq!(
        Samples::standard(&roles).source,
        fs_movie_module::SAMPLE_SOURCE
    );
    assert_eq!(fs_movie_module::SAMPLE_SOURCE, "movie.sample");
}

#[test]
fn the_release_date_keeps_its_precision_and_nothing_is_made_up() {
    let samples = Samples::standard(&Roles::standard());
    let shown: Vec<String> = samples
        .movies
        .iter()
        .map(|m| m.released().to_string())
        .collect();
    assert!(
        shown.contains(&"1974-05-12".to_owned()),
        "a full day stays a day"
    );
    assert!(
        shown.contains(&"1981-09".to_owned()),
        "a month stays a month"
    );
    assert!(
        shown.iter().filter(|d| d.len() == 4).count() >= 10,
        "a year stays a year (no 1 January)"
    );
    assert!(shown.iter().all(|d| !d.ends_with("-01-01")));
}

#[test]
fn the_people_come_from_one_table_with_the_ids_of_the_person_directory_samples() {
    let samples = Samples::standard(&Roles::standard());
    assert_eq!(samples.people.len(), 24);
    for (i, p) in samples.people.iter().enumerate() {
        assert_eq!(
            p.person.id.canonical(),
            format!("urn:uuid:00000000-0000-7000-8000-{:012x}", 0x40 + i)
        );
    }
}
