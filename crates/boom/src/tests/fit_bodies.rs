//! A new body holds no secret's form, and a body that a store holds stays as
//! it is (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).

use boom::cli::Outcome;

use super::fit::{
    held_from_before, proposal, refused_by_host, refused_naming, repeats_none, run_of_40, token,
    MONEY,
};
use super::host::Serving;
use super::support::Place;

const STATEMENT: &str = "Every amount names its currency.";

/// `boom propose` of `money-has-currency` with `body`, and `extra`.
fn proposing(place: &Place, body: &str, extra: &[&str]) -> Outcome {
    let file = place.file("money.md", body);
    let mut args = vec![
        "propose",
        "assumption",
        MONEY,
        STATEMENT,
        "--body",
        &file,
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    place.run(&args)
}

/// Asserts that a proposal with `body` is refused, naming the claim and
/// `line`, with what to do and no part of `secret`, and that the log stays.
fn refuses(place: &Place, body: &str, line: usize, secret: &str) {
    let rows = place.rows();
    let outcome = proposing(place, body, &[]);
    refused_naming(
        &outcome,
        &[MONEY, &format!("on line {line}:"), "ellipsis", "replace it"],
        secret,
    );
    assert_eq!(place.rows(), rows);
}

// A new body holds no secret's form

#[test]
fn a_body_with_a_token_on_its_third_line() {
    let place = Place::new();
    place.made();
    let body = format!("# Money\n\nThe till asks with {}.\nIt answers.\n", token());
    refuses(&place, &body, 3, &token());
}

#[test]
fn a_body_with_a_run_of_40_mixed_characters() {
    let place = Place::new();
    place.made();
    let run = run_of_40();
    refuses(&place, &format!("# Money\n\nIt gives {run}.\n"), 3, &run);
    let cut = format!("# Money\n\nIt gives {}….\n", &run[..8]);
    let outcome = proposing(&place, &cut, &[]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(place.show(MONEY)["versions"].as_array().unwrap().len(), 1);
}

#[test]
fn a_body_that_shows_a_signature() {
    let place = Place::new();
    let ada = place.made();
    let signature = place
        .keys
        .sign_with(std::path::Path::new(&ada), "boom", b"an example");
    let rows = place.rows();
    let outcome = proposing(
        &place,
        &format!("# Money\n\nA signature:\n\n```\n{signature}\n```\n"),
        &[],
    );
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains(MONEY) && outcome.stderr.contains("on line "),
        "{outcome:?}"
    );
    for line in signature.lines().filter(|line| !line.starts_with('-')) {
        assert!(!outcome.stderr.contains(line), "the refusal repeats a line");
    }
    assert_eq!(place.rows(), rows);
    let shortened = "# Money\n\nA signature:\n\n```\nU1NIU0lH…\n```\n";
    let outcome = proposing(&place, shortened, &[]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
}

#[test]
fn a_body_with_a_labeled_fingerprint() {
    let place = Place::new();
    place.made();
    let body = format!("# Money\n\nIt is sha256:{}.\n", boom::sha256_hex(b"money"));
    let outcome = proposing(&place, &body, &[]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
}

#[test]
fn a_body_given_to_boom_host() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let serving = Serving::of(&place.store, None);
    let body = format!("# Money\n\nThe till asks with {}.\n", token());
    let why = refused_by_host(&place, 1, &proposal(MONEY, STATEMENT, Some(&body)));
    repeats_none(&why, &token());
    assert!(why.contains(MONEY) && why.contains("on line 3:"), "{why}");
    drop(serving);
    assert_eq!(place.rows(), rows);
}

// A body that a store holds stays as it is

/// A store that holds the proposal of `money-has-currency` whose body has a
/// run of 40 mixed characters, from before boom's check: ada's key, the
/// version and the body.
fn held(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let body = format!("# Money\n\nIt gives {}.\n", run_of_40());
    held_from_before(place, &proposal(MONEY, STATEMENT, Some(&body)));
    let version = place.show(MONEY)["versions"][0]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    (ada, version, body)
}

#[test]
fn an_accept_of_a_version_with_such_a_body() {
    let place = Place::new();
    let (ada, version, body) = held(&place);
    assert_eq!(place.run(&["verify"]).code, 0);
    place.accepted(MONEY, &version, &ada);
    let shown = place.show(&format!("{MONEY}@{version}"));
    assert_eq!(shown["status"], "accepted");
    assert_eq!(shown["body"], body);
}

#[test]
fn a_new_version_of_such_a_claim() {
    let place = Place::new();
    let (ada, version, body) = held(&place);
    place.accepted(MONEY, &version, &ada);
    let rows = place.rows();
    let outcome = proposing(
        &place,
        &format!("{body}It answers.\n"),
        &["--amends", &version],
    );
    refused_naming(&outcome, &[MONEY, "on line 3:"], &run_of_40());
    assert_eq!(place.rows(), rows);
}

// The bodies that there are

/// Each event of the store's log at `BOOM_PROOF_LOG`, a copy of a real one,
/// passes weir's check with boom's lists of fields: its signed part, its
/// signature and the base64 of each body. It prints counts and the numbers
/// of entries, and no value.
#[test]
#[ignore = "it reads a copy of a store's log, which BOOM_PROOF_LOG names"]
fn each_stored_text_passes_weirs_check() {
    let path = std::env::var_os("BOOM_PROOF_LOG").expect("BOOM_PROOF_LOG names a log");
    let log =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let mut statement = log
        .prepare("SELECT seqNumGlobal, name, argsJson FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    let events = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .unwrap();
    let (mut entries, mut bodies) = (0, 0);
    let (mut unfit, mut unfit_as_new) = (Vec::new(), Vec::new());
    for event in events {
        let (number, name, args) = event.unwrap();
        let args: serde_json::Value = serde_json::from_str(&args).unwrap();
        entries += 1;
        bodies += args["blobs"].as_array().map_or(0, Vec::len);
        let own = boom::checkers::own();
        if weir_resident::check::check(
            &boom::ledger::SPOKEN,
            &boom::ledger::fields(),
            None,
            &"0".repeat(32),
            None,
            &name,
            &args,
        )
        .is_err()
        {
            unfit.push(number);
        }
        if boom::fit::check_args(&name, &args, boom::fit::Bodies::New, own).is_err() {
            unfit_as_new.push(number);
        }
    }
    println!("{entries} entries and {bodies} bodies");
    println!("weir's check refuses {}: {unfit:?}", unfit.len());
    println!(
        "boom's check of a new entry refuses {}: {unfit_as_new:?}",
        unfit_as_new.len()
    );
    assert!(unfit.is_empty(), "weir's check refuses {unfit:?}");
}
