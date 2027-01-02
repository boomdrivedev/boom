//! boom's store schema, `stores/boom/` of the pinned set, and its events:
//! the Rust that weir writes from it, and each event's examples read
//! through it.

use std::path::{Path, PathBuf};

use boom::entry::{Act, Entry};
use boom::events::{v1, v2, v3, v5, v6, v7, v8};
use livestore_schema::Event;
use serde_json::{json, Value};
use weir_schema::{check, Difference, Form, Outputs};

use super::published;

fn events() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../judge/src/events")
}

/// The Rust in the tree is what `weir schema gen
/// "$BOOM_PUBLISHED_SCHEMAS/stores/boom" --rust crates/judge/src/events`
/// writes, at the revision of weir that boom's workspace names
/// (each-stores-events-have-one-schema-and-one-generator).
#[test]
fn the_generated_rust_is_what_weir_writes() {
    let events = events();
    let differences = check(
        &published::store(),
        &Outputs {
            form: Form::Store,
            rust: Some(&events),
            typescript: None,
        },
    )
    .unwrap_or_else(|failure| panic!("weir could not check the schema: {failure}"));
    assert!(
        differences.is_empty(),
        "the Rust in the tree is not what `weir schema gen \"$BOOM_PUBLISHED_SCHEMAS/stores/boom\" --rust crates/judge/src/events` writes:\n{}",
        differences
            .iter()
            .map(Difference::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The check of the Rust finds Rust that weir did not write: a copy of
/// the events' Rust with one line changed differs from what weir writes.
#[test]
fn rust_that_weir_did_not_write_is_found() {
    let copy = tempfile::tempdir().unwrap();
    for entry in std::fs::read_dir(events()).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(&path, copy.path().join(path.file_name().unwrap())).unwrap();
    }
    let v1 = copy.path().join("v1.rs");
    let rust = std::fs::read_to_string(&v1).unwrap();
    std::fs::write(&v1, format!("{rust}\npub struct Edited;\n")).unwrap();
    let differences = check(
        &published::store(),
        &Outputs {
            form: Form::Store,
            rust: Some(copy.path()),
            typescript: None,
        },
    )
    .unwrap_or_else(|failure| panic!("weir could not check the schema: {failure}"));
    assert!(!differences.is_empty(), "the edit was not found");
}

/// The version and the name of the event `v<N>.<Name>`: `("v2", "KeyAdded")`
/// for `v2.KeyAdded`.
fn version_and_name(event: &str) -> (&str, &str) {
    event
        .split_once('.')
        .unwrap_or_else(|| panic!("{event} is no v<N>.<Name>"))
}

/// The file of the event `v<N>.<Name>`, read as JSON.
fn event_file(event: &str) -> Value {
    let (version, name) = version_and_name(event);
    published::file(version, name)
}

/// The shared definitions of the version of the event `v<N>.<Name>`,
/// read as JSON.
fn shared_of(event: &str) -> Value {
    published::file(version_and_name(event).0, "shared")
}

/// The folder of each version of the generated Rust, `v<N>`, in order.
fn versions() -> Vec<String> {
    boom::events::VERSIONS
        .iter()
        .map(|version| format!("v{version}"))
        .collect()
}

/// The name of each file of the pinned set's folder of `version`, with no
/// `.schema.json`, in order.
fn files_of(version: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(published::store().join(version))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .map(|name| {
            name.strip_suffix(".schema.json")
                .unwrap_or_else(|| panic!("{version}/{name} is no schema"))
                .to_owned()
        })
        .collect();
    names.sort();
    names
}

/// The events of the pinned set, `v<N>.<Name>`, one for each file of an
/// event in each folder of a version, in the order of their versions and
/// then their names.
fn event_files() -> Vec<String> {
    let mut folders: Vec<String> = std::fs::read_dir(published::store())
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    folders.sort();
    assert_eq!(folders, versions(), "the set's versions are the Rust's");
    folders
        .iter()
        .flat_map(|version| {
            files_of(version)
                .into_iter()
                .filter(|name| name != "shared")
                .map(move |name| format!("{version}.{name}"))
        })
        .collect()
}

/// Reads each example of the file of `T`'s event through `T`, and holds
/// what it writes back to the example. Gives the event's name.
fn reads_and_writes_back<T: Event>() -> &'static str {
    let event = T::NAME;
    let examples = event_file(event)["examples"]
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
    event
}

/// The permission that the file of the event `v<N>.<Name>` names: a
/// member's accept and reject of version 2, which the cloud writes,
/// `boomdrive.record.accept`, and each other event
/// `boomdrive.host.report`
/// (a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission).
fn permission_of(event: &str) -> &'static str {
    match event {
        "v2.Accepted" | "v2.Rejected" => "boomdrive.record.accept",
        _ => "boomdrive.host.report",
    }
}

/// Each event's file of the pinned set is a name of the generated Rust,
/// and each name of the Rust has its file, which names the event's
/// permission. Each example of each event reads through its Rust and
/// writes back as it was.
#[test]
fn each_example_reads_and_writes_back() {
    let files = event_files();
    assert_eq!(files, boom::events::NAMES);
    for event in &files {
        assert_eq!(
            event_file(event)["x-permission"],
            permission_of(event),
            "{event}"
        );
    }
    let read = [
        reads_and_writes_back::<v1::Accepted>(),
        reads_and_writes_back::<v1::Appended>(),
        reads_and_writes_back::<v1::Approved>(),
        reads_and_writes_back::<v1::Noted>(),
        reads_and_writes_back::<v1::Proposed>(),
        reads_and_writes_back::<v1::Recorded>(),
        reads_and_writes_back::<v1::Registered>(),
        reads_and_writes_back::<v1::Rejected>(),
        reads_and_writes_back::<v1::RepositorySet>(),
        reads_and_writes_back::<v1::Sent>(),
        reads_and_writes_back::<v1::Withdrawn>(),
        reads_and_writes_back::<v2::Accepted>(),
        reads_and_writes_back::<v2::KeyAdded>(),
        reads_and_writes_back::<v2::KeyRemoved>(),
        reads_and_writes_back::<v2::Rejected>(),
        reads_and_writes_back::<v3::Recorded>(),
        reads_and_writes_back::<v5::Proposed>(),
        reads_and_writes_back::<v6::IntentAnswered>(),
        reads_and_writes_back::<v6::IntentCanceled>(),
        reads_and_writes_back::<v6::IntentMarkedDone>(),
        reads_and_writes_back::<v6::IntentProposed>(),
        reads_and_writes_back::<v6::IntentReopened>(),
        reads_and_writes_back::<v7::IntentAnswered>(),
        reads_and_writes_back::<v7::Proposed>(),
        reads_and_writes_back::<v7::RepositorySet>(),
        reads_and_writes_back::<v8::Deprecated>(),
        reads_and_writes_back::<v8::Proposed>(),
        reads_and_writes_back::<v8::RepositorySet>(),
    ];
    assert_eq!(read, boom::events::NAMES, "each event's examples are read");
}

/// A command and `boom host` each open a store offering each event of the
/// generated Rust's list, those of version 2 among them, and boom keeps no
/// list of its own (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn boom_offers_each_event_of_the_set() {
    let names = boom::events::NAMES;
    for version_2 in [v2::KeyAdded::NAME, v2::KeyRemoved::NAME, v2::Accepted::NAME] {
        assert!(names.contains(&version_2), "{version_2}");
    }
    assert_eq!(boom::ledger::SPOKEN.names, names);
    assert_eq!(boom::store::Speaks::default().0.names, names);
    assert_eq!(boom::cli::Env::from_process().store_speaks.0.names, names);
}

/// A command that holds the store alone commits no event that boom does
/// not read, and none whose permission a host does not hold, naming each,
/// and the store holds the same events.
#[test]
fn boom_offers_no_commit_of_an_event_that_it_does_not_write() {
    let place = super::support::Place::new();
    place.made();
    let before = place.rows();
    for (name, words) in [
        (v6::IntentAnswered::NAME, "does not read"),
        (v2::Accepted::NAME, "boomdrive.record.accept"),
        ("v1.Example", "none of boom's schema"),
    ] {
        let mut event = boom::entry::Event::of("{}", None, &[]);
        event.name = name.to_owned();
        let refused = place.opened().commit_events(&[event]).unwrap_err();
        let boom::Failure::Refused(why) = refused else {
            panic!("{refused:?}");
        };
        assert!(why.contains(name) && why.contains(words), "{why}");
    }
    assert_eq!(place.rows(), before);
}

/// The events that boom's store materializes, and the events that
/// `ledger::raw` gives `boom host` to commit, are the events of the Rust
/// that weir writes that the judge reads or skips, by their generated
/// names, and `ledger::raw` gives none for any other name
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn the_stores_events_are_the_generated_names() {
    let schema = boom::ledger::schema().build();
    let mut materialized: Vec<&str> = schema
        .events()
        .iter()
        .map(|event| event.name.as_str())
        .collect();
    materialized.sort_unstable();
    let mut names: Vec<&str> = boom::events::NAMES
        .iter()
        .copied()
        .filter(|name| boom::entry::class_of(name) != boom::entry::Class::Stop)
        .collect();
    names.sort_unstable();
    assert_eq!(materialized, names);
    for name in names {
        let event = boom::ledger::raw(name, json!({}));
        assert_eq!(event.as_ref().map(|event| event.name()), Some(name));
    }
    for name in [v6::IntentAnswered::NAME, "v1.Example"] {
        assert!(boom::ledger::raw(name, json!({})).is_none(), "{name}");
    }
}

