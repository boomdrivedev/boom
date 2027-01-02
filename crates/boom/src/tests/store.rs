//! The drive's store, its tables, its writers and its blobs.

use super::support;

use support::{path_arg, Place};

// A store for each drive on the machine

#[test]
fn the_default_store_is_under_xdg_data_home() {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let outcome = place.run_bare(&["init", "--person", "ada", "--key", &ada, "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let expected = place.dir.path().join("data/boom/stores/boom_local");
    assert!(expected.join("eventlog.db").is_file());
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["store"], expected.to_str().unwrap());
    assert!(!place.dir.path().join("home").exists());
    assert!(!place.store.exists());
}

/// The machine keeps a store for each drive: where `XDG_DATA_HOME` is
/// unset or empty, the store is under `~/.local/share/`.
#[test]
fn the_default_store_falls_back_to_local_share() {
    for unset in [None, Some(std::path::PathBuf::new())] {
        let mut place = Place::new();
        place.env.xdg_data_home = unset;
        let ada = place.key("ada", 1);
        let outcome = place.run_bare(&["init", "--person", "ada", "--key", &ada, "--json"]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        let expected = place
            .dir
            .path()
            .join("home/.local/share/boom/stores/boom_local");
        assert!(expected.join("eventlog.db").is_file(), "{outcome:?}");
        let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
        assert_eq!(answer["store"], expected.to_str().unwrap());
        assert!(!place.dir.path().join("data").exists());
    }
}

/// A command that holds the store alone refuses, with weir's words, an
/// event that holds to its schema and that the cloud would refuse, and
/// commits nothing.
#[test]
fn an_event_that_the_cloud_would_refuse_is_refused_alone() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let refused = place
        .opened()
        .commit_events(&[super::events::past_the_cap()])
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        why.contains("v1.Withdrawn") && why.contains("its one message of the sync would be"),
        "{why}"
    );
    assert!(why.contains("past the cap of 900000 bytes"), "{why}");
    assert_eq!(place.rows(), rows);
}

