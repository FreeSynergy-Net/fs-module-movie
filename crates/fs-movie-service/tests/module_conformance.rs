//! The movie service through the conformance suite of the module contract (`fs-kernel-module`): every module keeps the same rows.
//!
//! Pattern: Conformance suite (Template Method) - the suite fixes the rules, this fixture only says which forms, commands and valid
//! calls the module has (read from the same catalog files the service ships). Level 1 module, read only: the rows that need a second
//! connection, a change or a time field are reported as skipped, never as passed, and the test pins the failures at none.
#![cfg(unix)]

mod common;

use common::{me, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_module::conformance::run_conformance;
use fs_kernel_module::{
    CommandKind, DeclaredCommand, DeclaredForm, FormSourceFixture, Sample, read_commands,
};
use fs_movie_service::{COMMANDS, PROVIDER};
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

struct Fx {
    client: form_source::Client,
}

impl FormSourceFixture for Fx {
    fn client(&self) -> form_source::Client {
        self.client.clone()
    }

    fn provider(&self) -> Option<&str> {
        Some(PROVIDER)
    }

    fn forms(&self) -> Vec<DeclaredForm> {
        let mut rows = DeclaredForm::new(
            "rows@1.0.0",
            ["name", "description", "datePublished", "duration"],
        );
        "all".clone_into(&mut rows.scope);
        let mut record = DeclaredForm::new(
            "single-record@1.2.0",
            [
                "name",
                "description",
                "datePublished",
                "duration",
                "genre",
                "director",
                "author",
                "actor",
            ],
        );
        "movie-glass-orchard@credits".clone_into(&mut record.scope);
        let mut credits = DeclaredForm::new(
            "rows@1.0.0",
            ["person", "roleName", "characterName", "movie"],
        );
        "credits:movie-glass-orchard".clone_into(&mut credits.scope);
        vec![rows, record, credits]
    }

    fn commands(&self) -> Vec<DeclaredCommand> {
        read_commands(COMMANDS, |key| match key {
            "movie.list" => CommandKind::Set,
            _ => CommandKind::Record,
        })
        .unwrap()
    }

    fn samples(&self) -> Vec<Sample> {
        // `movie.list` is not run as a sample: the suite expects a command to make a record of its own and to make two ids when it is
        // called twice, which is true of a change and not of a read of a page (its cursor is a position, not a record). The scenario
        // tests of the service run it.

        let mut get = Sample::new("movie.get", "movie-glass-orchard");
        get.makes_record = true;
        let mut open = Sample::new("movie.open", "movie-glass-orchard");
        open.makes_record = true;
        vec![get, open]
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_movie_service_passes_the_rows_of_the_module_contract() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let report = run_conformance(&Fx { client: c.client }).await;
            assert!(
                report.failures().is_empty(),
                "failed: {:#?}",
                report.failures()
            );
            assert!(report.checked() > 0);
            eprintln!(
                "conformance: {} checked, {} skipped, {} unverifiable",
                report.checked(),
                report.skipped().len(),
                report.unverifiable().len()
            );
        })
        .await;
}
