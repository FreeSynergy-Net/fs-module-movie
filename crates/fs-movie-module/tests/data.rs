//! The data of the module reads, and what is written once is written once.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_movie_module::CATALOG).expect("the catalog is JSON")
}

fn table(text: &str) -> toml::Table {
    text.parse().expect("TOML")
}

fn keys(text: &str, list: &str) -> Vec<String> {
    table(text)[list]
        .as_array()
        .expect("a list")
        .iter()
        .map(|r| r["key"].as_str().expect("key").to_owned())
        .collect()
}

fn field<'a>(kind: &'a Value, name: &str) -> &'a Value {
    kind["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"] == name)
        .expect("the field")
}

#[test]
fn the_catalog_names_the_module_the_kind_and_its_owned_part() {
    let c = catalog();
    assert_eq!(c["module"], "movie");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(kinds, ["movies", "movie-credits"]);
}

#[test]
fn the_part_has_no_write_words_of_its_own_and_the_movie_writes_it() {
    let c = catalog();
    let kinds = c["kinds"].as_array().expect("kinds");
    assert!(kinds[1]["sets"].as_array().is_none_or(Vec::is_empty));
    assert_ne!(
        field(&kinds[0], "credits")["read_only"],
        true,
        "movie.update writes the credits"
    );
}

#[test]
fn the_roles_of_the_credit_are_the_roles_of_the_table_and_nothing_else() {
    let c = catalog();
    let choices: Vec<String> = field(&c["kinds"][1], "role")["choices"]
        .as_array()
        .expect("choices")
        .iter()
        .map(|v| {
            v.as_str().map_or_else(
                || v["value"].as_str().expect("value").to_owned(),
                str::to_owned,
            )
        })
        .collect();
    assert_eq!(choices, keys(fs_movie_module::ROLES, "role"));
}

#[test]
fn the_samples_read_and_every_credit_names_a_known_person_and_role() {
    let people = keys(fs_movie_module::SAMPLE_PEOPLE, "person");
    let roles = keys(fs_movie_module::ROLES, "role");
    let samples = table(fs_movie_module::SAMPLES);
    let movies = samples["movie"].as_array().expect("movies");
    assert_eq!(movies.len(), 20);
    for m in movies {
        for credit in m["credits"].as_array().expect("credits") {
            assert!(people.contains(&credit["person"].as_str().expect("person").to_owned()));
            assert!(roles.contains(&credit["role"].as_str().expect("role").to_owned()));
        }
    }
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("catalog/commands.json");
    assert_eq!(fs_movie_module::CATALOG, generated);
}