#[test]
fn a_store_named_outright_is_used_and_nothing_else_made() {
    let place = Place::new();
    place.made();
    assert!(place.store_folder().join("eventlog.db").is_file());
    let log = place.run(&["log"]);
    assert_eq!(log.code, 0, "{log:?}");
    assert!(!place.dir.path().join("data").exists());
    assert!(!place.dir.path().join("home").exists());
    let mut made: Vec<String> = std::fs::read_dir(place.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    made.sort();
    assert_eq!(made, ["boom", "keys"]);
    let stores: Vec<String> = std::fs::read_dir(place.store.join("stores"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(stores, ["boom_local"]);
}

#[test]
fn a_drive_named_is_its_own_store() {
    let mut place = Place::new();
    let ada = place.key("ada", 1);
    let store = place.store_arg();
    let init = place.run_bare(&[
        "init", "--person", "ada", "--key", &ada, "--store", &store, "--drive", "d-1",
    ]);
    assert_eq!(init.code, 0, "{init:?}");
    assert!(place.store.join("stores/boom_d-1/eventlog.db").is_file());
    assert!(!place.store.join("stores/boom_local").exists());
    // The drive of BOOM_DRIVE.
    place.env.boom_drive = Some("d-1".to_owned());
    let log = place.run(&["log", "--json"]);
    assert_eq!(log.code, 0, "{log:?}");
    let entries: serde_json::Value = serde_json::from_str(&log.stdout).unwrap();
    assert_eq!(entries["entries"].as_array().unwrap().len(), 1);
    // --drive names the drive over BOOM_DRIVE.
    let other = place.run(&["log", "--drive", "local"]);
    assert_eq!(other.code, 3, "{other:?}");
    assert!(other.stderr.contains("boom_local"), "{other:?}");
}

/// Makes the stores of the drives `d-1` and `d-2`, with no account's
/// `host.toml`.
fn two_drives(place: &Place) {
    let ada = place.key("ada", 1);
    for drive in ["d-1", "d-2"] {
        let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", drive]);
        assert_eq!(init.code, 0, "{init:?}");
    }
}

/// Proposes in `drive` an invariant `name` whose origin is the file
/// `origin`, giving the file's fingerprint.
fn proposed_with_origin(place: &Place, drive: &str, name: &str, origin: &str) -> String {
    let answer = place.json(&[
        "propose",
        "invariant",
        name,
        "Status is read from a socket.",
        "--origin",
        origin,
        "--provenance",
        "run-1",
        "--drive",
        drive,
    ]);
    answer["origin"][0]["fingerprint"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The files kept in the store of `drive`.
fn files_of(place: &Place, drive: &str) -> boom::files::Files {
    boom::files::Files::at(&boom::store::Location::new(&place.store, drive).store())
}

/// Two drives that no account holds each keep the file that their own
/// proposal names in their own `files.sqlite`, and not the other's.
#[test]
fn two_drives_that_no_account_holds() {
    let place = Place::new();
    two_drives(&place);
    let (mockup, plan) = ("<svg>overview</svg>\n", "<svg>plan</svg>\n");
    let mockup_path = place.file("mockup.svg", mockup);
    let plan_path = place.file("plan.svg", plan);
    let of_mockup = proposed_with_origin(&place, "d-1", "status-on-a-socket", &mockup_path);
    let of_plan = proposed_with_origin(&place, "d-2", "plans-are-kept", &plan_path);
    let (d1, d2) = (files_of(&place, "d-1"), files_of(&place, "d-2"));
    assert_eq!(d1.path(), place.store.join("stores/boom_d-1/files.sqlite"));
    assert_eq!(d2.path(), place.store.join("stores/boom_d-2/files.sqlite"));
    assert_eq!(
        d1.bytes(&of_mockup).unwrap().as_deref(),
        Some(mockup.as_bytes())
    );
    assert_eq!(d1.bytes(&of_plan).unwrap(), None);
    assert_eq!(
        d2.bytes(&of_plan).unwrap().as_deref(),
        Some(plan.as_bytes())
    );
    assert_eq!(d2.bytes(&of_mockup).unwrap(), None);
}

/// A store of a drive of the cloud: boom host opens it in
/// `stores/boom_d-1/` of the folder that `--store` names, as a store with
/// no backend lies, and its backend is the cloud's `/sync`
/// (a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder).
#[test]
fn a_store_of_a_drive_of_the_cloud_lies_in_the_folder() {
    use weir_resident::kit::{self, Setup};
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.data().join("boom");
        let accounts_folder = kit.data().join("accounts");
        super::host::attach(&accounts_folder, "acc-1", super::host::REFUSING, &["d-1"]);
        assert!(!folder.join("stores").exists());
        let tasks = kit.tasks();
        let mut host = boom::host::Host::new(
            &folder,
            Some(super::host::accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        );
        let open = host.store("d-1").await.unwrap();
        assert_eq!(open.folder(), folder.join("stores/boom_d-1"));
        let weir_resident::sync::Backend::Cloud { origin, .. } = open.backend().clone() else {
            panic!("the store of d-1 has the cloud as its backend: {open:?}");
        };
        assert_eq!(
            weir_resident::sync::url_of(&origin).unwrap().path(),
            "/sync"
        );
        let stores: Vec<_> = std::fs::read_dir(folder.join("stores"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(stores, ["boom_d-1"]);
        host.shut().await;
    });
}

/// A store that an earlier boom made, of 3 entries, the last committed by
/// a build of another revision, opens where it lies: `boom log` gives its
/// 3 entries, and the folder holds no other store of its drive.
#[test]
fn a_store_that_an_earlier_boom_made_opens_where_it_lies() {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
    assert_eq!(init.code, 0, "{init:?}");
    let proposed = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--repository",
        "shop",
        "--provenance",
        "run-1",
        "--drive",
        "d-1",
    ]);
    assert_eq!(proposed.code, 0, "{proposed:?}");
    // The third entry, committed by an earlier build.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let tasks = tokio_util::task::TaskTracker::new();
    let stop = tokio_util::sync::CancellationToken::new();
    runtime.block_on(async {
        let mut opening = boom::store::opening(&place.store, "d-1", boom::ledger::SPOKEN);
        opening.build = weir_resident::store::Build::new(
            "0123456789abcdef0123456789abcdef01234567",
            "rustc 1.0.0 (0000000 2015-05-15) for an earlier boom",
        );
        let open = weir_resident::store::open(opening, &tasks, stop.child_token())
            .await
            .unwrap();
        assert_eq!(open.folder(), place.store.join("stores/boom_d-1"));
        open.commit(vec![proposal_event("prices-are-rounded")
            .input(open.checkers())
            .unwrap()])
            .await
            .unwrap();
        open.shut().await.unwrap();
    });
    stop.cancel();
    tasks.close();
    runtime.block_on(tasks.wait());

    let log = place.run(&["log", "--drive", "d-1", "--json"]);
    assert_eq!(log.code, 0, "{log:?}");
    let log: serde_json::Value = serde_json::from_str(&log.stdout).unwrap();
    assert_eq!(log["entries"].as_array().unwrap().len(), 3, "{log}");
    let stores: Vec<_> = std::fs::read_dir(place.store.join("stores"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(stores, ["boom_d-1"]);
}

/// `boom show --artifact` writes a kept file of a drive that no account
/// holds from that drive's own `files.sqlite`, and another drive has no
/// artifact of its fingerprint.
#[test]
fn a_kept_file_of_a_drive_that_no_account_holds() {
    let place = Place::new();
    two_drives(&place);
    let mockup = place.file("mockup.svg", "<svg>overview</svg>\n");
    let fingerprint = proposed_with_origin(&place, "d-1", "status-on-a-socket", &mockup);
    let shown = place.run(&["show", "--artifact", &fingerprint, "--drive", "d-1"]);
    assert_eq!(shown.code, 0, "{shown:?}");
    assert_eq!(shown.stdout, "<svg>overview</svg>\n");
    let other = place.run(&["show", "--artifact", &fingerprint, "--drive", "d-2"]);
    assert_eq!(other.code, 2, "{other:?}");
    assert!(
        other
            .stderr
            .contains(&format!("no artifact has the fingerprint {fingerprint}")),
        "{other:?}"
    );
}

#[test]
fn no_store_yet_exits_3_and_makes_nothing() {
    let place = Place::new();
    let outcome = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains(&path_arg(&place.store_folder())),
        "{outcome:?}"
    );
    assert!(
        outcome.stderr.contains("boom init makes one"),
        "{outcome:?}"
    );
    assert!(!place.store.exists());
    let made: Vec<_> = std::fs::read_dir(place.dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(made, ["keys"]);
}

#[test]
fn an_old_ledger_file_beside_it_is_named() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    std::fs::write(place.store.join("boom.sqlite"), b"").unwrap();
    let outcome = place.run(&["show", "money-has-currency"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let file = path_arg(&place.store.join("boom.sqlite"));
    assert!(
        outcome
            .stderr
            .contains(&format!("for the drive local: boom import ledger {file}")),
        "{outcome:?}"
    );
}

// Long text stored once by its fingerprint

fn fingerprint(text: &str) -> String {
    boom::sha256_hex(text.as_bytes())
}

/// A proposal whose body is larger than 256 KiB is refused, and the log
/// does not change.
#[test]
fn a_body_larger_than_256_kib() {
    let place = Place::new();
    place.made();
    let body = place.file("money.md", &"x".repeat(262_145));
    let before = place.log();
    let outcome = place.run(&[
        "propose",
        "assumption",
        "money-has-currency",
        "Every amount names its currency.",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(
        outcome.stderr,
        "boom: refused: the body is 262 145 bytes: a body is 256 KiB or less\n"
    );
    assert_eq!(place.log(), before);
}

/// A command that holds the store alone refuses to commit an event that
/// lists a file that `files.sqlite` does not keep, and the store does not
/// change.
#[test]
fn an_event_whose_file_the_machine_does_not_keep_alone() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let mockup = super::events::MOCKUP;
    let entry = super::events::proposal_naming(None, &[mockup]);
    let event = boom::entry::Event::of(&entry.signed_part(), None, &[])
        .listing(&[boom::entry::File::of(mockup)]);
    let refused = place.opened().commit_events(&[event]).unwrap_err();
    assert_eq!(
        refused,
        boom::Failure::Refused(format!(
            "an event lists the file {}, which this machine does not keep beside the store",
            boom::sha256_hex(mockup)
        ))
    );
    assert_eq!(place.rows(), rows);
}

#[test]
fn one_body_two_versions_one_blob() {
    let place = Place::new();
    place.made();
    let body = place.file("money.md", support::BODY);
    let first = place.proposed_with_body(
        "money-has-currency",
        "Every amount names its currency.",
        &body,
    );
    let second = place.proposed_with_body(
        "money-has-currency",
        "Every amount names one currency.",
        &body,
    );
    assert_ne!(first["version"], second["version"]);
    let blobs: i64 = place
        .sqlite()
        .query_row("SELECT count(*) FROM blobs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(blobs, 1);
    for answer in [&first, &second] {
        let target = format!("money-has-currency@{}", answer["version"].as_str().unwrap());
        assert_eq!(
            place.show(&target)["body_fingerprint"],
            fingerprint(support::BODY)
        );
    }
}

#[test]
fn a_body_read_back_is_its_bytes() {
    let place = Place::new();
    place.made();
    let body = place.file("money.md", support::BODY);
    let answer = place.proposed_with_body(
        "money-has-currency",
        "Every amount names its currency.",
        &body,
    );
    let target = format!("money-has-currency@{}", answer["version"].as_str().unwrap());
    assert_eq!(place.show(&target)["body"], support::BODY);
    let words = place.run(&["show", &target]);
    assert_eq!(words.code, 0, "{words:?}");
    assert!(words.stdout.ends_with(support::BODY), "{words:?}");
}

#[test]
fn an_altered_blob_is_unreadable() {
    use base64::Engine as _;
    let place = Place::new();
    place.made();
    let body = place.file("money.md", support::BODY);
    let answer = place.proposed_with_body(
        "money-has-currency",
        "Every amount names its currency.",
        &body,
    );
    let target = format!("money-has-currency@{}", answer["version"].as_str().unwrap());
    let altered = place
        .sqlite()
        .execute(
            "UPDATE blobs SET bytes = ?1 WHERE fingerprint = ?2",
            rusqlite::params![
                base64::engine::general_purpose::STANDARD.encode(b"An amount is a number."),
                fingerprint(support::BODY)
            ],
        )
        .unwrap();
    assert_eq!(altered, 1);
    let outcome = place.run(&["show", &target, "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-not-run/1");
    let reason = answer["not_run"]["reason"].as_str().unwrap();
    assert!(reason.contains(&fingerprint(support::BODY)), "{reason}");
    assert!(!outcome.stdout.contains("An amount is"), "{outcome:?}");
    assert!(!outcome.stderr.contains("An amount is"), "{outcome:?}");
}

// The views are the store's tables

fn tables(place: &Place) -> Vec<String> {
    let conn = place.sqlite();
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '\\_\\_%' ESCAPE '\\' ORDER BY name",
        )
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn views_deleted_change_no_answer() {
    let place = Place::new();
    let ada = place.made();
    let first = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &first, &ada);
    place.amended(
        "money-has-currency",
        "Every amount names one currency.",
        &first,
    );
    let before = place.show("money-has-currency");
    let log = place.log();
    let made = tables(&place);
    assert!(made.iter().any(|table| table == "versions"), "{made:?}");
    place.tables_deleted();
    assert_eq!(place.show("money-has-currency"), before);
    assert_eq!(tables(&place), made);
    assert_eq!(place.log(), log);
}

#[test]
fn views_behind_the_log_count_the_entry_another_program_commits() {
    let place = Place::new();
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    let proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Assumption,
        "orders-are-paid-once",
        "An order is paid once.",
        vec![support::SCENARIO.to_owned()],
        None,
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
            claim: Box::new(proposal.clone()),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.append_by_hand(&entry, None);
    let shown = place.show("orders-are-paid-once");
    assert_eq!(shown["kind"], "assumption");
    assert_eq!(shown["versions"][0]["version"], proposal.version.as_str());
    assert_eq!(shown["versions"][0]["status"], "proposed");

    // The same proposal again, by hand, repeats it and counts for nothing.
    place.append_by_hand(&entry, None);
    let repeat = place.log().pop().unwrap();
    assert_eq!(repeat["counted"], false);
    assert_eq!(repeat["reason"], "repeats entry 3");
    assert_eq!(
        place.show("orders-are-paid-once")["versions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn an_append_and_its_views_are_one_transaction() {
    let place = Place::new();
    place.made();
    place
        .sqlite()
        .execute_batch(
            "CREATE TRIGGER no_versions BEFORE INSERT ON versions \
             BEGIN SELECT RAISE(ABORT, 'versions refused'); END;",
        )
        .unwrap();
    let rows = place.rows();
    let outcome = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(outcome.stderr.contains("versions refused"), "{outcome:?}");
    assert_eq!(place.rows(), rows);
}

#[test]
fn views_of_an_older_form_are_built_again() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    // A batch that waits, with a note, and one that the accept closed.
    let waits = place.proposed("refunds-name-an-order", "A refund names its order.");
    place.noted(&format!("refunds-name-an-order@{waits}"), 0, "Say which.");
    let args = ["show", "money-has-currency", "--json"];
    let before = place.run(&args);
    // Tables of another shape, with a version that a full replay does not
    // give and no table of the batches, as a boom that wrote none made
    // them: they are built again from the whole log.
    let batches = [
        "waiting_batches",
        "waiting_batch_versions",
        "waiting_batch_notes",
        "closed_batches",
    ];
    let drops = batches.map(|table| format!("DROP TABLE {table};")).concat();
    place
        .sqlite()
        .execute_batch(&format!(
            "UPDATE versions SET statement = 'Forged.'; {drops}"
        ))
        .unwrap();
    place.older_form();
    let after = place.run(&args);
    assert_eq!(after.code, 0, "{after:?}");
    assert_eq!(after.stdout, before.stdout);
    let mut store = place.opened();
    let replayed = boom::ledger::replay(&store.events().unwrap()).unwrap();
    for table in batches {
        let rows = store.read(|db| boom::ledger::rows_of(db, table)).unwrap();
        assert_eq!(rows.len(), 1, "{table}");
        assert_eq!(rows, boom::ledger::rows_of(&replayed, table).unwrap());
    }
    drop(store);
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], serde_json::json!([]));
}

/// The tables of a boom that wrote no context map are built again from the
/// whole log at the first command that opens the store.
#[test]
fn tables_of_a_boom_that_wrote_no_map() {
    let place = Place::new();
    let ada = place.made();
    let accepted = |args: &[&str]| {
        let answer = place.json(&[&["propose"], args, &["--provenance", "run-1"]].concat());
        place.accepted(args[1], answer["version"].as_str().unwrap(), &ada);
    };
    for name in ["catalog", "checkout"] {
        let glob = format!("shop:src/{name}/**");
        accepted(&["context", name, "It owns its part.", "--path", &glob]);
    }
    let bound = ["--repository", "shop"];
    accepted(&[&["term", "price", "What a thing costs."], &bound[..]].concat());
    accepted(
        &[
            &["invariant", "each-thing-has-a-price", "Each has one."],
            &bound[..],
        ]
        .concat(),
    );
    accepted(&[
        "relationship",
        "checkout-conforms-to-catalog",
        "It takes each price as it is.",
        "--pattern",
        "conformist",
        "--upstream",
        "catalog",
        "--downstream",
        "checkout",
        "--term",
        "price=catalog",
        "--source",
        "each-thing-has-a-price",
    ]);
    let story = place.narrative(
        "the-prices",
        "The prices",
        support::NARRATIVE,
        &["--includes", "each-thing-has-a-price"],
    );
    place.accepted("the-prices", story["version"].as_str().unwrap(), &ada);

    let map = [
        "map_repositories",
        "map_contexts",
        "map_relationships",
        "map_claims",
        "map_terms",
        "map_narratives",
    ];
    let args = ["show", "catalog", "--json"];
    let before = place.run(&args);
    let drops = map.map(|table| format!("DROP TABLE {table};")).concat();
    place.sqlite().execute_batch(&drops).unwrap();
    place.older_form();
    let after = place.run(&args);
    assert_eq!(after.code, 0, "{after:?}");
    assert_eq!(after.stdout, before.stdout);
    let mut store = place.opened();
    let replayed = boom::ledger::replay(&store.events().unwrap()).unwrap();
    for table in map {
        let rows = store.read(|db| boom::ledger::rows_of(db, table)).unwrap();
        assert!(!rows.is_empty(), "{table}");
        assert_eq!(rows, boom::ledger::rows_of(&replayed, table).unwrap());
    }
}

/// The tables of a boom that wrote no page of the book as rows, which had
/// none of the seven tables, are built again from the whole log.
#[test]
fn tables_of_a_boom_that_wrote_no_page() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "shop", support::SHOP_REMOTE);
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let money = format!("money-has-currency@{version}");
    place.narrative(
        "the-shop",
        "The shop, end to end",
        support::NARRATIVE,
        &["--includes", &money],
    );
    place.noted(&money, 0, "Say which.");
    for name in ["catalog", "checkout"] {
        let glob = format!("shop:src/{name}/**");
        let head = ["propose", "context", name, "It owns its part."];
        place.json(&[&head[..], &["--path", &glob, "--provenance", "run-1"]].concat());
    }
    place.json(&[
        "propose",
        "relationship",
        "checkout-conforms-to-catalog",
        "It takes each price as it is.",
        "--pattern",
        "conformist",
        "--upstream",
        "catalog",
        "--downstream",
        "checkout",
        "--provenance",
        "run-1",
    ]);
    let args = ["show", "money-has-currency", "--json"];
    let before = place.run(&args);
    assert_eq!(before.code, 0, "{before:?}");
    let pages = [
        "levels",
        "level_claims",
        "page_paragraphs",
        "page_claims",
        "page_notes",
        "page_relationships",
        "page_tiers",
    ];
    let drops = pages.map(|table| format!("DROP TABLE {table};")).concat();
    place.sqlite().execute_batch(&drops).unwrap();
    place.older_form();
    let after = place.run(&args);
    assert_eq!(after.code, 0, "{after:?}");
    assert_eq!(after.stdout, before.stdout);
    let mut store = place.opened();
    let replayed = boom::ledger::replay(&store.events().unwrap()).unwrap();
    for table in pages {
        let rows = store.read(|db| boom::ledger::rows_of(db, table)).unwrap();
        assert!(!rows.is_empty(), "{table}");
        assert_eq!(rows, boom::ledger::rows_of(&replayed, table).unwrap());
    }
    drop(store);
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], serde_json::json!([]));
}

// Two writes begun at once both land

#[test]
fn two_proposals_at_once_both_land() {
    let place = Place::new();
    place.made();
    let propose = |name: &'static str| {
        let store = place.store_arg();
        let env = place.env.clone();
        let dir = place.dir.path().join("keys");
        move || {
            let keys = support::SoftKeys::new(&dir);
            let args = [
                "propose",
                "invariant",
                name,
                "A claim proposed at the same moment as another.",
                "--provenance",
                "run-1",
                "--store",
                &store,
            ];
            boom::cli::run(args, &keys, &env)
        }
    };
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(propose("first-claim"));
        let second = scope.spawn(propose("second-claim"));
        (first.join().unwrap(), second.join().unwrap())
    });
    assert_eq!(first.code, 0, "{first:?}");
    assert_eq!(second.code, 0, "{second:?}");
    let log = place.log();
    assert_eq!(log.len(), 3);
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    let mut proposed: Vec<&str> = log[1..]
        .iter()
        .map(|entry| entry["target"].as_str().unwrap())
        .map(|target| target.split_once('@').unwrap().0)
        .collect();
    proposed.sort_unstable();
    assert_eq!(proposed, ["first-claim", "second-claim"]);
}

/// Another command holds the store alone after it commits a proposal: a
/// read answers through it, while it still holds the store, and never
/// waits.
#[test]
fn a_read_while_a_command_holds_the_store() {
    let place = Place::new();
    place.made();
    let (held_tx, held_rx) = std::sync::mpsc::channel();
    let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
    let location = place.location();
    std::thread::scope(|scope| {
        let location = &location;
        let holder = scope.spawn(move || {
            let mut store = boom::store::Store::open(location).unwrap();
            store
                .append(&proposal("money-has-currency").signed_part(), None, &[])
                .unwrap();
            held_tx.send(()).unwrap();
            let _ = go_rx.recv();
            drop(store);
        });
        held_rx.recv().unwrap();
        let shown = place.run(&["show", "money-has-currency", "--json"]);
        let waited = boom::store::waits_on(location);
        go_tx.send(()).unwrap();
        holder.join().unwrap();
        assert_eq!(shown.code, 0, "{shown:?}");
        let shown: serde_json::Value = serde_json::from_str(&shown.stdout).unwrap();
        assert_eq!(shown["claim"], "money-has-currency", "{shown}");
        assert_eq!(waited, 0, "the read waited for the store");
    });
}

// A command that holds the store alone answers the reads of others

/// An agent's proposal of the invariant `name`.
fn proposal(name: &str) -> boom::entry::Entry {
    boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Invariant,
                name,
                "Every amount names its currency.",
                Vec::new(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    }
}

/// An agent's proposal of the invariant `name`, as the event of its entry.
fn proposal_event(name: &str) -> boom::entry::Event {
    boom::entry::Event::of(&proposal(name).signed_part(), None, &[])
}

/// The answer on `socket` to each of `asks`, asked in order on one
/// connection.
fn asked(socket: &std::path::Path, asks: &[serde_json::Value]) -> Vec<serde_json::Value> {
    use std::io::{BufRead, BufReader, Write};
    let stream = std::os::unix::net::UnixStream::connect(socket).unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut writer = stream;
    asks.iter()
        .map(|ask| {
            writer.write_all(format!("{ask}\n").as_bytes()).unwrap();
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        })
        .collect()
}

/// A command that holds the store alone answers a `hello` and a `read`
/// of its drive on `reads.sock`, and refuses a `commit`, an `end` and a
/// read of another drive. The log holds the same events.
#[test]
fn a_holder_refuses_a_commit() {
    use serde_json::json;
    let place = Place::new();
    place.made();
    let before = place.rows();
    let held = boom::store::Store::open(&place.location()).unwrap();
    let event = proposal_event("money-has-currency");
    let answers = asked(
        &place.store_folder().join(boom::host::READS),
        &[
            boom::host::Identity::own().hello(json!({"ask": "hello"})),
            json!({
                "ask": "commit",
                "drive": "local",
                "base": 1,
                "events": [{"name": event.name, "args": event.args()}],
            }),
            json!({"ask": "end"}),
            json!({"ask": "read", "drive": "d-2", "sql": "SELECT 1", "binds": []}),
            json!({"ask": "read", "drive": "local", "sql": "SELECT count(*) FROM acts", "binds": []}),
            json!({"ask": "read", "drive": "local", "sql": "SELECT 1", "binds": [], "settled": true}),
        ],
    );
    assert_eq!(
        answers[0],
        boom::host::Identity::own().hello(json!({"answer": "hello"}))
    );
    for refused in &answers[1..4] {
        assert_eq!(refused["answer"], "refused", "{refused}");
    }
    assert_eq!(
        answers[4],
        json!({"answer": "rows", "rows": [[1]], "fixed": 1, "stopped": null})
    );
    assert_eq!(
        answers[5],
        json!({"answer": "rows", "rows": [[1]], "fixed": 1, "stopped": null, "settled": 1})
    );
    drop(held);
    assert_eq!(place.rows(), before);
}

/// A command that held the store alone removes `reads.sock` as it lets
/// the store go, and a holder binds the socket where one that a holder
/// before it left lies.
#[test]
fn a_holders_socket_goes_with_the_store() {
    use serde_json::json;
    let place = Place::new();
    place.made();
    let socket = place.store_folder().join(boom::host::READS);
    // A holder that ended without its end left its socket.
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    let held = boom::store::Store::open(&place.location()).unwrap();
    assert_eq!(
        asked(
            &socket,
            &[boom::host::Identity::own().hello(json!({"ask": "hello"}))]
        ),
        [boom::host::Identity::own().hello(json!({"answer": "hello"}))]
    );
    drop(held);
    assert!(!socket.exists());
    // A command run whole leaves none either.
    let log = place.run(&["log"]);
    assert_eq!(log.code, 0, "{log:?}");
    assert!(!socket.exists());
}

/// A process of another boom on `reads.sock` at `socket`: it answers a
/// `hello` as a boom of `version` and `revision` does, and keeps each ask
/// of each connection, in order, until `ended`.
fn another_boom_on(
    socket: &std::path::Path,
    ended: std::sync::Arc<std::sync::atomic::AtomicBool>,
    version: &str,
    revision: &str,
) -> std::thread::JoinHandle<Vec<Vec<String>>> {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::Ordering;
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let hello = serde_json::json!({
        "answer": "hello",
        "version": version,
        "revision": revision,
        "build": "rustc 1.0.0 (0000000 2015-05-15) for another boom",
    });
    std::thread::spawn(move || {
        let mut connections = Vec::new();
        while !ended.load(Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            let hello = hello.clone();
            connections.push(std::thread::spawn(move || {
                let mut writer = stream.try_clone().unwrap();
                let mut asks = Vec::new();
                for line in BufReader::new(stream).lines() {
                    let Ok(line) = line else { break };
                    let ask: serde_json::Value = serde_json::from_str(&line).unwrap();
                    asks.push(ask["ask"].as_str().unwrap_or_default().to_owned());
                    let answer = match ask["ask"].as_str() {
                        Some("hello") => hello.clone(),
                        _ => serde_json::json!({"answer": "refused", "reason": "another"}),
                    };
                    if writer.write_all(format!("{answer}\n").as_bytes()).is_err() {
                        break;
                    }
                }
                asks
            }));
        }
        connections
            .into_iter()
            .map(|connection| connection.join().unwrap())
            .collect()
    })
}

/// A read while a process of another boom holds the store, which answers
/// `hello` on `reads.sock` as a boom of `version` and `revision` does: it
/// asks that process nothing more, never asks it to end, waits for the
/// store, and answers once the store is free.
fn a_read_waits_for_a_holder_of(place: &Place, version: &str, revision: &str) {
    use std::sync::atomic::{AtomicBool, Ordering};
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    let location = place.location();
    let held = place.held_raw();
    let ended = std::sync::Arc::new(AtomicBool::new(false));
    let other = another_boom_on(
        &place.store_folder().join(boom::host::READS),
        ended.clone(),
        version,
        revision,
    );
    let store_arg = place.store_arg();
    let env = place.env.clone();
    let dir = place.dir.path().join("keys");
    let shown = std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            let keys = support::SoftKeys::new(&dir);
            boom::cli::run(
                [
                    "show",
                    "money-has-currency",
                    "--json",
                    "--store",
                    &store_arg,
                ],
                &keys,
                &env,
            )
        });
        let since = std::time::Instant::now();
        while boom::store::waits_on(&location) == 0 {
            assert!(
                since.elapsed() < std::time::Duration::from_secs(20),
                "the read never waited for the store"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        drop(held);
        reader.join().unwrap()
    });
    ended.store(true, Ordering::SeqCst);
    let asked = other.join().unwrap();
    assert_eq!(shown.code, 0, "{shown:?}");
    let shown: serde_json::Value = serde_json::from_str(&shown.stdout).unwrap();
    assert_eq!(shown["claim"], "money-has-currency", "{shown}");
    assert_eq!(asked, [["hello"]]);
}