/// Each event of the store's log, `(number, name, arguments)`, as the
/// store's event log holds it.
fn events_of(place: &super::support::Place) -> Vec<(i64, String, Value)> {
    let conn = place.eventlog();
    let mut statement = conn
        .prepare("SELECT seqNumGlobal, name, argsJson FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .unwrap()
        .map(|row| {
            let (number, name, args) = row.unwrap();
            (number, name, serde_json::from_str(&args).unwrap())
        })
        .collect()
}

/// weir's reader takes the pinned set's `stores/boom/` with no finding,
/// each event of the generated Rust in it, `v2.Accepted` and
/// `v2.Rejected` with the permission `boomdrive.record.accept` and each
/// other event with `boomdrive.host.report`; `v1/shared.schema.json`
/// defines `proposed_entry`, and the description of
/// `v1/Proposed.schema.json` names it.
#[test]
fn the_schema_read_by_weir() {
    let shared = published::file("v1", "shared");
    assert!(
        shared["$defs"]["proposed_entry"].is_object(),
        "shared.schema.json defines no proposed_entry"
    );
    let described = published::file("v1", "Proposed")["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(
        described.contains("shared.schema.json#/$defs/proposed_entry"),
        "the description of v1/Proposed.schema.json names no proposed_entry: {described}"
    );
    let tree = weir_schema::read_schema(&published::store()).unwrap();
    let read = weir_schema::check_schema(&tree, Form::Store)
        .unwrap_or_else(|refusals| panic!("weir refuses boom's schema: {refusals:?}"));
    let events: Vec<(String, Option<String>)> = read
        .versions
        .iter()
        .flat_map(|version| &version.events)
        .map(|event| (event.event_name(), event.permission.clone()))
        .collect();
    let mut names: Vec<&str> = events.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    let mut generated = boom::events::NAMES.to_vec();
    generated.sort_unstable();
    assert_eq!(names, generated);
    for (name, permission) in &events {
        assert_eq!(permission.as_deref(), Some(permission_of(name)), "{name}");
    }
}

/// The definition of the entry of the event `v<N>.<Name>`: its name in
/// snake case with `_entry`, `repository_set_entry` for `v1.RepositorySet`.
fn definition_of(event: &str) -> String {
    let name = version_and_name(event).1;
    let mut snake = String::new();
    for (at, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && at > 0 {
            snake.push('_');
        }
        snake.push(c.to_ascii_lowercase());
    }
    format!("{snake}_entry")
}

/// The file of each event that boom reads names in its description the
/// definition named for its event, and the `shared.schema.json` of its
/// version defines it.
#[test]
fn a_definition_for_each_event() {
    let mut missing = Vec::new();
    for event in boom::entry::EVENT_NAMES {
        let (version, name) = version_and_name(event);
        let definition = definition_of(event);
        if !shared_of(event)["$defs"][&definition].is_object() {
            missing.push(format!(
                "{version}/shared.schema.json defines no {definition}"
            ));
        }
        let described = event_file(event)["description"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if !described.contains(&format!("shared.schema.json#/$defs/{definition}")) {
            missing.push(format!(
                "the description of {version}/{name}.schema.json names no {definition}"
            ));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// A proposal commits one event, `v1.Proposed`, whose entry counts.
#[test]
fn a_proposals_event() {
    let place = super::support::Place::new();
    place.made();
    let before = events_of(&place).len();
    place.proposed("money-has-currency", "Every amount names its currency.");
    let events = events_of(&place);
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().1, "v1.Proposed");
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "proposed");
    assert_eq!(entry["counted"], true);
}

/// An event whose name is not its act's counts for nothing: a proposal
/// under `v1.Accepted`, and a reject under `v2.Accepted`.
#[test]
fn an_event_that_names_another_act() {
    let place = super::support::Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let proposal = place.log()[1]["signed"].as_str().unwrap().to_owned();
    let reject = boom::entry::Entry {
        at: 1_763_424_200,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Person("ada".to_owned()),
        act: boom::entry::Act::Rejected {
            versions: vec![boom::entry::Named {
                name: "money-has-currency".to_owned(),
                version: version.clone(),
            }],
            reason: "Not now.".to_owned(),
            round: None,
        },
    }
    .signed_part();
    for (signed, name, act) in [
        (&proposal, "v1.Accepted", "proposed"),
        (&reject, "v2.Accepted", "rejected"),
    ] {
        let mut event = boom::entry::Event::of(signed, None, &[]);
        event.name = name.to_owned();
        place.synced_by_hand(&[event]);
        let entry = place.log().pop().unwrap();
        assert_eq!(entry["act"], act, "{name}");
        assert_eq!(entry["counted"], false, "{name}");
        let reason = entry["reason"].as_str().unwrap();
        assert!(
            reason.contains(&format!("its event's name, {name}, is not its act's")),
            "{reason}"
        );
    }
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

/// The signed part reads back from the event byte for byte, and its
/// signature verifies over it.
#[test]
fn the_signed_part_read_back_byte_for_byte() {
    let place = super::support::Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    let accept = place.log().pop().unwrap();
    let signed = accept["signed"].as_str().unwrap();
    let (_, name, args) = events_of(&place).pop().unwrap();
    assert_eq!(name, "v1.Accepted");
    assert_eq!(args["signed"].as_str().unwrap(), signed);
    let key = place.keys.public_key(std::path::Path::new(&ada));
    boom::sign::verify(
        &key,
        signed.as_bytes(),
        accept["signature"].as_str().unwrap(),
    )
    .unwrap();
}

/// No event holds its place in the log: its signed part names no
/// number, no entry before it and no leaf of the tree
/// (a-link-is-the-hash-of-the-signed-part-it-names).
#[test]
fn no_place_in_the_log() {
    let place = super::support::Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    let log = place.log();
    let leaves: Vec<&str> = log
        .iter()
        .map(|entry| entry["leaf"].as_str().unwrap())
        .collect();
    for (number, _, args) in events_of(&place) {
        let mut keys: Vec<&String> = args.as_object().unwrap().keys().collect();
        keys.sort_unstable();
        assert_eq!(keys, ["blobs", "files", "signature", "signed"]);
        let signed: Value = serde_json::from_str(args["signed"].as_str().unwrap()).unwrap();
        for field in ["number", "seq", "prev", "hash", "leaf"] {
            assert!(signed.get(field).is_none(), "{number}: {field}");
        }
        // No event holds a leaf of the tree, its own or another's.
        let text = args.to_string();
        for leaf in &leaves {
            assert!(!text.contains(leaf), "{number} holds a leaf");
        }
    }
    let events = events_of(&place);
    let named = |args: &Value| -> Vec<String> {
        log.iter()
            .map(|entry| entry["act_hash"].as_str().unwrap().to_owned())
            .filter(|act_hash| args.to_string().contains(act_hash.as_str()))
            .collect()
    };
    // An agent's proposal holds no act hash of another entry: only a
    // signed act links what is fixed when it is signed.
    let (_, _, proposal) = &events[1];
    assert!(named(proposal).is_empty(), "{proposal}");
    // The person's accept names another event only by its `read_up_to`
    // and its `signers_last_act`
    // (a-signed-act-links-only-what-is-fixed-when-it-is-signed): the
    // registration's act hash, never the act hash of the proposal before
    // it.
    let (number, _, accept) = &events[2];
    assert_eq!(log[2]["act"], "accepted");
    let signed: Value = serde_json::from_str(accept["signed"].as_str().unwrap()).unwrap();
    let registration = log[0]["act_hash"].as_str().unwrap();
    assert_eq!(named(accept), [registration], "{accept}");
    assert_eq!(signed["signers_last_act"], registration);
    assert_eq!(signed["read_up_to"]["number"], number - 1);
    assert!(!accept
        .to_string()
        .contains(log[1]["act_hash"].as_str().unwrap()));
}

/// One body, two versions: the event of the first version carries the
/// body, and the event of the second carries nothing.
#[test]
fn one_body_two_versions_one_blob_carried() {
    let place = super::support::Place::new();
    place.made();
    let body = place.file("money.md", super::support::BODY);
    place.proposed_with_body(
        "money-has-currency",
        "Every amount names its currency.",
        &body,
    );
    place.proposed_with_body(
        "money-has-currency",
        "Every amount names one currency.",
        &body,
    );
    let events = events_of(&place);
    let carried: Vec<usize> = events[1..]
        .iter()
        .map(|(_, _, args)| args["blobs"].as_array().unwrap().len())
        .collect();
    assert_eq!(carried, [1, 0]);
    assert_eq!(
        events[1].2["blobs"][0]["fingerprint"],
        boom::sha256_hex(super::support::BODY.as_bytes())
    );
}

/// A blob whose bytes do not hash to its fingerprint: the entry counts
/// for nothing, and its reason names the fingerprint.
#[test]
fn a_blob_that_does_not_hash() {
    let place = super::support::Place::new();
    place.made();
    let body = super::support::BODY.as_bytes();
    let fingerprint = boom::sha256_hex(body);
    let proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "money-has-currency",
        "Every amount names its currency.",
        Vec::new(),
        Some(fingerprint.clone()),
        None,
        None,
    );
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let forged = boom::entry::Blob {
        fingerprint: fingerprint.clone(),
        bytes: b"Not the body.".to_vec(),
    };
    place.commit_by_hand(&[boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[forged],
    )]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false);
    let reason = logged["reason"].as_str().unwrap();
    assert!(reason.contains(&fingerprint), "{reason}");
    assert_eq!(
        place.run(&["show", "money-has-currency"]).code,
        2,
        "no version counts"
    );
}

/// An entry that names a body that neither its event nor an event
/// before it carries counts for nothing.
#[test]
fn a_blob_that_no_event_carries() {
    let place = super::support::Place::new();
    place.made();
    let fingerprint = boom::sha256_hex(super::support::BODY.as_bytes());
    let proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "money-has-currency",
        "Every amount names its currency.",
        Vec::new(),
        Some(fingerprint.clone()),
        None,
        None,
    );
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.commit_by_hand(&[boom::entry::Event::of(&entry.signed_part(), None, &[])]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false);
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains(&format!(
            "it names the blob {fingerprint}, which neither its event nor an event before it carries"
        )),
        "{reason}"
    );
    assert_eq!(place.run(&["show", "money-has-currency"]).code, 2);
}

/// The bytes of the mockup that the tests of files name.
pub(super) const MOCKUP: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\">the parts</svg>\n";

/// An agent's proposal of `money-has-currency`, as another program
/// writes it, with the body `body` and the files `files` of its origin.
pub(super) fn proposal_naming(body: Option<&[u8]>, files: &[&[u8]]) -> boom::entry::Entry {
    let mut proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "money-has-currency",
        "Every amount names its currency.",
        Vec::new(),
        body.map(boom::sha256_hex),
        None,
        None,
    );
    proposal.origin = files
        .iter()
        .enumerate()
        .map(|(at, bytes)| boom::claim::Origin::File {
            name: format!("mockup-{at}.svg"),
            fingerprint: boom::sha256_hex(bytes),
        })
        .collect();
    proposal.version = proposal.fingerprint(None);
    boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
            correlation: None,
        },
    }
}

/// The reason of the last entry of the log, which counts for nothing.
fn refused_with(place: &super::support::Place) -> String {
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    logged["reason"].as_str().unwrap().to_owned()
}

/// A proposal's event carries its body and lists the file of its
/// origin, by its fingerprint and size, without carrying it.
#[test]
fn a_file_listed_and_not_carried() {
    let place = super::support::Place::new();
    place.made();
    let body = place.file("money.md", super::support::BODY);
    let mockup = place.dir.path().join("mockup.svg");
    std::fs::write(&mockup, MOCKUP).unwrap();
    let mockup = super::support::path_arg(&mockup);
    let outcome = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--body",
        &body,
        "--origin",
        &mockup,
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let (_, _, args) = events_of(&place).pop().unwrap();
    let carried: Vec<&Value> = args["blobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|blob| &blob["fingerprint"])
        .collect();
    assert_eq!(
        carried,
        [&Value::from(boom::sha256_hex(
            super::support::BODY.as_bytes()
        ))]
    );
    assert_eq!(
        args["files"],
        serde_json::json!([{"fingerprint": boom::sha256_hex(MOCKUP), "size": MOCKUP.len()}])
    );
}

/// The file of an origin is kept in `files.sqlite` beside the store, and
/// `boom show --artifact` writes it back.
#[test]
fn a_file_kept_beside_the_store() {
    let place = super::support::Place::new();
    place.made();
    let mockup = place.dir.path().join("mockup.svg");
    std::fs::write(&mockup, MOCKUP).unwrap();
    let mockup = super::support::path_arg(&mockup);
    let answer = place.json(&[
        "propose",
        "invariant",
        "status-on-a-socket",
        "Status is read from a socket.",
        "--origin",
        &mockup,
        "--provenance",
        "run-1",
    ]);
    let fingerprint = answer["origin"][0]["fingerprint"].as_str().unwrap();
    assert_eq!(
        place.store_folder().join("files.sqlite"),
        place.files().path()
    );
    assert_eq!(
        place.files().bytes(fingerprint).unwrap(),
        Some(MOCKUP.to_vec())
    );
    let outcome = place.run(&["show", "--artifact", fingerprint]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.as_bytes(), MOCKUP);
}

/// An entry that names a file that its event does not list, and no
/// event before it names, counts for nothing.
#[test]
fn a_file_that_the_event_leaves_out() {
    let place = super::support::Place::new();
    place.made();
    let entry = proposal_naming(None, &[MOCKUP]);
    place.commit_by_hand(&[boom::entry::Event::of(&entry.signed_part(), None, &[])]);
    let reason = refused_with(&place);
    assert!(
        reason.contains(&format!(
            "it names the file {}, which its event does not list and no event before it names",
            boom::sha256_hex(MOCKUP)
        )),
        "{reason}"
    );
}

/// An event that lists a file that its entry does not name counts for
/// nothing.
#[test]
fn a_file_that_the_entry_does_not_name() {
    let place = super::support::Place::new();
    place.made();
    let other = b"<svg>another</svg>".as_slice();
    place.files().keep([other]).unwrap();
    let entry = proposal_naming(None, &[]);
    place.commit_by_hand(&[boom::entry::Event::of(&entry.signed_part(), None, &[])
        .listing(&[boom::entry::File::of(other)])]);
    let reason = refused_with(&place);
    assert!(
        reason.contains(&format!(
            "its event lists the file {}, which its entry does not name",
            boom::sha256_hex(other)
        )),
        "{reason}"
    );
}

/// An event that carries a file as a blob, where only the body of its
/// version may go, counts for nothing.
#[test]
fn a_file_carried_as_a_blob() {
    let place = super::support::Place::new();
    place.made();
    let entry = proposal_naming(None, &[MOCKUP]);
    place.files().keep([MOCKUP]).unwrap();
    place.commit_by_hand(&[boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(MOCKUP)],
    )
    .listing(&[boom::entry::File::of(MOCKUP)])]);
    let reason = refused_with(&place);
    assert!(
        reason.contains(&format!(
            "its event carries the blob {}, which is not the body of its version",
            boom::sha256_hex(MOCKUP)
        )),
        "{reason}"
    );
}

/// An event that carries a body larger than 256 KiB counts for nothing.
#[test]
fn a_body_larger_than_256_kib_in_an_event() {
    let place = super::support::Place::new();
    place.made();
    let body = "x".repeat(262_145);
    let entry = proposal_naming(Some(body.as_bytes()), &[]);
    place.commit_by_hand(&[boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(body.as_bytes())],
    )]);
    let reason = refused_with(&place);
    assert!(
        reason.contains(&format!(
            "its body {} is 262 145 bytes: a body is 262 144 bytes or less",
            boom::sha256_hex(body.as_bytes())
        )),
        "{reason}"
    );
}

/// An event as an older boom wrote it, with no `files`, carrying `blobs`.
fn older(event: boom::entry::Event) -> boom::entry::Event {
    boom::entry::Event {
        files: None,
        ..event
    }
}

/// An older boom's event, which lists no files and carries the file of
/// its origin as a blob, counts, and `boom show --artifact` writes the
/// file from its blob.
#[test]
fn an_older_booms_event_with_a_file() {
    let place = super::support::Place::new();
    place.made();
    let body = super::support::BODY.as_bytes();
    let entry = proposal_naming(Some(body), &[MOCKUP]);
    let event = older(boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(body), boom::entry::Blob::of(MOCKUP)],
    ));
    assert!(event.args().get("files").is_none());
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    let fingerprint = boom::sha256_hex(MOCKUP);
    assert_eq!(place.files().bytes(&fingerprint).unwrap(), None);
    let outcome = place.run(&["show", "--artifact", &fingerprint]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.as_bytes(), MOCKUP);
}

/// An older boom's event that leaves out the blob of a file its entry
/// names counts for nothing.
#[test]
fn an_older_booms_event_that_leaves_out_a_blob() {
    let place = super::support::Place::new();
    place.made();
    let body = super::support::BODY.as_bytes();
    let entry = proposal_naming(Some(body), &[MOCKUP]);
    place.commit_by_hand(&[older(boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(body)],
    ))]);
    let reason = refused_with(&place);
    assert!(
        reason.contains(&format!(
            "it names the blob {}, which neither its event nor an event before it carries",
            boom::sha256_hex(MOCKUP)
        )),
        "{reason}"
    );
}

