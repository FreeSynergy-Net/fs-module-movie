//! The movie service end to end: list, open with credits, refusals, a bot at the door.
//!
//! Pattern: Scenario test - a real `Guarded<MovieCore>` over the memory store with the sample movies, called over the socket like a
//! frontend.
#![cfg(unix)]

mod common;

use common::{all, field, invoke, me, page_with, serve, stranger};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";
const CREDITS: &str = "rows@1.0.0";
const ORCHARD: &str = "movie-glass-orchard";

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn the_twenty_sample_movies_are_listed_and_one_opens_without_credits() {
    connected!(s, {
        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.total, Some(20));
        assert_eq!(list.may.len(), 0);
        let row = &list.rows[0];
        assert_eq!(row.0, ORCHARD);
        assert_eq!(field(row, "name"), "The Glass Orchard");
        assert_eq!(field(row, "datePublished"), "1974-05-12");
        assert_eq!(field(row, "duration"), "PT1H52M");
        assert_eq!(row.1, ["movie.open"]);

        let plain = page_with(s, RECORD, ORCHARD, "", 0).await.unwrap();
        let movie = &plain.rows[0];
        assert_eq!(all(movie, "genre"), ["drama", "mystery"]);
        assert!(field(movie, "description").starts_with("A caretaker"));
        assert_eq!(all(movie, "director").len(), 0);
        assert_eq!(all(movie, "actor").len(), 0);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn opening_a_movie_resolves_its_credits_to_references_and_never_to_names() {
    connected!(s, {
        let said = invoke(s, "movie.open", ORCHARD, &[]).await;
        assert!(!said.failed, "{said:?}");
        assert_eq!(
            (said.text.as_str(), said.record.as_str()),
            ("movie-opened", "movie-glass-orchard@credits")
        );
        let view = page_with(s, RECORD, &said.record, "", 0).await.unwrap();
        let movie = &view.rows[0];
        assert_eq!(movie.1.len(), 0);
        assert_eq!(
            all(movie, "director"),
            ["urn:uuid:00000000-0000-7000-8000-000000000040"]
        );
        assert_eq!(
            all(movie, "author"),
            ["urn:uuid:00000000-0000-7000-8000-000000000041"]
        );
        assert_eq!(
            all(movie, "actor"),
            [
                "urn:uuid:00000000-0000-7000-8000-000000000042 as Mara",
                "urn:uuid:00000000-0000-7000-8000-000000000043 as The Warden",
            ]
        );
        for line in all(movie, "actor") {
            assert!(
                !line.contains("Clara") && !line.contains("Oyelaran"),
                "{line}"
            );
        }
    });
}

#[tokio::test(flavor = "current_thread")]
async fn unknown_movies_scopes_and_commands_are_refused() {
    connected!(s, {
        let none = invoke(s, "movie.open", "movie-nobody-filmed", &[]).await;
        assert!(none.failed);
        assert_eq!(none.kind, "form-source-unknown-record");
        assert!(
            page_with(s, RECORD, "movie-nobody-filmed", "", 0)
                .await
                .is_err()
        );
        assert!(
            page_with(s, RECORD, "movie-glass-orchard@cast", "", 0)
                .await
                .is_err()
        );
        let unknown = invoke(s, "movie.create", "", &[("name", "X")]).await;
        assert!(unknown.failed);
        let extra = invoke(s, "movie.get", ORCHARD, &[("servings", "2")]).await;
        assert!(extra.failed);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        let first = page_with(s, ROWS, "all", "", 8).await.unwrap();
        assert_eq!(first.rows.len(), 8);
        assert_eq!(first.next, "8");
        let last = page_with(s, ROWS, "all", "16", 8).await.unwrap();
        assert_eq!(last.rows.len(), 4);
        assert_eq!(last.next, "");
        let count = invoke(s, "movie.list", "", &[("limit", "8")]).await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("movie-list:8:more", "8")
        );
        let got = invoke(s, "movie.get", "", &[("id", ORCHARD)]).await;
        assert_eq!(
            (got.text.as_str(), got.record.as_str()),
            ("movie-found", ORCHARD)
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_is_refused_at_the_door_and_another_person_is_refused_by_the_rules() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "movie.open", ORCHARD, &[]).await;
            assert!(
                said.failed && said.kind == "form-source-forbidden",
                "{said:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), stranger(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let said = invoke(&c.client, "movie.open", ORCHARD, &[]).await;
            assert!(said.failed, "{said:?}");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_credits_are_rows_of_their_own_form_for_one_movie_or_all() {
    connected!(s, {
        let one = page_with(s, CREDITS, "credits:movie-glass-orchard", "", 0)
            .await
            .unwrap();
        assert_eq!(one.rows.len(), 4);
        let first = &one.rows[0];
        assert_eq!(first.0, "movie-glass-orchard#1");
        assert_eq!(
            field(first, "person"),
            "urn:uuid:00000000-0000-7000-8000-000000000040"
        );
        assert_eq!(field(first, "roleName"), "director");
        assert_eq!(field(first, "movie"), "The Glass Orchard");
        assert_eq!(
            one.rows[2]
                .2
                .iter()
                .filter(|(p, _)| p == "characterName")
                .count(),
            1
        );
        let every = page_with(s, CREDITS, "credits", "", 10).await.unwrap();
        assert_eq!(every.rows.len(), 10);
        assert_eq!(every.next, "10");
        let rest = page_with(s, CREDITS, "credits", &every.next, 500)
            .await
            .unwrap();
        assert!(rest.rows.len() >= 70, "{}", rest.rows.len());
        assert_eq!(rest.next, "");
        assert!(
            page_with(s, CREDITS, "credits:movie-nobody-filmed", "", 0)
                .await
                .is_err()
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_release_date_is_shown_as_exactly_as_it_is_known() {
    connected!(s, {
        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        let dates: Vec<&str> = list
            .rows
            .iter()
            .map(|r| field(r, "datePublished"))
            .collect();
        assert_eq!(dates[0], "1974-05-12");
        assert!(dates.iter().any(|d| d.len() == 4), "a year stays a year");
        assert!(dates.iter().any(|d| d.len() == 7), "a month stays a month");
    });
}
