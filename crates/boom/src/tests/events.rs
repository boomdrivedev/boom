//! boom's store schema and its events (ledger-events): the Rust that weir
//! writes from `schema/`, and each event's examples read through it.

use std::path::{Path, PathBuf};

use boom::events::v1;
use livestore_schema::Event;
use serde_json::Value;
use weir_schema::{check, Difference, Form, Outputs};

fn schema() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema")
}

fn events() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/events")
}

/// The Rust in the tree is what `weir schema gen schema --rust
/// crates/boom/src/events` writes, at the revision of weir that boom's
/// workspace names (ledger-events, "The Rust held to the schema").
#[test]
fn the_generated_rust_is_what_weir_writes() {
    let events = events();
    let differences = check(
        &schema(),
        &Outputs {
            form: Form::Store,
            rust: Some(&events),
            typescript: None,
        },
    )
    .unwrap_or_else(|failure| panic!("weir could not check the schema: {failure}"));
    assert!(
        differences.is_empty(),
        "the Rust in the tree is not what `weir schema gen schema --rust crates/boom/src/events` writes:\n{}",
        differences
            .iter()
            .map(Difference::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// An event's file of version 1, read as JSON.
fn file(event: &str) -> Value {
    let path = schema().join(format!("v1/{event}.schema.json"));
    serde_json::from_slice(&std::fs::read(&path).unwrap())
        .unwrap_or_else(|error| panic!("{} is no JSON: {error}", path.display()))
}

/// The examples of `event`'s file, each read through `T` and written back
/// as it was.
fn reads_and_writes_back<T: Event>(event: &str) -> Vec<Value> {
    let examples = file(event)["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(!examples.is_empty(), "{event} gives no example");
    for example in &examples {
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("{} refuses {example}: {error}", T::NAME));
        assert_eq!(
            &serde_json::to_value(&read).unwrap(),
            example,
            "{}",
            T::NAME
        );
    }
    examples
}

/// Each event of version 1 is one of an act, each of its examples reads
/// through its Rust and writes back as it was, and each names the
/// permission `boomdrive.host.report` (ledger-events, "The schema read by
/// weir").
#[test]
fn each_example_reads_and_writes_back() {
    let mut files: Vec<String> = std::fs::read_dir(schema().join("v1"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_owned))
        .filter(|name| name != "shared")
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "Accepted",
            "Appended",
            "Approved",
            "Noted",
            "Proposed",
            "Recorded",
            "Registered",
            "Rejected",
            "RepositorySet",
            "Withdrawn"
        ]
    );
    for event in &files {
        assert_eq!(
            file(event)["x-permission"],
            "boomdrive.host.report",
            "{event}"
        );
    }
    reads_and_writes_back::<v1::Accepted>("Accepted");
    reads_and_writes_back::<v1::Appended>("Appended");
    reads_and_writes_back::<v1::Approved>("Approved");
    reads_and_writes_back::<v1::Noted>("Noted");
    reads_and_writes_back::<v1::Proposed>("Proposed");
    reads_and_writes_back::<v1::Recorded>("Recorded");
    reads_and_writes_back::<v1::Registered>("Registered");
    reads_and_writes_back::<v1::Rejected>("Rejected");
    reads_and_writes_back::<v1::RepositorySet>("RepositorySet");
    reads_and_writes_back::<v1::Withdrawn>("Withdrawn");
}