/// Boom's own commit of an event with an argument that its schema does not
/// hold is refused, by boom's check of a new entry and by weir's, and the
/// store does not change; the entry of the same event, which an older boom
/// committed, counts without the argument.
#[test]
fn an_argument_the_schema_does_not_hold() {
    let place = super::support::Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let withdrawal = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Withdrawn {
            versions: vec![boom::entry::Named {
                name: "money-has-currency".to_owned(),
                version: version.clone(),
            }],
            reason: "a duplicate".to_owned(),
        },
    };
    let mut args = boom::entry::Event::of(&withdrawal.signed_part(), None, &[]).args();
    args["number"] = serde_json::json!(4);
    let rows = place.rows();
    let why = boom::fit::check_args(
        "v1.Withdrawn",
        &args,
        boom::fit::Bodies::New,
        boom::checkers::own(),
    )
    .unwrap_err();
    assert_eq!(
        why,
        "its event v1.Withdrawn does not hold to its schema: its root fails `additionalProperties`"
    );
    // The commit itself is refused with weir's words.
    let refused = place
        .opened()
        .commit_inputs(vec![
            boom::ledger::raw("v1.Withdrawn", args.clone()).unwrap()
        ])
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        why.contains("refused the commit, as its event `1`, `v1.Withdrawn`, `v1.Withdrawn` is not of its schema"),
        "{why}"
    );
    assert_eq!(place.rows(), rows);
    place.committed_unchecked(vec![boom::ledger::raw("v1.Withdrawn", args).unwrap()]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "withdrawn");
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(place.status("money-has-currency", &version), "withdrawn");
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
}

/// A `v1.Proposed` event whose blob holds a property `kind`, which its
/// schema does not name: the entry counts, and `boom show` gives the body.
#[test]
fn a_property_of_a_blob_that_the_schema_does_not_hold() {
    let place = super::support::Place::new();
    place.made();
    let body = super::support::BODY.as_bytes();
    let signed = proposal_naming(Some(body), &[]).signed_part();
    let event = boom::entry::Event::of(&signed, None, &[boom::entry::Blob::of(body)]);
    let mut args = event.args();
    args["blobs"][0]["kind"] = json!("a body");
    place.committed_unchecked(vec![boom::ledger::raw("v1.Proposed", args).unwrap()]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    let newest = place.show("money-has-currency")["newest"]["version"].clone();
    let version = newest.as_str().unwrap();
    assert_eq!(
        place.show(&format!("money-has-currency@{version}"))["body"],
        super::support::BODY
    );
}

/// An event of version 1 that breaks its schema's `minLength` and a
/// blob's `pattern`.
pub(super) fn breaking_its_schema() -> boom::entry::Event {
    boom::entry::Event {
        name: "v1.Withdrawn".to_owned(),
        signed: String::new(),
        signature: None,
        blobs: vec![boom::entry::Blob {
            fingerprint: "not-a-fingerprint".to_owned(),
            bytes: b"x".to_vec(),
        }],
        files: Some(Vec::new()),
    }
}

/// An event that holds to its schema and whose one message of the sync
/// would pass the cloud's cap: a withdrawal that carries a blob of 700 000
/// bytes.
pub(super) fn past_the_cap() -> boom::entry::Event {
    boom::entry::Event {
        name: "v1.Withdrawn".to_owned(),
        signed: r#"{"format":"boom-entry/1","act":"withdrawn"}"#.to_owned(),
        signature: None,
        blobs: vec![boom::entry::Blob::of(&vec![7; 700_000])],
        files: Some(Vec::new()),
    }
}

/// An event that does not hold to its schema is refused at a commit,
/// saying where and by which keyword, and the store does not change.
#[test]
fn an_event_that_breaks_its_schema_is_refused_at_a_commit() {
    let place = super::support::Place::new();
    place.made();
    let rows = place.rows();
    let refused = place
        .opened()
        .commit_events(&[breaking_its_schema()])
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        why.contains("v1.Withdrawn does not hold to its schema"),
        "{why}"
    );
    assert!(why.contains("/signed fails `minLength`"), "{why}");
    assert!(
        why.contains("/blobs/0/fingerprint fails `pattern`"),
        "{why}"
    );
    assert_eq!(place.rows(), rows);
}

/// An event that holds serde's types but breaks a pattern of the schema,
/// committed by an older boom, counts for nothing where boom reads it.
#[test]
fn an_event_that_breaks_a_pattern_counts_for_nothing() {
    let place = super::support::Place::new();
    place.made();
    let mut args = breaking_its_schema().args();
    args["signed"] = Value::String(
        r#"{"format":"boom-entry/1","act":"withdrawn","at":1,"rules":2,"actor":{"agent":{"provenance":"run-1"}},"versions":[{"name":"a","version":"aaaaaaaaaaaa"}],"reason":"stray"}"#
            .to_owned(),
    );
    place.committed_unchecked(vec![boom::ledger::raw("v1.Withdrawn", args).unwrap()]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false);
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("/blobs/0/fingerprint fails `pattern`"),
        "{reason}"
    );
}

/// The maximum of each whole number of boom's store schema, 2^53 − 1, the
/// largest integer that JavaScript holds exactly
/// (the-spoken-store-schemas-give-each-integer-its-maximum-in-place).
const LARGEST_WHOLE_NUMBER: u64 = 9_007_199_254_740_991;

/// The place of each whole number in `value`, at `at`, and the maximum
/// that it gives, where it gives one.
fn whole_numbers(value: &Value, at: &str, found: &mut Vec<(String, Option<Value>)>) {
    match value {
        Value::Object(object) => {
            let whole = match object.get("type") {
                Some(Value::String(kind)) => kind == "integer",
                Some(Value::Array(kinds)) => kinds.iter().any(|kind| kind == "integer"),
                _ => false,
            };
            if whole {
                found.push((at.to_owned(), object.get("maximum").cloned()));
            }
            for (key, inner) in object {
                whole_numbers(inner, &format!("{at}/{key}"), found);
            }
        }
        Value::Array(items) => {
            for (index, inner) in items.iter().enumerate() {
                whole_numbers(inner, &format!("{at}/{index}"), found);
            }
        }
        _ => {}
    }
}