/// A holder of another version: the read waits for the store.
#[test]
fn a_read_waits_for_a_holder_of_another_version() {
    a_read_waits_for_a_holder_of(&Place::new(), "0.0.0-another", boom::version::tree());
}

/// A holder of the command's version and another revision: the read
/// waits for the store.
#[test]
fn a_read_waits_for_a_holder_of_another_revision() {
    let mut place = Place::new();
    place.env.identity = boom::host::Identity {
        version: boom::version::Version::parse("0.44.0"),
        ..boom::host::Identity::own()
    };
    a_read_waits_for_a_holder_of(&place, "0.44.0", "0123456789abcdef0123456789abcdef01234567");
}

/// A command that opened the store to read through its holder, and then
/// writes, opens the store as a write opens it once the holder lets it
/// go, and commits at the base that it then reads.
#[test]
fn a_write_after_a_read_through_a_holder_commits_once_the_store_is_free() {
    let place = Place::new();
    place.made();
    let location = place.location();
    let holding = support::Holding::with(&place, |location| {
        boom::store::Store::open(location).unwrap()
    });
    let mut store = boom::store::Store::open(&location).unwrap();
    // Read through the holder, it holds no store of its own.
    assert_eq!(store.backend(), None);
    assert_eq!(store.last().unwrap(), 1);
    holding.release();
    store
        .append(&proposal("money-has-currency").signed_part(), None, &[])
        .unwrap();
    assert_eq!(
        store.backend(),
        Some(weir_resident::sync::Backend::None),
        "the write holds the store alone"
    );
    drop(store);
    assert_eq!(place.acts(), ["registered", "proposed"]);
}

/// The holder lets the store go while a read goes through it: the read's
/// next ask finds the connection lost, and the read opens the store again
/// and reads on there.
#[test]
fn a_read_goes_on_once_the_holder_lets_go() {
    let place = Place::new();
    place.made();
    let location = place.location();
    let holding = support::Holding::with(&place, |location| {
        let mut store = boom::store::Store::open(location).unwrap();
        store
            .append(&proposal("money-has-currency").signed_part(), None, &[])
            .unwrap();
        store
    });
    let mut store = boom::store::Store::open(&location).unwrap();
    assert_eq!(store.backend(), None, "it reads through the holder");
    assert_eq!(store.last().unwrap(), 2);
    holding.release();
    let claims = store
        .read(|db| boom::store::claim_views(db, "money-has-currency"))
        .unwrap();
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].kind, "invariant");
    assert_eq!(store.fixed().unwrap(), 2);
    assert_eq!(boom::store::waits_on(&location), 0);
}