/// Each whole number of each file of each version's folder of the pinned
/// set gives the maximum 9007199254740991.
#[test]
fn each_whole_number_gives_its_maximum() {
    let mut found = Vec::new();
    for version in versions() {
        let before = found.len();
        for name in files_of(&version) {
            whole_numbers(
                &published::file(&version, &name),
                &format!("{version}/{name}.schema.json#"),
                &mut found,
            );
        }
        assert!(found.len() > before, "{version}/ gives no whole number");
    }
    let wrong: Vec<String> = found
        .iter()
        .filter(|(_, maximum)| {
            maximum.as_ref().and_then(Value::as_u64) != Some(LARGEST_WHOLE_NUMBER)
        })
        .map(|(at, maximum)| match maximum {
            Some(maximum) => format!("{at} gives the maximum {maximum}"),
            None => format!("{at} gives no maximum"),
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An event that lists a file whose size is past the maximum of a whole
/// number, committed by an older boom, counts for nothing where boom
/// reads it, naming the place and the keyword `maximum`.
#[test]
fn a_whole_number_past_its_maximum_counts_for_nothing() {
    let place = super::support::Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let withdrawal = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Withdrawn {
            versions: vec![boom::entry::Named {
                name: "money-has-currency".to_owned(),
                version: version.clone(),
            }],
            reason: "a duplicate".to_owned(),
        },
    };
    let mut args = boom::entry::Event::of(&withdrawal.signed_part(), None, &[]).args();
    args["files"] = serde_json::json!([{
        "fingerprint": boom::sha256_hex(MOCKUP),
        "size": LARGEST_WHOLE_NUMBER + 1,
    }]);
    place.committed_unchecked(vec![boom::ledger::raw("v1.Withdrawn", args).unwrap()]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "withdrawn");
    assert_eq!(logged["counted"], false);
    let reason = logged["reason"].as_str().unwrap();
    assert!(reason.contains("/files/0/size fails `maximum`"), "{reason}");
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

/// A generator of values from a seed, SplitMix64, so a property test
/// writes the same entries at each run.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn kebab(&mut self) -> String {
        let words = 1 + self.below(3);
        (0..words)
            .map(|_| {
                let length = 1 + self.below(6);
                (0..length)
                    .map(|_| {
                        char::from(b"abcdefghijklmnopqrstuvwxyz0123456789"[self.below(36) as usize])
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("-")
    }

    fn hex(&mut self, length: usize) -> String {
        (0..length)
            .map(|_| char::from(b"0123456789abcdef"[self.below(16) as usize]))
            .collect()
    }

    fn words(&mut self) -> String {
        let pool = [
            "Every",
            "amount",
            "names",
            "its",
            "currency",
            "é",
            "\"quoted\"",
            "a\\b",
            "\u{1f4b0}",
        ];
        (0..1 + self.below(5))
            .map(|_| pool[self.below(pool.len() as u64) as usize])
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Words of 32 characters or fewer, or none, as the words before or
    /// after selected words.
    fn around(&mut self) -> String {
        if self.coin() {
            return String::new();
        }
        self.words().chars().take(32).collect()
    }

    fn some<T>(&mut self, value: impl FnOnce(&mut Self) -> T) -> Option<T> {
        self.coin().then(|| value(self))
    }

    fn list<T>(&mut self, mut value: impl FnMut(&mut Self) -> T) -> Vec<T> {
        let length = self.below(3);
        (0..length).map(|_| value(self)).collect()
    }

    fn named(&mut self) -> boom::entry::Named {
        boom::entry::Named {
            name: self.kebab(),
            version: self.hex(12),
        }
    }

    fn edge(&mut self) -> String {
        format!("{}@{}", self.kebab(), self.hex(12))
    }

    fn actor(&mut self) -> boom::entry::Actor {
        if self.coin() {
            boom::entry::Actor::Person(self.kebab())
        } else {
            boom::entry::Actor::Agent {
                provenance: self.words(),
            }
        }
    }

    fn origin(&mut self) -> boom::claim::Origin {
        match self.below(3) {
            0 => boom::claim::Origin::File {
                name: format!("{}.md", self.kebab()),
                fingerprint: self.hex(64),
            },
            1 => boom::claim::Origin::Git {
                repository: self.kebab(),
                commit: self.hex(40),
                path: format!("docs/{}.md", self.kebab()),
            },
            _ => boom::claim::Origin::Elaboration {
                repository: self.kebab(),
                name: self.kebab(),
            },
        }
    }

    /// A relationship of any pattern, its sides with the role that the
    /// pattern names and any others.
    fn relationship(&mut self) -> boom::relationship::Relationship {
        use boom::relationship::{
            roles, Crossing, DownstreamRole, Parties, Relationship, Side, UpstreamRole, PATTERNS,
        };
        let pattern = PATTERNS[self.below(PATTERNS.len() as u64) as usize];
        let first = format!("a-{}", self.edge());
        let second = format!("b-{}", self.edge());
        let parties = if pattern.joins_equals() {
            Parties::Equals(vec![first.clone(), second.clone()])
        } else {
            let upstream = [
                UpstreamRole::Supplier,
                UpstreamRole::OpenHostService,
                UpstreamRole::PublishedLanguage,
            ];
            let downstream = [
                DownstreamRole::Customer,
                DownstreamRole::Conformist,
                DownstreamRole::AnticorruptionLayer,
            ];
            let more = self.list(|s| upstream[s.below(3) as usize]);
            let one = downstream[self.below(3) as usize];
            Parties::Sides {
                upstream: Side {
                    context: first.clone(),
                    roles: roles(&more, pattern.upstream_role()),
                },
                downstream: Side {
                    context: second.clone(),
                    roles: roles(&[one], pattern.downstream_role()),
                },
            }
        };
        let mut terms = Vec::new();
        for at in 0..self.below(3) {
            terms.push(Crossing {
                term: format!("t{at}-{}", self.edge()),
                context: if self.coin() { &first } else { &second }.clone(),
            });
        }
        Relationship {
            pattern,
            parties,
            terms,
        }
    }

    fn proposal(&mut self) -> boom::claim::Proposal {
        use boom::claim::{Answer, History, HistoryStatus, Kind, Origin, Proposal, Supersedes};
        use boom::tier::{PlanningTier, TestingTier, Tier as _};
        let kinds = [
            Kind::Invariant,
            Kind::Decision,
            Kind::Assumption,
            Kind::Term,
            Kind::Context,
            Kind::Narrative,
            Kind::Outline,
            Kind::Relationship,
        ];
        let statuses = [
            HistoryStatus::Superseded,
            HistoryStatus::Deprecated,
            HistoryStatus::Rejected,
        ];
        let kind = kinds[self.below(kinds.len() as u64) as usize];
        let relates = kind == Kind::Relationship;
        // Only a context gives a tier.
        let [testing_tier, planning_tier] =
            [TestingTier::ALL.len(), PlanningTier::ALL.len()].map(|tiers| {
                self.some(|s| s.below(tiers as u64) as usize)
                    .filter(|_| kind == Kind::Context)
            });
        let supersedes = self.some(|s| {
            if s.coin() {
                // Each claim of a list gives its reason, from rule set 16.
                let claims = 1 + s.below(6);
                Supersedes::List((0..claims).map(|_| s.supersession(true)).collect())
            } else {
                let reason = s.coin();
                Supersedes::One(s.supersession(reason))
            }
        });
        // An origin of version 8 names no elaboration.
        let listed = matches!(supersedes, Some(Supersedes::List(_)));
        let mut proposal = Proposal {
            name: self.kebab(),
            kind,
            version: self.hex(12),
            base: self.some(|s| s.hex(12)),
            statement: self.words(),
            scenarios: self.list(Self::words),
            body: self.some(|s| s.hex(64)),
            images: self.list(|s| s.hex(64)),
            replaces: self.list(Self::kebab),
            paths: self.list(|s| format!("{}:src/**", s.kebab())),
            history: self.some(|s| History {
                status: statuses[s.below(3) as usize],
                by: s.some(Self::kebab),
            }),
            source: self.list(Self::edge),
            changes: self.list(Self::edge),
            origin: self
                .list(Self::origin)
                .into_iter()
                .filter(|origin| !listed || !matches!(origin, Origin::Elaboration { .. }))
                .collect(),
            includes: self.list(Self::edge),
            answers: self.list(|s| Answer {
                note: s.hex(12),
                words: s.words(),
            }),
            view: self.some(|_| "book".to_owned()),
            narratives: self.list(Self::edge),
            cause: self.some(Self::edge),
            supersedes,
            intents: self.list(Self::edge),
            relationship: relates.then(|| self.relationship()),
            testing_tier: testing_tier.map(|at| TestingTier::ALL[at]),
            planning_tier: planning_tier.map(|at| PlanningTier::ALL[at]),
        };
        if relates || proposal.gives_a_tier() {
            // A relationship and a version that gives a tier are a
            // `v8.Proposed` alone, whose claim gives
            // `supersedes` as a list and names no elaboration.
            proposal.supersedes = proposal
                .supersedes
                .filter(|supersedes| matches!(supersedes, Supersedes::List(_)));
            proposal
                .origin
                .retain(|origin| !matches!(origin, boom::claim::Origin::Elaboration { .. }));
        }
        proposal
    }

    fn supersession(&mut self, reason: bool) -> boom::claim::Supersession {
        boom::claim::Supersession {
            claim: self.edge(),
            reason: reason.then(|| format!("It follows: {}", self.words())),
        }
    }

    fn intent(&mut self, split_from: Option<boom::entry::Named>) -> boom::entry::IntentVersion {
        boom::entry::IntentVersion {
            name: self.kebab(),
            version: self.hex(12),
            base: self.some(|s| s.hex(12)),
            subject: self.words(),
            body: self.some(|s| s.hex(64)),
            split_from,
        }
    }

    fn imported(&mut self) -> boom::entry::Imported {
        boom::entry::Imported {
            repository: self.kebab(),
            from: format!("{}.md", self.kebab()),
            form: if self.coin() {
                boom::entry::Form::Madr
            } else {
                boom::entry::Form::Rules
            },
            legacy: self.some(|s| s.hex(4)),
            status: self.some(Self::words),
            date: self.some(|_| "2025-11-18".to_owned()),
            deciders: self.list(Self::kebab),
            section: self.some(Self::words),
            drafted: self.coin(),
        }
    }

    fn act(&mut self, which: u64) -> boom::entry::Act {
        use boom::entry::{Act, Attach, Change, ChangeFile};
        let versions = |s: &mut Self| -> Vec<boom::entry::Named> {
            if s.coin() {
                vec![s.named()]
            } else {
                (0..2 + s.below(3)).map(|_| s.named()).collect()
            }
        };
        match which {
            0 => Act::Registered {
                person: self.kebab(),
                key: format!("ssh-ed25519 AAAA{}", self.hex(20)),
                owner: self.coin(),
            },
            1 => {
                let mut claim = self.proposal();
                let correlation = self.some(Self::words);
                if correlation.is_some() {
                    // No event that holds a correlation id holds an
                    // elaboration as an origin.
                    claim.origin.retain(|origin| {
                        !matches!(origin, boom::claim::Origin::Elaboration { .. })
                    });
                }
                Act::Proposed {
                    claim: Box::new(claim),
                    imported: self.some(|s| Box::new(s.imported())),
                    attach: self.some(|s| Attach {
                        repositories: s.list(Self::kebab),
                        contexts: s.list(Self::edge),
                    }),
                    correlation,
                }
            }
            2 => Act::Accepted {
                versions: versions(self),
            },
            3 => Act::Repository {
                name: self.kebab(),
                remote: format!("github.com/example/{}", self.kebab()),
                session: self.coin(),
            },
            4 => {
                let round = match self.below(3) {
                    0 => None,
                    1 => Some(boom::entry::Round::Drop),
                    _ => Some(boom::entry::Round::SendBack {
                        notes: self.list(|s| s.hex(12)),
                    }),
                };
                Act::Rejected {
                    versions: versions(self),
                    reason: self.words(),
                    round,
                }
            }
            5 => Act::Withdrawn {
                versions: (0..1 + self.below(3)).map(|_| self.named()).collect(),
                reason: self.words(),
            },
            18 => Act::Deprecated {
                versions: (0..1 + self.below(3)).map(|_| self.named()).collect(),
                reason: self.words(),
            },
            6 => Act::Noted {
                name: self.kebab(),
                version: self.hex(12),
                paragraph: self.below(41),
                fingerprint: self.hex(12),
                words: self.words(),
                selected: self.some(|s| boom::entry::Selected {
                    words: s.words(),
                    before: s.around(),
                    after: s.around(),
                }),
            },
            7 => Act::Approved {
                plan: self.hex(64),
                links: self.list(|s| s.hex(64)),
                outputs: self.list(|s| format!("git:{}@{}:plan.md", s.kebab(), s.hex(40))),
                covers: self.list(Self::edge),
            },
            8 => Act::Recorded {
                change: Box::new(Change {
                    repository: self.kebab(),
                    name: self.kebab(),
                    version: self.hex(12),
                    base: self.some(|s| s.hex(12)),
                    approval: self.hex(64),
                    unit: self.kebab(),
                    bolt: self.kebab(),
                    covers: self.list(Self::edge),
                    files: self.list(|s| ChangeFile {
                        path: format!("specs/{}/spec.md", s.kebab()),
                        sha256: s.hex(64),
                    }),
                }),
                origin: self.some(|s| format!("git:{}@{}:openspec", s.kebab(), s.hex(40))),
            },
            9 => Act::Sent {
                notes: (0..1 + self.below(3)).map(|_| self.hex(12)).collect(),
            },
            10 => Act::KeyAdded {
                person: self.kebab(),
                key: format!("sk-ssh-ed25519@openssh.com AAAA{}", self.hex(20)),
            },
            11 => Act::KeyRemoved {
                person: self.kebab(),
                key: format!("sk-ecdsa-sha2-nistp256@openssh.com AAAA{}", self.hex(20)),
            },
            12 => {
                let split_from = self.some(Self::named);
                Act::IntentProposed {
                    intent: Box::new(self.intent(split_from)),
                }
            }
            13 => {
                let answer = match self.below(3) {
                    0 => boom::entry::IntentAnswer::Accept,
                    1 => boom::entry::IntentAnswer::Reject,
                    _ => boom::entry::IntentAnswer::Split,
                };
                let answered = self.named();
                // The schema's intent leaves out `split_from`: a split's
                // two intents write it, and the form holds either.
                let into = if answer == boom::entry::IntentAnswer::Split {
                    (0..2)
                        .map(|_| {
                            let split_from = self.some(|_| answered.clone());
                            self.intent(split_from)
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let starts = if answer == boom::entry::IntentAnswer::Accept {
                    self.some(|s| s.hex(64))
                } else {
                    None
                };
                Act::IntentAnswered {
                    name: answered.name,
                    version: answered.version,
                    answer,
                    starts,
                    into,
                }
            }
            14 => Act::IntentMarkedDone {
                name: self.kebab(),
                version: self.hex(12),
            },
            15 => Act::IntentReopened {
                name: self.kebab(),
                version: self.hex(12),
            },
            16 => Act::IntentCanceled {
                name: self.kebab(),
                version: self.hex(12),
            },
            _ => {
                let mut content = serde_json::Map::new();
                for _ in 0..self.below(4) {
                    let value = match self.below(5) {
                        0 => Value::String(self.words()),
                        1 => Value::from(self.below(1000)),
                        2 => Value::Bool(self.coin()),
                        3 => Value::Null,
                        _ => serde_json::json!({ "nested": [self.words()] }),
                    };
                    content.insert(self.kebab(), value);
                }
                Act::Other {
                    act: format!("{}.{}", self.kebab(), self.kebab()),
                    links: self.list(|s| s.hex(64)),
                    content: Value::Object(content).to_string(),
                }
            }
        }
    }

    fn entry(&mut self, which: u64) -> boom::entry::Entry {
        let at = self.next() >> 32;
        // Half of them name no rule set, rule set 0, which the signed part
        // leaves out, so each act has entries of both.
        let sets = u64::from(boom::judge::RULES) + 1;
        let rules = self.below(2 * sets);
        let rules = u32::try_from(if rules < sets { rules } else { 0 }).unwrap();
        let actor = self.actor();
        let read = self.some(|s| boom::entry::Read {
            read_up_to: boom::entry::ReadUpTo {
                number: s.below(10_000),
                head: s.hex(64),
            },
            signers_last_act: s.some(|s| s.hex(64)),
        });
        let act = self.act(which);
        // Only a person deprecates a claim, and its event has no form for an
        // agent's.
        let actor = match act {
            boom::entry::Act::Deprecated { .. } => boom::entry::Actor::Person(self.kebab()),
            _ => actor,
        };
        // A send names its rule set, and names no read: no key signs it.
        // A key's add or removal, and a person's answer, mark done, reopen
        // or cancel of an intent, and a deprecation, name their rule set and
        // their read: a
        // person's key signs it. A version of an intent names its rule set.
        let (rules, read) = match act {
            boom::entry::Act::Sent { .. } | boom::entry::Act::IntentProposed { .. } => (
                rules.max(1),
                read.filter(|_| matches!(act, boom::entry::Act::IntentProposed { .. })),
            ),
            boom::entry::Act::KeyAdded { .. }
            | boom::entry::Act::KeyRemoved { .. }
            | boom::entry::Act::IntentAnswered { .. }
            | boom::entry::Act::IntentMarkedDone { .. }
            | boom::entry::Act::IntentReopened { .. }
            | boom::entry::Act::IntentCanceled { .. }
            | boom::entry::Act::Deprecated { .. } => (
                rules.max(1),
                read.or_else(|| {
                    Some(boom::entry::Read {
                        read_up_to: boom::entry::ReadUpTo {
                            number: self.below(10_000),
                            head: self.hex(64),
                        },
                        signers_last_act: self.some(|s| s.hex(64)),
                    })
                }),
            ),
            _ => (rules, read),
        };
        boom::entry::Entry {
            at,
            rules,
            actor,
            read,
            act,
        }
    }
}

/// Each field of a signed part, written as `<act> <path>`, with whether
/// it is written: each key of the object and of the objects within it,
/// each key of a list's objects under the list's own path.
fn fields(act: &str, path: &str, value: &Value, seen: &mut std::collections::BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            for (key, inner) in object {
                let at = format!("{path}/{key}");
                seen.insert(format!("{act} {at}"));
                if key != "content" {
                    fields(act, &at, inner, seen);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                fields(act, path, item, seen);
            }
        }
        _ => {}
    }
}

/// Leaves out each field of `value` that is null, at any depth, but
/// `signers_last_act`, whose null says that a signer signed no act before.
fn without_nulls(value: &mut Value) {
    match value {
        Value::Object(object) => {
            object.retain(|key, inner| key == "signers_last_act" || !inner.is_null());
            for (key, inner) in object.iter_mut() {
                if key != "content" {
                    without_nulls(inner);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(without_nulls),
        _ => {}
    }
}

/// The names of the events whose definition holds `entry`, the oldest
/// version first. A version that names its intents is no `v1.Proposed`, one
/// with a correlation id neither that nor a `v5.Proposed`, a relationship,
/// a version that gives a tier and one that lists the claims it supersedes
/// are a `v8.Proposed` alone, a version whose origin is an elaboration is
/// neither a `v7.Proposed` nor a `v8.Proposed`, and one that names a
/// superseded claim outside a list is no `v8.Proposed`.
fn events_holding(entry: &boom::entry::Entry) -> Vec<&'static str> {
    boom::entry::events_of(entry.act.name())
        .iter()
        .copied()
        .filter(|name| match &entry.act {
            boom::entry::Act::Proposed {
                claim, correlation, ..
            } => {
                let listed = matches!(claim.supersedes, Some(boom::claim::Supersedes::List(_)));
                let of_version_8 = claim.relationship.is_some() || claim.gives_a_tier() || listed;
                let elaborates = claim
                    .origin
                    .iter()
                    .any(|origin| matches!(origin, boom::claim::Origin::Elaboration { .. }));
                match *name {
                    "v1.Proposed" => {
                        !of_version_8 && claim.intents.is_empty() && correlation.is_none()
                    }
                    "v5.Proposed" => !of_version_8 && correlation.is_none(),
                    "v7.Proposed" => !of_version_8 && !elaborates,
                    "v8.Proposed" => (claim.supersedes.is_none() || listed) && !elaborates,
                    other => unreachable!("{other} holds no proposal"),
                }
            }
            _ => true,
        })
        .collect()
}

/// Each pair of what a context can give of its two tiers, each of the
/// three words of a tier or none, written by boom's own writer: a pair
/// with a tier is a `v8.Proposed`, the pair with none is not, and each
/// signed part holds to the definition of its event's entry.
fn contexts_with_each_tier(seeded: &mut Seeded) {
    use boom::tier::{PlanningTier, TestingTier, Tier as _};
    let testing = [None].into_iter().chain(TestingTier::ALL.map(Some));
    for testing in testing {
        for planning in [None].into_iter().chain(PlanningTier::ALL.map(Some)) {
            for intents in [Vec::new(), vec![seeded.edge()]] {
                let named = !intents.is_empty();
                let globs = [format!("{}:src/**", seeded.kebab())];
                let mut claim = boom::claim::Proposal::context(
                    &seeded.kebab(),
                    &seeded.words(),
                    None,
                    None,
                    &globs,
                );
                claim.intents = intents;
                let claim = claim.giving_tiers(testing, planning);
                let entry = boom::entry::Entry {
                    at: 1_763_424_600,
                    rules: boom::judge::RULES,
                    read: None,
                    actor: seeded.actor(),
                    act: boom::entry::Act::Proposed {
                        claim: Box::new(claim),
                        imported: None,
                        attach: None,
                        correlation: None,
                    },
                };
                let signed = entry.signed_part();
                let event = boom::entry::Event::of(&signed, None, &[]);
                let expected = match (testing.is_some() || planning.is_some(), named) {
                    (true, _) => "v8.Proposed",
                    (false, true) => "v5.Proposed",
                    (false, false) => "v1.Proposed",
                };
                assert_eq!(event.name, expected, "{signed}");
                assert_eq!(event.check(&entry), Ok(()), "{signed}");
                assert_eq!(
                    boom::entry::held_to_definition(&event.name, &signed),
                    Ok(()),
                    "{signed}"
                );
                assert_eq!(boom::entry::Entry::parse(&signed), Ok(entry));
            }
        }
    }
}

/// What the entry of `event` allows as its actor: the shared definition
/// `actor`, where the entry refers to it, else the object that the entry
/// itself gives, as `v8.Deprecated` gives a person alone.
fn actor_of(event: &str) -> Value {
    let definitions = &shared_of(event)["$defs"];
    let entry = &definitions[boom::entry::definition_of(event).unwrap()];
    let actor = &entry["properties"]["actor"];
    match actor["$ref"].as_str() {
        Some(reference) => {
            assert_eq!(reference, "#/$defs/actor", "{event}");
            definitions["actor"].clone()
        }
        None => actor.clone(),
    }
}

/// Entries of each act, written by boom's own writer from a seed, each
/// field that may be left out both written and left out, each form of actor, origin and accept,
/// and each signed part holds to the definition of the entry of each of
/// its act's events: an accept to `accepted_entry` of version 1 and of
/// version 2, which the cloud writes, a reject to `rejected_entry` of
/// each, a relationship, a context that gives a tier and a version that
/// lists the claims it supersedes, to
/// `proposed_entry` of version 8 alone, another
/// proposal with no correlation id to that of version 5, and of version 1
/// where its claim names no intent, a proposal with an id or with none to
/// that of version 7 where it names no elaboration, and of version 8 where
/// it names no superseded claim outside a list either, and each act on an intent to the
/// definition of its event of version 6.
#[test]
fn every_entry_that_boom_writes() {
    let mut seeded = Seeded(0x0b00_6e17);
    contexts_with_each_tier(&mut seeded);
    let mut written: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let mut all: std::collections::BTreeMap<&str, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let mut entries = 0;
    for which in 0..19 {
        for _ in 0..200 {
            let entry = seeded.entry(which);
            let signed = entry.signed_part();
            let names = events_holding(&entry);
            // Boom writes a field that may be null as null, and reads it
            // left out as it reads it null: the same signed part with each
            // null left out, but `signers_last_act`, is read as the same
            // entry, and holds to its definition too.
            let mut value: Value = serde_json::from_str(&signed).unwrap();
            without_nulls(&mut value);
            let left_out = value.to_string();
            assert_eq!(
                boom::entry::Entry::parse(&left_out),
                Ok(entry.clone()),
                "{left_out}"
            );
            for signed in [signed, left_out] {
                for name in names.iter().copied() {
                    boom::entry::held_to_definition(name, &signed)
                        .unwrap_or_else(|why| panic!("{name}: {why}: {signed}"));
                    all.entry(name).or_default().insert(signed.clone());
                    let value: Value = serde_json::from_str(&signed).unwrap();
                    let mut seen = std::collections::BTreeSet::new();
                    fields(name, "", &value, &mut seen);
                    for field in seen {
                        written.entry(field).or_default().insert(signed.clone());
                    }
                }
            }
            entries += 1;
        }
    }
    // Each field that a definition names is written, and each that it
    // does not require is left out of some entry that writes the object
    // that holds it: of the entry itself, of its actor, its claim and the
    // parts of either.
    let mut missed = Vec::new();
    let mut objects: Vec<(&str, String, Value)> = Vec::new();
    let defined = |event: &str, definition: &str| shared_of(event)["$defs"][definition].clone();
    for event in boom::entry::EVENT_NAMES {
        objects.push((
            event,
            String::new(),
            defined(event, boom::entry::definition_of(event).unwrap()),
        ));
        objects.push((event, "/actor".to_owned(), actor_of(event)));
    }
    for (event, path, definition) in [
        ("v1.Proposed", "/claim", "claim"),
        ("v1.Proposed", "/claim/history", "history"),
        ("v1.Proposed", "/claim/supersedes", "supersession"),
        ("v1.Proposed", "/claim/origin", "origin"),
        ("v1.Proposed", "/claim/answers", "answer"),
        ("v1.Noted", "/selected", "selected"),
        ("v1.Proposed", "/imported", "imported"),
        ("v1.Proposed", "/attach", "attach"),
        ("v7.Proposed", "/claim", "claim"),
        ("v7.Proposed", "/claim/history", "history"),
        ("v7.Proposed", "/claim/supersedes", "supersession"),
        ("v7.Proposed", "/claim/origin", "origin"),
        ("v7.Proposed", "/claim/answers", "answer"),
        ("v7.Proposed", "/imported", "imported"),
        ("v7.Proposed", "/attach", "attach"),
        ("v8.Proposed", "/claim", "claim"),
        ("v8.Proposed", "/claim/history", "history"),
        ("v8.Proposed", "/claim/supersedes", "supersession"),
        ("v8.Proposed", "/claim/origin", "origin"),
        ("v8.Proposed", "/claim/answers", "answer"),
        (
            "v8.Proposed",
            "/claim/relationship/upstream",
            "upstream_side",
        ),
        (
            "v8.Proposed",
            "/claim/relationship/downstream",
            "downstream_side",
        ),
        ("v8.Proposed", "/claim/relationship/terms", "crossing"),
        ("v8.Proposed", "/imported", "imported"),
        ("v8.Proposed", "/attach", "attach"),
        ("v1.Accepted", "/versions", "named"),
        ("v2.Accepted", "/versions", "named"),
        ("v1.Recorded", "/change", "change"),
        ("v1.Recorded", "/change/files", "change_file"),
        ("v6.IntentProposed", "/intent", "intent"),
        ("v6.IntentProposed", "/intent/split_from", "named"),
        ("v7.IntentAnswered", "/into", "intent"),
        ("v7.IntentAnswered", "/into/split_from", "named"),
    ] {
        objects.push((event, path.to_owned(), defined(event, definition)));
    }
    // The parts of version 7 that this boom neither reads nor writes:
    // it gives a relationship's parts in its claim, and this boom
    // writes each relationship as version 8 does.
    let not_read = [
        ("v7.Proposed", "/claim/pattern"),
        ("v7.Proposed", "/claim/upstream"),
        ("v7.Proposed", "/claim/downstream"),
        ("v7.Proposed", "/claim/terms"),
    ];
    let empty = std::collections::BTreeSet::new();
    for (event, path, definition) in &objects {
        let holding = if path.is_empty() {
            &all[*event]
        } else {
            written.get(&format!("{event} {path}")).unwrap_or(&empty)
        };
        let properties = definition["properties"].as_object().unwrap();
        let required: Vec<&str> = definition["required"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for key in properties.keys() {
            let with = written
                .get(&format!("{event} {path}/{key}"))
                .unwrap_or(&empty);
            if not_read.contains(&(*event, format!("{path}/{key}").as_str())) {
                if !with.is_empty() {
                    missed.push(format!("{event} writes {path}/{key}"));
                }
            } else if with.is_empty() {
                missed.push(format!("{event} never writes {path}/{key}"));
            } else if !required.contains(&key.as_str()) && with == holding {
                missed.push(format!("{event} never leaves out {path}/{key}"));
            }
        }
    }
    assert!(missed.is_empty(), "{}", missed.join("\n"));
    assert_eq!(entries, 3800);
}

/// The JSON Pointer of each object of `value`, at `at`, but those within
/// the `content` of another tool's entry.
fn objects_of(value: &Value, at: &str, found: &mut Vec<String>) {
    match value {
        Value::Object(object) => {
            found.push(at.to_owned());
            for (key, inner) in object {
                if key != "content" {
                    objects_of(inner, &format!("{at}/{key}"), found);
                }
            }
        }
        Value::Array(items) => {
            for (number, inner) in items.iter().enumerate() {
                objects_of(inner, &format!("{at}/{number}"), found);
            }
        }
        _ => {}
    }
}

/// Entries of each act from a seed, each read as it was made from its
/// signed part with a field that boom does not know in one of its objects,
/// for each object, and in all of them; the check of a new entry names
/// that field's place
/// (a-reader-ignores-properties-its-pinned-set-lacks,
/// a-rule-over-every-input-is-one-property-test).
#[test]
fn each_act_reads_past_a_field_at_each_depth() {
    let mut seeded = Seeded(0x0b00_f1e1);
    for which in 0..19 {
        for _ in 0..50 {
            let entry = seeded.entry(which);
            let signed: Value = serde_json::from_str(&entry.signed_part()).unwrap();
            let mut places = Vec::new();
            objects_of(&signed, "", &mut places);
            let brought = [json!("blue"), Value::Null, json!({ "of": [1] })];
            let mut in_each = signed.clone();
            for place in &places {
                let value = &brought[seeded.below(3) as usize];
                let mut in_one = signed.clone();
                for whole in [&mut in_one, &mut in_each] {
                    whole.pointer_mut(place).unwrap()["brought_later"] = value.clone();
                }
                let in_one = in_one.to_string();
                assert_eq!(
                    boom::entry::Entry::parse(&in_one).as_ref(),
                    Ok(&entry),
                    "{in_one}"
                );
                let event = *events_holding(&entry).last().unwrap();
                assert_eq!(
                    boom::entry::fields_not_known(event, &in_one),
                    [format!("{place}/brought_later")],
                    "{in_one}"
                );
            }
            let in_each = in_each.to_string();
            assert_eq!(boom::entry::Entry::parse(&in_each), Ok(entry), "{in_each}");
        }
    }
}

/// The signed part of an accept as a boom wrote it before entries named their rule set, with no
/// `rules` and its version named by `name` and `version`, holds to
/// `accepted_entry`.
#[test]
fn an_accept_of_rule_set_0() {
    let signed = r#"{"format":"boom-entry/1","act":"accepted","at":1763424700,"actor":{"person":"ada"},"name":"money-has-currency","version":"5d1c3b2a9f8e"}"#;
    let entry = boom::entry::Entry::parse(signed).unwrap();
    assert_eq!(entry.rules, 0);
    assert_eq!(
        entry.act,
        boom::entry::Act::accepted("money-has-currency", "5d1c3b2a9f8e")
    );
    assert_eq!(
        boom::entry::held_to_definition("v1.Accepted", signed),
        Ok(())
    );
}

/// The `signed` of each example of each event's file holds to the
/// definition of its event's entry.
#[test]
fn each_events_example() {
    let mut held = 0;
    for event in boom::entry::EVENT_NAMES {
        let examples = event_file(event)["examples"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(!examples.is_empty(), "{event} gives no example");
        for example in examples {
            let signed = example["signed"].as_str().unwrap();
            boom::entry::held_to_definition(event, signed)
                .unwrap_or_else(|why| panic!("the example of {event}: {why}"));
            held += 1;
        }
    }
    assert!(held >= 10);
}

/// The signed part of ada's note of rule set 5 on the statement of a
/// version, holding `selected`, as another program writes it, one JSON
/// object.
fn note(selected: Value) -> Value {
    json!({
        "format": "boom-entry/1",
        "act": "noted",
        "at": 1_763_424_700,
        "rules": 5,
        "actor": { "person": "ada" },
        "name": "money-has-currency",
        "version": "aaaaaaaaaaaa",
        "paragraph": 0,
        "fingerprint": "bbbbbbbbbbbb",
        "words": "Say which currency.",
        "selected": selected,
    })
}

/// The signed part of a note of rule set 5 on a statement that holds
/// selected words, with the words before and after them, holds to
/// `noted_entry`.
#[test]
fn a_note_of_rule_set_5_on_a_statement_with_selected_words() {
    let signed = note(json!({
        "words": "names",
        "before": "Every amount ",
        "after": " its currency.",
    }))
    .to_string();
    assert_eq!(boom::entry::held_to_definition("v1.Noted", &signed), Ok(()));
    let entry = boom::entry::Entry::parse(&signed).unwrap();
    assert!(matches!(
        entry.act,
        boom::entry::Act::Noted {
            paragraph: 0,
            selected: Some(_),
            ..
        }
    ));
}

/// The signed part of chuck's send of `notes` under rule set `rules`, as
/// another program writes it, one JSON object.
fn send(rules: u32, notes: &[&str]) -> Value {
    json!({
        "format": "boom-entry/1",
        "act": "sent",
        "at": 1_763_424_800,
        "rules": rules,
        "actor": { "person": "chuck" },
        "notes": notes,
    })
}

/// The signed part of a send of rule set 6 of chuck that names two notes
/// holds to `sent_entry`.
#[test]
fn a_send_of_rule_set_6() {
    let signed = send(6, &["1a2b3c4d5e6f", "0f0f0f0f0f0f"]).to_string();
    assert_eq!(boom::entry::held_to_definition("v1.Sent", &signed), Ok(()));
    let entry = boom::entry::Entry::parse(&signed).unwrap();
    assert_eq!(entry.rules, 6);
    assert_eq!(boom::entry::event_name(entry.act.name()), "v1.Sent");
}

/// The signed part of ada's removal of bo's key under rule set 8, as
/// another program writes it, one JSON object.
fn key_removal() -> Value {
    json!({
        "format": "boom-entry/1",
        "act": "key_removed",
        "at": 1_763_424_900,
        "rules": 8,
        "actor": { "person": "ada" },
        "read_up_to": { "number": 1, "head": "0".repeat(64) },
        "signers_last_act": null,
        "person": "bo",
        "key": "sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIqKFKLWXjWnLjbnfDrgZD7Vl5tYAI2CHLMRP+M3Ty7AAAAABHNzaDo=",
    })
}

/// The signed part of an agent's withdrawal of `versions`, as another
/// program writes it, one JSON object.
pub(super) fn withdrawal(versions: &[(&str, &str)]) -> Value {
    serde_json::json!({
        "format": "boom-entry/1",
        "act": "withdrawn",
        "at": 1_763_424_700,
        "rules": boom::judge::RULES,
        "actor": { "agent": { "provenance": "run-1" } },
        "versions": versions
            .iter()
            .map(|(name, version)| serde_json::json!({ "name": name, "version": version }))
            .collect::<Vec<_>>(),
        "reason": "A duplicate.",
    })
}

/// Brings the event `name` whose signed part is `signed` as the sync brings
/// what another program committed, since boom's own commit refuses a field
/// that it does not know, and gives the entry as `boom log --json` gives it.
fn committed_by_another_program(place: &super::support::Place, name: &str, signed: &str) -> Value {
    let mut event = boom::entry::Event::of(signed, None, &[]);
    event.name = name.to_owned();
    place.synced_by_hand(&[event]);
    place.log().pop().unwrap()
}

/// A store held alone refuses to commit a withdrawal one of whose
/// `versions` holds a field `colour`, naming the event and the field's
/// place and no part of its value, and no row changes.
#[test]
fn a_field_that_boom_does_not_know_is_refused_at_a_commit() {
    let place = super::support::Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let rows = place.rows();
    let mut signed = withdrawal(&[("money-has-currency", &version)]);
    signed["versions"][0]["colour"] = Value::String("ultramarine".to_owned());
    let event = boom::entry::Event::of(&signed.to_string(), None, &[]);
    let refused = place.opened().commit_events(&[event]).unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(
        why,
        "the event v1.Withdrawn holds a field that boom does not know in its entry, /signed: /versions/0/colour"
    );
    assert_eq!(place.rows(), rows);
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

/// A `v1.Withdrawn` event whose signed part holds a field `colour`, committed by another
/// program, counts, and its signed part fails `withdrawn_entry` at its
/// root by `additionalProperties`.
#[test]
fn a_field_that_the_entry_does_not_name() {
    let place = super::support::Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let mut signed = withdrawal(&[("money-has-currency", &version)]);
    signed["colour"] = Value::String("blue".to_owned());
    let signed = signed.to_string();
    let logged = committed_by_another_program(&place, "v1.Withdrawn", &signed);
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(logged["signed"], signed.as_str());
    assert_eq!(place.status("money-has-currency", &version), "withdrawn");
    assert_eq!(
        boom::entry::held_to_definition("v1.Withdrawn", &signed),
        Err(
            "its signed part does not hold to withdrawn_entry: its root fails `additionalProperties`"
                .to_owned()
        )
    );
}

/// One case for each kind of signed part that boom refuses for its form, each committed by
/// another program, each a withdrawal or, for a round, a reject of rule
/// set 4 made from one, or a note, a send or a key's removal; boom counts each entry for nothing, and each signed
/// part fails its entry's definition at the places and by the keywords
/// that the row gives. A withdrawal of the same versions in its own form,
/// committed after them, counts.
#[test]
fn each_refusal_of_a_signed_parts_form() {
    struct Case {
        what: &'static str,
        event: &'static str,
        change: fn(&mut Value),
        boom_says: &'static str,
        definition_says: &'static str,
    }
    let cases = [
        Case {
            what: "a field that it lacks",
            event: "v1.Withdrawn",
            change: |signed| {
                signed.as_object_mut().unwrap().remove("reason");
            },
            boom_says: "missing field `reason`",
            definition_says: "its root fails `required`",
        },
        Case {
            what: "a field that it lacks beside one that boom does not know",
            event: "v1.Withdrawn",
            change: |signed| {
                signed.as_object_mut().unwrap().remove("reason");
                signed["colour"] = Value::String("blue".to_owned());
            },
            boom_says: "missing field `reason`",
            definition_says: "its root fails `additionalProperties`, its root fails `required`",
        },
        Case {
            what: "a field of another type",
            event: "v1.Withdrawn",
            change: |signed| signed["at"] = Value::String("yesterday".to_owned()),
            boom_says: "invalid type: string \"yesterday\"",
            definition_says: "/at fails `type`",
        },
        Case {
            what: "another format",
            event: "v1.Withdrawn",
            change: |signed| signed["format"] = Value::String("boom-entry/2".to_owned()),
            boom_says: "its format is boom-entry/2",
            definition_says: "/format fails `const`",
        },
        Case {
            what: "an act that is not its event's",
            event: "v1.Withdrawn",
            change: |signed| signed["act"] = Value::String("rejected".to_owned()),
            boom_says: "is not its act's",
            definition_says: "/act fails `const`",
        },
        Case {
            what: "selected words with no words",
            event: "v1.Noted",
            change: |signed| *signed = note(json!({ "words": "", "before": "", "after": "." })),
            boom_says: "selected words hold one word or more",
            definition_says: "/selected/words fails `minLength`",
        },
        Case {
            what: "words before of more than 32 characters",
            event: "v1.Noted",
            change: |signed| {
                *signed = note(json!({ "words": "status", "before": "x".repeat(33), "after": "" }));
            },
            boom_says: "the words before selected words hold 32 characters or fewer",
            definition_says: "/selected/before fails `maxLength`",
        },
        Case {
            what: "a send that names a note of another form",
            event: "v1.Sent",
            change: |signed| *signed = send(boom::judge::RULES, &["note-1"]),
            boom_says:
                "a send names each note by its name, 12 hexadecimal characters: note-1 is not",
            definition_says: "/notes/0 fails `pattern`",
        },
        Case {
            what: "a round that is not one",
            event: "v1.Rejected",
            change: |signed| {
                signed["act"] = Value::String("rejected".to_owned());
                signed["actor"] = serde_json::json!({ "person": "ada" });
                signed["round"] = Value::String("later".to_owned());
            },
            boom_says: "unknown variant `later`",
            definition_says: "/round fails `enum`",
        },
        Case {
            what: "a key's removal that lacks its key",
            event: "v2.KeyRemoved",
            change: |signed| {
                *signed = key_removal();
                signed.as_object_mut().unwrap().remove("key");
            },
            boom_says: "missing field `key`",
            definition_says: "its root fails `required`",
        },
    ];
    let place = super::support::Place::new();
    place.made();
    let first = place.proposed("money-has-currency", "Every amount names its currency.");
    let second = place.proposed("refund-within-payment", "A refund is part of its payment.");
    let versions = [
        ("money-has-currency", first.as_str()),
        ("refund-within-payment", second.as_str()),
    ];
    let mut failures = Vec::new();
    for case in &cases {
        let mut signed = withdrawal(&versions);
        (case.change)(&mut signed);
        let signed = signed.to_string();
        let logged = committed_by_another_program(&place, case.event, &signed);
        let reason = logged["reason"].as_str().unwrap_or_default();
        if logged["counted"] != false || !reason.contains(case.boom_says) {
            failures.push(format!(
                "{}: boom counts it {} for {reason:?}, not for {:?}",
                case.what, logged["counted"], case.boom_says
            ));
        }
        let refused = boom::entry::held_to_definition(case.event, &signed);
        let definition = boom::entry::definition_of(case.event).unwrap();
        let expected = Err(format!(
            "its signed part does not hold to {definition}: {}",
            case.definition_says
        ));
        if refused != expected {
            failures.push(format!(
                "{}: its definition says {refused:?}, not {expected:?}",
                case.what
            ));
        }
    }
    let own = withdrawal(&versions).to_string();
    assert_eq!(
        boom::entry::held_to_definition("v1.Withdrawn", &own),
        Ok(())
    );
    let logged = committed_by_another_program(&place, "v1.Withdrawn", &own);
    assert_eq!(logged["counted"], true, "{logged}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A proposal of an invariant by an agent, of the newest rule set, whose claim
/// names `intents`.
fn naming_intents(intents: &[String]) -> boom::entry::Entry {
    let mut claim = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "each-order-ships-in-a-day",
        "Each order ships within a day.",
        Vec::new(),
        None,
        None,
        None,
    );
    claim.intents = intents.to_vec();
    claim.version = claim.fingerprint(None);
    boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    }
}

/// A `v1.Proposed` event whose claim names `intents`, committed by
/// another program, counts for nothing: a version that names its intents
/// is a `v5.Proposed`.
#[test]
fn a_version_that_names_its_intents_in_version_1() {
    let place = super::support::Place::new();
    place.made();
    let signed = naming_intents(&["orders-ship-in-a-day@0123456789ab".to_owned()]).signed_part();
    let logged = committed_by_another_program(&place, "v1.Proposed", &signed);
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("a version that names its intents is a v5.Proposed"),
        "{reason}"
    );
}

/// The one event that `boom propose context payments` with `extra` adds to
/// the store: its name and its signed part.
fn payments_proposed(place: &super::support::Place, extra: &[&str]) -> (String, Value) {
    let before = events_of(place).len();
    let mut args = vec![
        "propose",
        "context",
        "payments",
        "Payments charges a customer's card and refunds it.",
        "--path",
        "shop:src/payments/**",
    ];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    place.json(&args);
    let mut events = events_of(place);
    assert_eq!(events.len(), before + 1);
    let (_, name, args) = events.pop().unwrap();
    let signed = args["signed"].as_str().unwrap();
    assert_eq!(boom::entry::held_to_definition(&name, signed), Ok(()));
    (name, serde_json::from_str(signed).unwrap())
}

/// A context proposed with a tier is one new event, a `v8.Proposed` whose
/// signed part holds to version 8's `proposed_entry`.
/// A store with ada, the intent `orders-ship-in-a-day` proposed by an
/// agent, and two accepted invariants of `shop`, each `<name>@<version>`;
/// gives ada's key and the two.
fn two_accepted(place: &super::support::Place) -> (String, [String; 2]) {
    let ada = place.made();
    place.json(&[
        "intent",
        "propose",
        "orders-ship-in-a-day",
        "Each order ships in a day.",
        "--provenance",
        "run-1",
    ]);
    let claims = [
        ("no-refund-over-the-total", "No refund is over the total."),
        ("a-refund-names-its-payment", "A refund names its payment."),
    ]
    .map(|(name, words)| {
        let version = place.proposed(name, words);
        place.accepted(name, &version, &ada);
        format!("{name}@{version}")
    });
    (ada, claims)
}

/// The claim that the signed part of the store's last event holds, and
/// the event's name.
fn last_proposal(place: &super::support::Place) -> (String, Value) {
    let (_, name, args) = events_of(place).pop().unwrap();
    let signed: Value = serde_json::from_str(args["signed"].as_str().unwrap()).unwrap();
    (name, signed["claim"].clone())
}

/// `boom supersede` of an accepted invariant commits one event,
/// `v8.Proposed`, whose `supersedes` is a list of one.
#[test]
fn version_8_one_claim_superseded() {
    let place = super::support::Place::new();
    let (_, [total, _]) = two_accepted(&place);
    let before = events_of(&place).len();
    place.json(&[
        "supersede",
        "no-refund-over-the-total",
        "refund-within-payment",
        "A refund is within its payment.",
        "--reason",
        "It follows.",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(events_of(&place).len(), before + 1);
    let (name, claim) = last_proposal(&place);
    assert_eq!(name, "v8.Proposed");
    assert_eq!(
        claim["supersedes"],
        json!([{"claim": total, "reason": "It follows."}])
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "proposed");
    assert_eq!(logged["counted"], true, "{logged}");
}

/// A version with `--supersedes` two times and `--intent` is one
/// `v8.Proposed` that holds both.
#[test]
fn version_8_a_supersession_that_names_its_intents() {
    let place = super::support::Place::new();
    let (_, [total, names]) = two_accepted(&place);
    let before = events_of(&place).len();
    place.json(&[
        "propose",
        "invariant",
        "refund-within-payment",
        "A refund is within its payment.",
        "--supersedes",
        &format!("{total}=It follows."),
        "--supersedes",
        &format!("{names}=The payment bounds it."),
        "--intent",
        "orders-ship-in-a-day",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(events_of(&place).len(), before + 1);
    let (name, claim) = last_proposal(&place);
    assert_eq!(name, "v8.Proposed");
    assert_eq!(claim["supersedes"].as_array().unwrap().len(), 2, "{claim}");
    assert_eq!(claim["intents"].as_array().unwrap().len(), 1, "{claim}");
}

/// Entries of versions that supersede one to six claims, from a seed, each
/// field that may be left out both written and left out: each is a
/// `v8.Proposed`, and its signed part holds to version 8's
/// `proposed_entry` and reads back as it was.
#[test]
fn version_8_every_supersession_that_boom_writes() {
    let mut seeded = Seeded(0x0b00_8e17);
    let mut lengths = std::collections::BTreeSet::new();
    let (mut written, mut left_out) = (
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    );
    for at in 0..300 {
        let mut claim = seeded.proposal();
        claim
            .origin
            .retain(|origin| !matches!(origin, boom::claim::Origin::Elaboration { .. }));
        // A seeded tier or relationship stays: each is a `v8.Proposed` too.
        let claims = 1 + at % 6;
        lengths.insert(claims);
        claim.supersedes = Some(boom::claim::Supersedes::List(
            (0..claims).map(|_| seeded.supersession(true)).collect(),
        ));
        let entry = boom::entry::Entry {
            at: 1_763_424_600,
            rules: boom::judge::RULES,
            read: None,
            actor: seeded.actor(),
            act: boom::entry::Act::Proposed {
                claim: Box::new(claim),
                imported: seeded.some(|s| Box::new(s.imported())),
                attach: None,
                correlation: None,
            },
        };
        let signed = entry.signed_part();
        let event = boom::entry::Event::of(&signed, None, &[]);
        assert_eq!(event.name, "v8.Proposed");
        assert_eq!(
            boom::entry::held_to_definition("v8.Proposed", &signed),
            Ok(()),
            "{signed}"
        );
        assert_eq!(boom::entry::Entry::parse(&signed), Ok(entry));
        let value: Value = serde_json::from_str(&signed).unwrap();
        for field in [
            "scenarios",
            "images",
            "replaces",
            "paths",
            "history",
            "source",
            "changes",
            "origin",
            "intents",
            "includes",
            "answers",
            "view",
            "narratives",
            "cause",
        ] {
            if value["claim"].get(field).is_some() {
                written.insert(field);
            } else {
                left_out.insert(field);
            }
        }
    }
    assert_eq!(lengths.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6]);
    assert_eq!(written.len(), 14, "{written:?}");
    assert_eq!(left_out.len(), 14, "{left_out:?}");
}
#[test]
fn version_8_a_context_with_a_tier() {
    let place = super::support::Place::new();
    place.made();
    let (name, signed) = payments_proposed(&place, &["--planning-tier", "auto"]);
    assert_eq!(name, "v8.Proposed");
    assert_eq!(signed["claim"]["planning_tier"], "auto");
    assert_eq!(place.log().pop().unwrap()["counted"], true);
}

/// A context proposed with a tier and an intent is one new `v8.Proposed`,
/// which holds both.
#[test]
fn version_8_a_context_with_a_tier_and_its_intents() {
    let place = super::support::Place::new();
    place.made();
    place.json(&[
        "intent",
        "propose",
        "orders-ship-in-a-day",
        "Each order ships in a day.",
        "--provenance",
        "run-1",
    ]);
    let (name, signed) = payments_proposed(
        &place,
        &["--testing-tier", "low", "--intent", "orders-ship-in-a-day"],
    );
    assert_eq!(name, "v8.Proposed");
    assert_eq!(signed["claim"]["testing_tier"], "low");
    assert_eq!(signed["claim"]["intents"].as_array().unwrap().len(), 1);
    assert_eq!(place.log().pop().unwrap()["counted"], true);
}

/// A context proposed with no tier and no intent stays a `v1.Proposed`.
#[test]
fn version_8_a_context_with_no_tier() {
    let place = super::support::Place::new();
    place.made();
    let (name, signed) = payments_proposed(&place, &[]);
    assert_eq!(name, "v1.Proposed");
    assert!(!signed.to_string().contains("tier"), "{signed}");
}

/// A `v1.Proposed`, and a `v5.Proposed`, of a context whose claim holds a
/// tier, committed by another program, counts for nothing: a version that
/// gives a tier is a `v8.Proposed`.
#[test]
fn version_8_a_tier_in_version_1() {
    let place = super::support::Place::new();
    place.made();
    let mut entry = naming_intents(&[]);
    entry.act = boom::entry::Act::Proposed {
        claim: Box::new(
            boom::claim::Proposal::context(
                "payments",
                "Payments charges a card.",
                None,
                None,
                &["shop:src/payments/**".to_owned()],
            )
            .giving_tiers(Some(boom::tier::TestingTier::Low), None),
        ),
        imported: None,
        attach: Some(boom::entry::Attach {
            repositories: vec!["shop".to_owned()],
            contexts: Vec::new(),
        }),
        correlation: None,
    };
    let signed = entry.signed_part();
    for name in ["v1.Proposed", "v5.Proposed"] {
        let logged = committed_by_another_program(&place, name, &signed);
        assert_eq!(logged["counted"], false, "{logged}");
        let reason = logged["reason"].as_str().unwrap();
        assert!(
            reason.contains("a version that gives a tier is a v8.Proposed"),
            "{reason}"
        );
    }
    let logged = committed_by_another_program(&place, "v8.Proposed", &signed);
    assert_eq!(logged["counted"], true, "{logged}");
}

/// Where a store speaks version 1 alone, a context with a tier is
/// refused, naming its event, and the store holds the same events.
#[test]
fn a_tier_where_the_store_does_not_speak_version_8() {
    let mut place = super::support::Place::new();
    place.made();
    place.env.store_speaks = super::support::SPEAKS_1;
    let before = events_of(&place);
    let outcome = place.run(&[
        "propose",
        "context",
        "payments",
        "Payments charges a card.",
        "--path",
        "shop:src/payments/**",
        "--testing-tier",
        "low",
        "--provenance",
        "run-1",
    ]);
    assert_ne!(outcome.code, 0, "{outcome:?}");
    assert!(outcome.stderr.contains("v8.Proposed"), "{outcome:?}");
    assert_eq!(events_of(&place), before);
}

/// Where the store does not speak version 8, `boom supersede` is refused,
/// naming the event, and the store holds the same events.
#[test]
fn a_supersession_where_the_store_does_not_speak_version_8() {
    let mut place = super::support::Place::new();
    two_accepted(&place);
    place.env.store_speaks = super::support::SPEAKS_1;
    let before = events_of(&place);
    let outcome = place.run(&[
        "supersede",
        "no-refund-over-the-total",
        "refund-within-payment",
        "A refund is within its payment.",
        "--reason",
        "It follows.",
        "--provenance",
        "run-2",
    ]);
    assert_ne!(outcome.code, 0, "{outcome:?}");
    assert!(outcome.stderr.contains("v8.Proposed"), "{outcome:?}");
    assert_eq!(events_of(&place), before);
}

/// A `v1.Proposed` event whose claim holds a field `colour`, and whose
/// version is another than the fingerprint of the fields that boom knows,
/// as a newer boom would name it with the field under the fingerprint,
/// counts for nothing: boom cannot check what the version names.
#[test]
fn a_version_whose_fingerprint_covers_a_field_that_boom_does_not_know() {
    let place = super::support::Place::new();
    place.made();
    let mut signed: Value =
        serde_json::from_str(&proposal_naming(None, &[]).signed_part()).unwrap();
    signed["claim"]["colour"] = Value::String("blue".to_owned());
    signed["claim"]["version"] = Value::String("0123456789ab".to_owned());
    let logged = committed_by_another_program(&place, "v1.Proposed", &signed.to_string());
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("is not the fingerprint of its content"),
        "{reason}"
    );
}

/// A `v5.Proposed` event of an invariant that names no intent, of rule
/// set 10, committed by another program, counts, and the invariant's
/// version is proposed.
#[test]
fn a_version_of_version_5_that_names_no_intent() {
    let place = super::support::Place::new();
    place.made();
    let entry = naming_intents(&[]);
    let boom::entry::Act::Proposed { claim, .. } = &entry.act else {
        unreachable!("a proposal");
    };
    let version = claim.version.clone();
    let logged = committed_by_another_program(&place, "v5.Proposed", &entry.signed_part());
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(logged["act"], "proposed");
    assert_eq!(
        place.status("each-order-ships-in-a-day", &version),
        "proposed"
    );
    let (_, name, _) = events_of(&place).pop().unwrap();
    assert_eq!(name, "v5.Proposed");
}

/// A `v5.Proposed` event of the kind `relationship`, as the published
/// version 5 gives one, counts for nothing: a relationship is a
/// `v8.Proposed`.
#[test]
fn a_relationship_of_version_5() {
    let place = super::support::Place::new();
    place.made();
    let example = published::file("v5", "Proposed")["examples"][0].clone();
    let signed = example["signed"].as_str().unwrap().to_owned();
    assert!(signed.contains(r#""kind":"relationship""#), "{signed}");
    let logged = committed_by_another_program(&place, "v5.Proposed", &signed);
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("a relationship is a v8.Proposed"),
        "{reason}"
    );
}

/// An agent's proposal of rule set 10 of `claim`, as another program
/// writes it in a `v8.Proposed`, its version the fingerprint of
/// `proposal`'s content.
fn of_version_8(kind: boom::claim::Kind, name: &str) -> Value {
    let mut claim = boom::claim::Proposal::new(
        kind,
        name,
        "A price is held in cents.",
        Vec::new(),
        None,
        None,
        None,
    );
    if kind == boom::claim::Kind::Context {
        claim.paths = vec!["shop:src/**".to_owned()];
        claim.version = claim.fingerprint(None);
    }
    // A context binds the repositories of its globs, as boom writes one.
    let attach = (kind == boom::claim::Kind::Context).then(|| boom::entry::Attach {
        repositories: vec!["shop".to_owned()],
        contexts: Vec::new(),
    });
    let entry = Entry {
        at: 1_763_424_600,
        rules: 10,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach,
            correlation: None,
        },
    };
    serde_json::from_str(&entry.signed_part()).unwrap()
}

/// Commits `signed` as another program's `v8.Proposed`, asserting that it
/// counts for nothing with `words` in its reason.
fn no_v8(signed: &Value, words: &str) {
    let place = super::support::Place::new();
    place.made();
    let logged = committed_by_another_program(&place, "v8.Proposed", &signed.to_string());
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(reason.contains(words), "{words}: {reason}");
}

/// A `v8.Proposed` of a decision with a body, of rule set 10, counts, and
/// the decision's version is proposed.
#[test]
fn version_8_a_decision() {
    let place = super::support::Place::new();
    place.made();
    let text = super::support::DECISION;
    let body = boom::entry::Blob::of(text.as_bytes());
    let claim = boom::claim::Proposal::new(
        boom::claim::Kind::Decision,
        "a-price-is-held-in-cents",
        "A price is held in cents.",
        Vec::new(),
        Some(body.fingerprint.clone()),
        None,
        None,
    );
    let version = claim.version.clone();
    let entry = Entry {
        at: 1_763_424_600,
        rules: 10,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let mut event = boom::entry::Event::of(&entry.signed_part(), None, &[body]);
    event.name = "v8.Proposed".to_owned();
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(
        place.status("a-price-is-held-in-cents", &version),
        "proposed"
    );
    assert_eq!(events_of(&place).pop().unwrap().1, "v8.Proposed");
}

/// A `v8.Proposed` of the kind `example`, as the set gives one, counts for
/// nothing: this boom holds no example.
#[test]
fn version_8_an_example() {
    let file = published::file("v8", "Proposed");
    let signed = file["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|example| -> Value {
            serde_json::from_str(example["signed"].as_str().unwrap()).unwrap()
        })
        .find(|signed| signed["claim"]["kind"] == "example")
        .expect("the set gives an example of the kind `example`");
    no_v8(&signed, "this boom holds no example");
}

/// A `v8.Proposed` of an invariant of rule set 14 that names a correlation
/// id counts, and `boom show` gives the version with that id.
#[test]
fn version_8_a_correlation_id() {
    let mut signed = of_version_8(boom::claim::Kind::Invariant, "a-price-is-in-cents");
    signed["rules"] = json!(14);
    signed["correlation"] = json!(RUN);
    let place = super::support::Place::new();
    place.made();
    let logged = committed_by_another_program(&place, "v8.Proposed", &signed.to_string());
    assert_eq!(logged["counted"], true, "{logged}");
    let version = signed["claim"]["version"].as_str().unwrap();
    let shown = place.show(&format!("a-price-is-in-cents@{version}"));
    assert_eq!(shown["correlation"], RUN, "{shown}");
}

/// The correlation id of an elaboration.
const RUN: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";

/// Commits `signed` as another program's event `name` to a new store, giving
/// the store and the entry as `boom log --json` gives it.
fn alone_in(name: &str, signed: &Value) -> (super::support::Place, Value) {
    let place = super::support::Place::new();
    place.made();
    let logged = committed_by_another_program(&place, name, &signed.to_string());
    (place, logged)
}

/// Asserts that `logged` counts for nothing, with `words` in its reason.
fn for_nothing(logged: &Value, words: &str) {
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(reason.contains(words), "{words}: {reason}");
}

/// A `v7.Proposed` of a decision with a body and a correlation id, of rule
/// set 14, counts, and the decision's version is proposed, with that id.
#[test]
fn version_7_a_decision() {
    let place = super::support::Place::new();
    place.made();
    let body = boom::entry::Blob::of(super::support::DECISION.as_bytes());
    let claim = boom::claim::Proposal::new(
        boom::claim::Kind::Decision,
        "a-price-is-held-in-cents",
        "A price is held in cents.",
        Vec::new(),
        Some(body.fingerprint.clone()),
        None,
        None,
    );
    let target = format!("a-price-is-held-in-cents@{}", claim.version);
    let entry = Entry {
        at: 1_763_424_600,
        rules: 14,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: Some(RUN.to_owned()),
        },
    };
    let mut event = boom::entry::Event::of(&entry.signed_part(), None, &[body]);
    event.name = "v7.Proposed".to_owned();
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    let shown = place.show(&target);
    assert_eq!(shown["status"], "proposed", "{shown}");
    assert_eq!(shown["correlation"], RUN, "{shown}");
}

/// A `v7.Proposed` of an invariant that names no correlation id counts, and
/// its version has none.
#[test]
fn version_7_with_no_correlation_id() {
    let signed = of_version_8(boom::claim::Kind::Invariant, "a-price-is-in-cents");
    let (place, logged) = alone_in("v7.Proposed", &signed);
    assert_eq!(logged["counted"], true, "{logged}");
    let version = signed["claim"]["version"].as_str().unwrap();
    let shown = place.show(&format!("a-price-is-in-cents@{version}"));
    assert_eq!(shown["correlation"], Value::Null, "{shown}");
}

/// A `v7.Proposed` of the kind `relationship`, in the form that version 5
/// gives one, counts for nothing: a relationship is a `v8.Proposed`.
#[test]
fn version_7_a_relationship() {
    let example = published::file("v5", "Proposed")["examples"][0].clone();
    let signed: Value = serde_json::from_str(example["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["claim"]["kind"], "relationship");
    let (_, logged) = alone_in("v7.Proposed", &signed);
    for_nothing(&logged, "a relationship is a v8.Proposed");
}

/// A `v1.Proposed` and a `v5.Proposed` of an invariant that names a
/// correlation id each count for nothing, and the reason names the events
/// that hold one.
#[test]
fn version_7_or_8_alone_holds_a_correlation_id() {
    for name in ["v1.Proposed", "v5.Proposed"] {
        let mut signed = of_version_8(boom::claim::Kind::Invariant, "a-price-is-in-cents");
        signed["rules"] = json!(14);
        signed["correlation"] = json!(RUN);
        let (_, logged) = alone_in(name, &signed);
        for_nothing(
            &logged,
            "a version with a correlation id is a v7.Proposed or a v8.Proposed",
        );
    }
}

/// A `v7.Proposed` whose correlation id is empty, and one whose id has 129
/// characters, each brought by the sync, count for nothing.
#[test]
fn version_7_an_id_out_of_its_length() {
    for id in [String::new(), "é".repeat(129)] {
        let mut signed = of_version_8(boom::claim::Kind::Invariant, "a-price-is-in-cents");
        signed["rules"] = json!(14);
        signed["correlation"] = json!(id);
        let place = super::support::Place::new();
        place.made();
        let mut event = boom::entry::Event::of(&signed.to_string(), None, &[]);
        event.name = "v7.Proposed".to_owned();
        place.brought(&[(event.name.as_str(), event.args())]);
        let logged = place.log().pop().unwrap();
        for_nothing(&logged, "a correlation id has 1 to 128 characters");
    }
}

/// The context `payments` as [`of_version_8`] gives it, of the rule set
/// `rules`, whose claim holds `word` in `tier`, and its version, the
/// fingerprint of its content with the tier.
fn with_a_tier(rules: u32, tier: &str, word: &str) -> (Value, String) {
    let mut signed = of_version_8(boom::claim::Kind::Context, "payments");
    signed["rules"] = json!(rules);
    signed["claim"][tier] = json!(word);
    let mut entry = Entry::parse(&signed.to_string()).unwrap();
    let Act::Proposed { claim, .. } = &mut entry.act else {
        unreachable!("a proposal");
    };
    claim.version = claim.fingerprint(None);
    let version = claim.version.clone();
    (serde_json::from_str(&entry.signed_part()).unwrap(), version)
}

/// A `v8.Proposed` of a context of rule set 16 that names a testing tier
/// counts, and so does one that names a planning tier: `boom show` gives
/// the tier that each names, and null for the other.
#[test]
fn version_8_a_contexts_testing_tier_and_planning_tier() {
    for (tier, word, other) in [
        ("testing_tier", "critical", "planning_tier"),
        ("planning_tier", "manual", "testing_tier"),
    ] {
        let (signed, version) = with_a_tier(16, tier, word);
        let (place, logged) = alone_in("v8.Proposed", &signed);
        assert_eq!(logged["counted"], true, "{logged}");
        let shown = place.show(&format!("payments@{version}"));
        assert_eq!(shown["status"], "proposed", "{shown}");
        assert_eq!(shown[tier], word, "{shown}");
        assert_eq!(shown[other], Value::Null, "{shown}");
    }
}

/// A `v8.Proposed` of a context of rule set 15 that names either tier
/// counts for nothing, and one that names none counts.
#[test]
fn version_8_a_tier_of_rule_set_15() {
    for (tier, word) in [("testing_tier", "critical"), ("planning_tier", "manual")] {
        let (signed, _) = with_a_tier(15, tier, word);
        no_v8(&signed, "a context gives its tiers from rule set 16");
    }
    let mut signed = of_version_8(boom::claim::Kind::Context, "payments");
    signed["rules"] = json!(15);
    let (_, logged) = alone_in("v8.Proposed", &signed);
    assert_eq!(logged["counted"], true, "{logged}");
}

/// A `v8.Proposed` of a context whose tier is null, or a word that is no
/// tier, counts for nothing.
#[test]
fn version_8_a_tier_that_is_none() {
    for tier in ["testing_tier", "planning_tier"] {
        for given in [Value::Null, json!("strict")] {
            let mut signed = of_version_8(boom::claim::Kind::Context, "payments");
            signed["rules"] = json!(16);
            signed["claim"][tier] = given;
            let place = super::support::Place::new();
            place.made();
            let mut event = boom::entry::Event::of(&signed.to_string(), None, &[]);
            event.name = "v8.Proposed".to_owned();
            place.brought(&[(event.name.as_str(), event.args())]);
            let logged = place.log().pop().unwrap();
            assert_eq!(logged["counted"], false, "{logged}");
        }
    }
}

/// A `v8.Proposed` of rule set 16 that another program commits, whose
/// `supersedes` names two accepted claims, each with a reason, counts, and
/// `boom show` gives both.
#[test]
fn version_8_a_list_of_superseded_claims() {
    let place = super::support::Place::new();
    let (_, two) = two_accepted(&place);
    let mut entry = naming_intents(&[]);
    entry.rules = 16;
    let boom::entry::Act::Proposed { claim, .. } = &mut entry.act else {
        unreachable!("a proposal");
    };
    claim.supersedes = Some(boom::claim::Supersedes::List(
        two.iter()
            .map(|target| boom::claim::Supersession {
                claim: target.clone(),
                reason: Some("It follows.".to_owned()),
            })
            .collect(),
    ));
    claim.version = claim.fingerprint(None);
    let target = format!("{}@{}", claim.name, claim.version);
    let logged = committed_by_another_program(&place, "v8.Proposed", &entry.signed_part());
    assert_eq!(logged["counted"], true, "{logged}");
    let shown = place.show(&target);
    let given: Vec<String> = shown["supersedes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            assert_eq!(one["reason"], "It follows.", "{shown}");
            format!(
                "{}@{}",
                one["claim"].as_str().unwrap(),
                one["version"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(given, two);
}

/// Ada's proposal of a version that supersedes two accepted claims, each
/// of whose supersessions holds a field `by` that boom does not know, signed
/// whole by her key. Brought by the sync, it counts as the same entry
/// without the fields, and `boom log --json` gives the signed part as
/// written. Without the signature of those bytes it counts for nothing, and
/// boom commits no such event, naming each field's place.
#[test]
fn version_8_a_list_with_a_field_that_boom_does_not_know() {
    let proposal = |place: &super::support::Place| {
        let (ada, two) = two_accepted(place);
        let mut entry = naming_intents(&[]);
        entry.actor = boom::entry::Actor::Person("ada".to_owned());
        entry.read = Some(place.opened().reading("ada").unwrap());
        let Act::Proposed { claim, .. } = &mut entry.act else {
            unreachable!("a proposal");
        };
        claim.supersedes = Some(boom::claim::Supersedes::List(
            two.iter()
                .map(|target| boom::claim::Supersession {
                    claim: target.clone(),
                    reason: Some("It follows.".to_owned()),
                })
                .collect(),
        ));
        claim.version = claim.fingerprint(None);
        let target = format!("{}@{}", claim.name, claim.version);
        let without = entry.signed_part();
        let mut signed: Value = serde_json::from_str(&without).unwrap();
        for at in 0..2 {
            signed["claim"]["supersedes"][at]["by"] = json!("ultramarine");
        }
        let signature = |signed: &str| {
            place
                .keys
                .sign_with(std::path::Path::new(&ada), "boom", signed.as_bytes())
        };
        let signed = signed.to_string();
        let whole = signature(&signed);
        (target, two, signed, whole, signature(&without))
    };

    let place = super::support::Place::new();
    let (target, two, signed, whole, _) = proposal(&place);
    let event = boom::entry::Event::of(&signed, Some(&whole), &[]);
    assert_eq!(event.name, "v8.Proposed");
    let rows = place.rows();
    let refused = place
        .opened()
        .commit_events(std::slice::from_ref(&event))
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    for named in [
        "v8.Proposed",
        "/claim/supersedes/0/by",
        "/claim/supersedes/1/by",
    ] {
        assert!(why.contains(named), "{named}: {why}");
    }
    assert!(!why.contains("ultramarine"), "{why}");
    assert_eq!(place.rows(), rows);

    place.synced_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(logged["signed"], signed.as_str());
    let shown = place.show(&target);
    assert_eq!(shown["status"], "proposed", "{shown}");
    let given: Vec<String> = shown["supersedes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            format!(
                "{}@{}",
                one["claim"].as_str().unwrap(),
                one["version"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(given, two);

    // The signature of the entry without the fields is none of these bytes.
    let place = super::support::Place::new();
    let (_, _, signed, _, short) = proposal(&place);
    place.synced_by_hand(&[boom::entry::Event::of(&signed, Some(&short), &[])]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
}

/// A version that supersedes, proposed with `BOOM_CORRELATION` set, is one
/// `v8.Proposed` that holds both.
#[test]
fn version_8_a_supersession_with_a_correlation_id() {
    let mut place = super::support::Place::new();
    let (_, [total, _]) = two_accepted(&place);
    place.env.boom_correlation = Some(RUN.into());
    let answer = place.json(&[
        "propose",
        "invariant",
        "refund-within-payment",
        "A refund is within its payment.",
        "--supersedes",
        &format!("{total}=It follows."),
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["status"], "proposed", "{answer}");
    let (_, name, args) = events_of(&place).pop().unwrap();
    assert_eq!(name, "v8.Proposed");
    let signed: Value = serde_json::from_str(args["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["correlation"], RUN);
    assert_eq!(
        signed["claim"]["supersedes"],
        json!([{"claim": total, "reason": "It follows."}])
    );
}

/// An agent's proposal of a relationship between two accepted contexts
/// commits one event, `v8.Proposed`, whose entry counts.
#[test]
fn version_8_a_relationships_event() {
    let place = super::support::Place::new();
    super::relationships::two_contexts(&place);
    let before = events_of(&place).len();
    super::relationships::proposed(&place, "checkout-buys-from-catalog", &[]);
    let events = events_of(&place);
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().1, "v8.Proposed");
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "proposed");
    assert_eq!(logged["counted"], true, "{logged}");
}

/// An agent's proposal of an invariant with `--intent` commits one event,
/// `v5.Proposed`, whose entry counts.
#[test]
fn a_version_that_names_its_intents() {
    let place = super::support::Place::new();
    let ada = place.made();
    let intent = place.json(&[
        "intent",
        "propose",
        "orders-ship-in-a-day",
        "Each order ships within a day.",
        "--key",
        &ada,
    ]);
    let before = events_of(&place).len();
    place.json(&[
        "propose",
        "invariant",
        "each-order-ships-in-a-day",
        "Each order ships within a day of its payment.",
        "--intent",
        &format!(
            "orders-ship-in-a-day@{}",
            intent["version"].as_str().unwrap()
        ),
        "--provenance",
        "run-1",
    ]);
    let events = events_of(&place);
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().1, "v5.Proposed");
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "proposed");
    assert_eq!(logged["counted"], true, "{logged}");
}

/// The fingerprint of the content of the set's example of a
/// `v6.IntentProposed`: the JSON of its name, its base, its subject and
/// its body. The example's own version is the set's illustration, not
/// the fingerprint of its content.
#[test]
fn the_fingerprint_of_the_published_examples_content() {
    let file = published::file("v6", "IntentProposed");
    let signed = file["examples"][0]["signed"].as_str().unwrap();
    let Act::IntentProposed { intent } = Entry::parse(signed).unwrap().act else {
        panic!("the example is an intent's proposal");
    };
    assert_eq!(intent.name, "checkout-in-under-a-minute");
    assert_eq!(boom_judge::intent::fingerprint(&intent), "0cd62aa89429");
    let version = boom_judge::intent::version(
        &intent.name,
        intent.base.clone(),
        &intent.subject,
        intent.body.clone(),
        None,
    );
    assert_eq!(version.version, "0cd62aa89429");
}

/// boom's lists of fields say of each event of the generated Rust, and of
/// each event of the pinned set, what its signed part, its signature and the
/// bytes of its blobs hold, and name no event that the Rust lacks: an event
/// that a later set adds fails this until it has its reading.
#[test]
fn each_event_has_a_reading_of_its_fields() {
    use boom::ledger::{BYTES, IDENTIFIERS, SIGNATURE, SIGNED, WRITTEN};

    let mut of_the_set = Vec::new();
    for version in std::fs::read_dir(published::store()).unwrap() {
        let version = version.unwrap();
        if !version.file_type().unwrap().is_dir() {
            continue;
        }
        let number = version.file_name().into_string().unwrap();
        for file in std::fs::read_dir(version.path()).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            match file.strip_suffix(".schema.json") {
                Some("shared") | None => {}
                Some(name) => of_the_set.push(format!("{number}.{name}")),
            }
        }
    }
    of_the_set.sort();
    let mut names: Vec<String> = boom::events::NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    names.sort();
    assert_eq!(names, of_the_set);

    let mut wrong = Vec::new();
    for name in boom::events::NAMES {
        let read = |list: &[(&str, &str)], field: &str| {
            list.iter()
                .filter(|listed| **listed == (*name, field))
                .count()
        };
        if read(WRITTEN, SIGNED) + read(IDENTIFIERS, SIGNED) != 1 {
            wrong.push(format!("{name}{SIGNED} is not in one list, one time"));
        }
        for field in [SIGNATURE, BYTES] {
            if read(IDENTIFIERS, field) != 1 || read(WRITTEN, field) != 0 {
                wrong.push(format!("{name}{field} is not an identifier, one time"));
            }
        }
    }
    for (name, field) in WRITTEN.iter().chain(IDENTIFIERS) {
        if !boom::events::NAMES.contains(name) {
            wrong.push(format!("{name}{field} is of an event that the Rust lacks"));
        }
        if ![SIGNED, SIGNATURE, BYTES].contains(field) {
            wrong.push(format!("{name}{field} is a field that no event has"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
