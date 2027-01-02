//! The first edges of the graph: the claims a version rests on, the
//! claims a decision changes, and the files and commits it came from,
//! each stored in the entry of the version with the version it meant
//! (a-link-remembers-the-version-it-meant).

use super::support;

use serde_json::{json, Value};
use support::Place;

const RESIDENT: &str = "flume-has-a-resident";
const CLIENT: &str = "one-github-client-per-host";
const SOCKET: &str = "the-runner-serves-a-socket";
const SOCKET_WORDS: &str = "The runner serves a socket for status and tokens";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// The claim of the log's last entry, as its signed part holds it.
fn last_claim(place: &Place) -> Value {
    let log = place.log();
    let signed: Value =
        serde_json::from_str(log.last().unwrap()["signed"].as_str().unwrap()).unwrap();
    signed["claim"].clone()
}

/// A store with `flume-has-a-resident` and `one-github-client-per-host`,
/// each accepted by ada, giving ada's key and their two versions.
fn two_claims(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let resident = place.proposed(RESIDENT, "flume has one resident on each host.");
    place.accepted(RESIDENT, &resident, &ada);
    let client = place.proposed(CLIENT, "One GitHub client serves each host.");
    place.accepted(CLIENT, &client, &ada);
    (ada, resident, client)
}

/// The decision `the-runner-serves-a-socket`, proposed with `extra`.
fn socket(place: &Place, extra: &[&str]) -> Value {
    let body = place.decision_body();
    let mut args = vec![
        "propose",
        "decision",
        SOCKET,
        SOCKET_WORDS,
        "--body",
        &body,
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    place.json(&args)
}

#[test]
fn a_decision_stores_its_edges() {
    let place = Place::new();
    let (_, resident, client) = two_claims(&place);
    let mockup = place.file("mockup.svg", "<svg/>\n");
    let answer = socket(
        &place,
        &[
            "--source",
            RESIDENT,
            "--changes",
            CLIENT,
            "--origin",
            &mockup,
        ],
    );
    assert_eq!(answer["source"], json!([format!("{RESIDENT}@{resident}")]));
    assert_eq!(answer["changes"], json!([format!("{CLIENT}@{client}")]));
    let fingerprint = boom::sha256_hex(b"<svg/>\n");
    assert_eq!(
        answer["origin"],
        json!([{"file": "mockup.svg", "fingerprint": fingerprint}])
    );
    let claim = last_claim(&place);
    assert_eq!(claim["source"], json!([format!("{RESIDENT}@{resident}")]));
    assert_eq!(claim["changes"], json!([format!("{CLIENT}@{client}")]));
    assert_eq!(
        claim["origin"],
        json!([{"file": {"name": "mockup.svg", "fingerprint": fingerprint}}])
    );
}

#[test]
fn one_source_given_two_times_is_one_edge() {
    let place = Place::new();
    let (_, resident, _) = two_claims(&place);
    let answer = socket(&place, &["--source", RESIDENT, "--source", RESIDENT]);
    assert_eq!(answer["source"], json!([format!("{RESIDENT}@{resident}")]));
}

#[test]
fn a_name_stores_its_accepted_version_or_its_newest() {
    let place = Place::new();
    let (ada, resident, _) = two_claims(&place);
    let newer = place.amended(RESIDENT, "flume has one resident.", &resident);
    // A name stores the accepted version, not the newest.
    let answer = socket(&place, &["--source", RESIDENT]);
    assert_eq!(answer["source"], json!([format!("{RESIDENT}@{resident}")]));
    // A version named stores that version.
    let named = socket(&place, &["--source", &format!("{RESIDENT}@{newer}")]);
    assert_eq!(named["source"], json!([format!("{RESIDENT}@{newer}")]));
    // With no accepted version, the newest.
    let first = place.proposed("money-has-currency", "Every amount names its currency.");
    let second = place.proposed("money-has-currency", "Every amount names one currency.");
    assert_ne!(first, second);
    let answer = socket(&place, &["--source", "money-has-currency"]);
    assert_eq!(
        answer["source"],
        json!([format!("money-has-currency@{second}")])
    );
    let _ = ada;
}

#[test]
fn an_edge_names_a_claim_of_the_store() {
    let place = Place::new();
    two_claims(&place);
    let body = place.decision_body();
    let refused = |edge: &str, words: &str| {
        place.refused(
            &[
                "propose",
                "decision",
                SOCKET,
                SOCKET_WORDS,
                "--body",
                &body,
                "--source",
                edge,
                "--provenance",
                "run-1",
            ],
            words,
        )
    };
    let outcome = refused("record-0001", "no claim has the name record-0001");
    assert!(outcome.stderr.contains("record-0001"), "{outcome:?}");
    refused(
        &format!("{RESIDENT}@000000000000"),
        &format!("the claim {RESIDENT} has no version 000000000000"),
    );
    let outcome = refused(
        "https://example.com/model",
        "an edge names a claim of the store",
    );
    assert!(
        outcome.stderr.contains("https://example.com/model"),
        "{outcome:?}"
    );
    refused("0001", "no claim has the name 0001");
}

#[test]
fn a_file_is_kept_by_its_fingerprint_and_read_back() {
    let place = Place::new();
    place.made();
    let mockup = place.file("mockup.svg", "<svg>overview</svg>\n");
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
    assert_eq!(fingerprint, boom::sha256_hex(b"<svg>overview</svg>\n"));
    let outcome = place.run(&["show", "--artifact", fingerprint]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout, "<svg>overview</svg>\n");
    assert_eq!(outcome.bytes, None);
    let shown = place.json(&["show", "--artifact", fingerprint]);
    assert_eq!(shown["format"], "boom-show/4");
    assert_eq!(shown["name"], "mockup.svg");
    assert_eq!(shown["text"], "<svg>overview</svg>\n");
    assert_eq!(shown["size"], 20);
}

#[test]
fn an_artifact_that_is_not_text_is_written_as_its_bytes() {
    let place = Place::new();
    place.made();
    let path = place.dir.path().join("mockup.png");
    let bytes = [0x89, b'P', b'N', b'G', 0xff, 0x00, 0x01];
    std::fs::write(&path, bytes).unwrap();
    let path = support::path_arg(&path);
    let answer = place.json(&[
        "propose",
        "invariant",
        "status-on-a-socket",
        "Status is read from a socket.",
        "--origin",
        &path,
        "--provenance",
        "run-1",
    ]);
    let fingerprint = answer["origin"][0]["fingerprint"].as_str().unwrap();
    let outcome = place.run(&["show", "--artifact", fingerprint]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.bytes.as_deref(), Some(&bytes[..]));
    let shown = place.json(&["show", "--artifact", fingerprint]);
    assert_eq!(shown["text"], json!(null));
    assert_eq!(shown["base64"], "iVBOR/8AAQ==");
}

#[test]
fn a_file_in_a_commit() {
    let place = Place::new();
    place.made();
    let reference = format!("git:sluice@{COMMIT}:design/overview.svg");
    let answer = place.json(&[
        "propose",
        "invariant",
        "status-on-a-socket",
        "Status is read from a socket.",
        "--origin",
        &reference,
        "--provenance",
        "run-1",
    ]);
    assert_eq!(
        answer["origin"],
        json!([{
            "repository": "sluice",
            "commit": COMMIT,
            "path": "design/overview.svg",
            "reference": reference,
        }])
    );
    let version = answer["version"].as_str().unwrap();
    let shown = place.show(&format!("status-on-a-socket@{version}"));
    assert_eq!(shown["origin"][0]["repository"], "sluice");
    assert_eq!(shown["origin"][0]["commit"], COMMIT);
    assert_eq!(shown["origin"][0]["path"], "design/overview.svg");
    let words = place.run(&["show", &format!("status-on-a-socket@{version}")]);
    assert!(
        words.stdout.contains(&format!("origin: {reference}\n")),
        "{words:?}"
    );
}

#[test]
fn an_origin_that_cannot_be_read() {
    let place = Place::new();
    place.made();
    place.refused(
        &[
            "propose",
            "invariant",
            "status-on-a-socket",
            "Status is read from a socket.",
            "--origin",
            "no-such-file.svg",
            "--provenance",
            "run-1",
        ],
        "the origin no-such-file.svg cannot be read",
    );
}

#[test]
fn boom_show_takes_a_target_or_an_artifact() {
    let place = Place::new();
    place.made();
    let fingerprint = boom::sha256_hex(b"nothing kept");
    let outcome = place.run(&["show", "--artifact", &fingerprint]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("no artifact has the fingerprint"),
        "{outcome:?}"
    );
    let outcome = place.run(&["show", "money-has-currency", "--artifact", &fingerprint]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains("boom show takes a target or an artifact, and not both"),
        "{outcome:?}"
    );
    let outcome = place.run(&["show"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("boom show takes a target"),
        "{outcome:?}"
    );
}

#[test]
fn a_body_is_no_artifact() {
    let place = Place::new();
    place.made();
    let body = place.file("body.md", support::BODY);
    place.proposed_with_body(
        "money-has-currency",
        "Every amount names its currency.",
        &body,
    );
    let outcome = place.run(&[
        "show",
        "--artifact",
        &boom::sha256_hex(support::BODY.as_bytes()),
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
}

#[test]
fn an_edge_out_of_date() {
    let place = Place::new();
    let (ada, resident, _) = two_claims(&place);
    let decision = socket(&place, &["--source", RESIDENT]);
    let version = decision["version"].as_str().unwrap().to_owned();
    let newer = place.amended(RESIDENT, "flume has one resident.", &resident);
    place.accepted(RESIDENT, &newer, &ada);
    let shown = place.show(&format!("{SOCKET}@{version}"));
    assert_eq!(
        shown["source"],
        json!([{
            "claim": RESIDENT,
            "version": resident,
            "statement": "flume has one resident on each host.",
            "accepted": newer,
            "out_of_date": true,
            "superseded_by": null,
        }])
    );
    let words = place.run(&["show", &format!("{SOCKET}@{version}")]).stdout;
    assert!(
        words.contains(&format!(
            "source: {RESIDENT}@{resident}, out of date: {RESIDENT}@{newer} is accepted\n  flume has one resident on each host.\n"
        )),
        "{words}"
    );
}

#[test]
fn a_change_before_and_now() {
    let place = Place::new();
    let (_, _, client) = two_claims(&place);
    let decision = socket(&place, &["--changes", CLIENT]);
    let version = decision["version"].as_str().unwrap().to_owned();
    let shown = place.show(&format!("{SOCKET}@{version}"));
    assert_eq!(shown["changes"][0]["version"], client);
    assert_eq!(shown["changes"][0]["out_of_date"], false);
    assert_eq!(
        shown["changes"][0]["before"],
        "One GitHub client serves each host."
    );
    assert_eq!(shown["changes"][0]["now"], SOCKET_WORDS);
    let words = place.run(&["show", &format!("{SOCKET}@{version}")]).stdout;
    assert!(
        words.contains(&format!(
            "changes: {CLIENT}@{client}\n  Before: One GitHub client serves each host.\n  Now: {SOCKET_WORDS}\n"
        )),
        "{words}"
    );
}

#[test]
fn the_edges_answered_as_json_in_their_order() {
    let place = Place::new();
    two_claims(&place);
    let reference = format!("git:sluice@{COMMIT}:design/overview.svg");
    let decision = socket(
        &place,
        &[
            "--source", CLIENT, "--source", RESIDENT, "--origin", &reference,
        ],
    );
    let version = decision["version"].as_str().unwrap();
    let shown = place.show(&format!("{SOCKET}@{version}"));
    let named: Vec<&str> = shown["source"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| edge["claim"].as_str().unwrap())
        .collect();
    assert_eq!(named, [CLIENT, RESIDENT]);
    assert_eq!(shown["changes"], json!([]));
    assert_eq!(shown["origin"][0]["reference"], reference);
}

#[test]
fn one_more_edge_is_another_version() {
    let place = Place::new();
    two_claims(&place);
    let first = socket(&place, &["--source", RESIDENT]);
    let again = socket(&place, &["--source", RESIDENT]);
    assert_eq!(first["version"], again["version"]);
    assert_eq!(first["entry"], again["entry"]);
    let more = socket(&place, &["--source", RESIDENT, "--source", CLIENT]);
    assert_ne!(first["version"], more["version"]);
    let none = socket(&place, &[]);
    assert_ne!(first["version"], none["version"]);
}

#[test]
fn an_amendment_under_its_base() {
    let place = Place::new();
    let ada = place.made();
    let money = "money-has-currency";
    let v1 = place.proposed(money, "Every amount names its currency.");
    place.accepted(money, &v1, &ada);
    let v2 = place.amended(money, "Every amount names one currency.", &v1);
    place.json(&[
        "reject",
        &format!("{money}@{v2}"),
        "--reason",
        "one is not the point",
        "--key",
        &ada,
    ]);
    let v3 = place.amended(money, "Every amount names its currency, always.", &v1);
    let words = place.run(&["show", money]).stdout;
    let others = words.split("other versions:\n").nth(1).unwrap();
    let at_v1 = others.find(&format!("  {v1} ")).unwrap();
    let at_v2 = others.find(&format!("    {v2} ")).unwrap();
    assert!(at_v1 < at_v2, "{words}");
    assert!(!others.contains(&v3), "{words}");
    let shown = place.show(money);
    let bases: Vec<(&str, Value)> = shown["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|version| {
            (
                version["version"].as_str().unwrap(),
                version["base"].clone(),
            )
        })
        .collect();
    assert_eq!(
        bases,
        [
            (v1.as_str(), json!(null)),
            (v2.as_str(), json!(v1)),
            (v3.as_str(), json!(v1)),
        ]
    );
}

#[test]
fn a_claim_named_as_a_source_and_changed() {
    let place = Place::new();
    let (ada, resident, client) = two_claims(&place);
    let decision = socket(&place, &["--source", RESIDENT, "--changes", CLIENT]);
    let version = decision["version"].as_str().unwrap().to_owned();
    // A proposed version counts while none is accepted.
    let shown = place.show(RESIDENT);
    assert_eq!(
        shown["source_of"],
        json!([{"claim": SOCKET, "version": version, "meant": resident}])
    );
    assert_eq!(shown["changed_by"], json!([]));
    let shown = place.show(CLIENT);
    assert_eq!(
        shown["changed_by"],
        json!([{"claim": SOCKET, "version": version, "meant": client}])
    );
    place.accepted(SOCKET, &version, &ada);
    let words = place.run(&["show", RESIDENT]).stdout;
    assert!(
        words.contains(&format!(
            "source of:\n  {SOCKET}@{version}, on {RESIDENT}@{resident}\n"
        )),
        "{words}"
    );
    // A newer proposal that names no source does not count while the
    // accepted version stands.
    let body = place.decision_body();
    place.json(&[
        "propose",
        "decision",
        SOCKET,
        "The runner serves a socket.",
        "--body",
        &body,
        "--amends",
        &version,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(place.show(RESIDENT)["source_of"][0]["version"], version);
}

#[test]
fn a_name_in_a_body_is_no_edge() {
    let place = Place::new();
    two_claims(&place);
    let body = place.file(
        "body.md",
        &format!("Breaks the rule:\n- a status that {RESIDENT} lacks\n"),
    );
    place.proposed_with_body("status-on-a-socket", "Status is read from a socket.", &body);
    assert_eq!(place.show(RESIDENT)["source_of"], json!([]));
}

#[test]
fn the_same_answer_after_the_views_are_built_again() {
    let place = Place::new();
    two_claims(&place);
    let mockup = place.file("mockup.svg", "<svg/>\n");
    socket(
        &place,
        &[
            "--source",
            RESIDENT,
            "--changes",
            CLIENT,
            "--origin",
            &mockup,
        ],
    );
    let before = place.run(&["show", RESIDENT, "--json"]).stdout;
    let rows: i64 = place
        .sqlite()
        .query_row("SELECT count(*) FROM edges", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 3);
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], json!([]), "{verified}");
    place.tables_deleted();
    let after = place.run(&["show", RESIDENT, "--json"]).stdout;
    assert_eq!(before, after);
}

#[test]
fn a_version_from_before_the_edges_keeps_its_fingerprint() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    let claim = last_claim_of(&place, 2);
    for edge in ["source", "changes", "origin"] {
        assert_eq!(claim.get(edge), None, "{claim}");
    }
    place.tables_deleted();
    assert_eq!(
        place.show(&format!("money-has-currency@{version}"))["status"],
        "accepted"
    );
}

/// The claim of the entry numbered `seq`.
fn last_claim_of(place: &Place, seq: usize) -> Value {
    let signed: Value =
        serde_json::from_str(place.log()[seq - 1]["signed"].as_str().unwrap()).unwrap();
    signed["claim"].clone()
}

#[test]
fn views_of_the_form_before_the_edges_are_built_again() {
    let place = Place::new();
    two_claims(&place);
    let decision = socket(&place, &["--source", RESIDENT]);
    let before = place.run(&["show", RESIDENT, "--json"]).stdout;
    // Views as the release before the edges wrote them: form 5, with no
    // table of edges.
    place.sqlite().execute_batch("DROP TABLE edges;").unwrap();
    place.older_form();
    let after = place.run(&["show", RESIDENT, "--json"]).stdout;
    assert_eq!(before, after);
    let shown: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(shown["source_of"][0]["version"], decision["version"]);
}

#[test]
fn a_narrative_with_its_includes() {
    let place = Place::new();
    place.made();
    let status = place.proposed(
        "status-read-from-events",
        "A record never holds its status.",
    );
    let narrative = place.file("narrative.md", support::NARRATIVE);
    let answer = place.json(&[
        "propose",
        "narrative",
        "boom-end-to-end",
        "Boom, end to end",
        "--body",
        &narrative,
        "--includes",
        "status-read-from-events",
        "--provenance",
        "run-1",
    ]);
    let edge = format!("status-read-from-events@{status}");
    assert_eq!(answer["includes"], json!([edge]));
    assert_eq!(last_claim(&place)["includes"], json!([edge]));
}

#[test]
fn an_outline_with_its_narratives() {
    let place = Place::new();
    place.made();
    let end_to_end = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let records = place.narrative(
        "change-records",
        "Boom's change record",
        support::NARRATIVE,
        &[],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = place.json(&[
        "propose",
        "outline",
        "boomdrive-design-book",
        "The design book of Boomdrive",
        "--view",
        "book",
        "--narrative",
        "change-records",
        "--narrative",
        "boom-end-to-end",
        "--provenance",
        "run-1",
    ]);
    let edges = json!([
        format!("change-records@{records}"),
        format!("boom-end-to-end@{end_to_end}")
    ]);
    assert_eq!(answer["narratives"], edges);
    assert_eq!(last_claim(&place)["narratives"], edges);
}

// A version names its cause.

const CAUSE: &str = "names-no-plan";
const MONEY: &str = "money-has-currency";

/// A store with `money-has-currency` accepted by ada and `names-no-plan`
/// proposed, giving ada's key, money's version and the cause's version.
fn money_and_cause(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    (ada, money, cause)
}

#[test]
fn a_revision_with_its_cause() {
    let place = Place::new();
    let (_, money, cause) = money_and_cause(&place);
    let answer = place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Each amount names its currency.",
        "--amends",
        &money,
        "--cause",
        CAUSE,
        "--provenance",
        "run-1",
    ]);
    let stored = format!("{CAUSE}@{cause}");
    assert_eq!(answer["cause"], json!(stored));
    assert_eq!(last_claim(&place)["cause"], json!(stored));
    let version = answer["version"].as_str().unwrap();
    let shown = place.run(&["show", &format!("{MONEY}@{version}")]);
    assert_eq!(shown.code, 0, "{shown:?}");
    assert!(
        shown
            .stdout
            .contains(&format!("cause: {stored}\n  A claim names no plan.\n")),
        "{}",
        shown.stdout
    );
    assert_eq!(
        place.show(&format!("{MONEY}@{version}"))["cause"][0]["claim"],
        CAUSE
    );
}

#[test]
fn a_cause_that_the_store_does_not_hold() {
    let place = Place::new();
    let (_, money, _) = money_and_cause(&place);
    let before = place.log().len();
    place.refused(
        &[
            "propose",
            "invariant",
            MONEY,
            "Each amount names its currency.",
            "--amends",
            &money,
            "--cause",
            "no-such-claim",
            "--provenance",
            "run-1",
        ],
        "no-such-claim",
    );
    assert_eq!(place.log().len(), before);
}

#[test]
fn a_cause_names_another_claim() {
    let place = Place::new();
    let (_, money, _) = money_and_cause(&place);
    place.refused(
        &[
            "propose",
            "invariant",
            MONEY,
            "Each amount names its currency.",
            "--amends",
            &money,
            "--cause",
            &format!("{MONEY}@{money}"),
            "--provenance",
            "run-1",
        ],
        "--amends",
    );
}

/// `status-on-a-socket` proposed with each origin of `origins`.
fn from_origins(place: &Place, origins: &[&str]) -> boom::cli::Outcome {
    let mut args = vec![
        "propose",
        "invariant",
        "status-on-a-socket",
        "Status is read from a socket.",
        "--provenance",
        "run-1",
    ];
    for origin in origins {
        args.extend(["--origin", origin]);
    }
    place.run(&args)
}

#[test]
fn a_narrative_from_an_elaboration() {
    let place = Place::new();
    place.made();
    let reference = "elaboration:boom/the-design-book";
    let answer = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &["--origin", reference],
    );
    let origin = json!([{
        "repository": "boom",
        "elaboration": "the-design-book",
        "reference": reference,
    }]);
    assert_eq!(answer["origin"], origin);
    assert_eq!(
        last_claim(&place)["origin"],
        json!([{"elaboration": {"repository": "boom", "name": "the-design-book"}}])
    );
    let version = answer["version"].as_str().unwrap();
    let target = format!("boom-end-to-end@{version}");
    assert_eq!(place.show(&target)["origin"], origin);
    let words = place.run(&["show", &target]);
    assert!(
        words.stdout.contains(&format!("origin: {reference}\n")),
        "{words:?}"
    );
}

#[test]
fn an_elaboration_in_its_form() {
    let place = Place::new();
    place.made();
    for (origin, words) in [
        (
            "elaboration:boom",
            "an elaboration is elaboration:<repository>/<name>",
        ),
        (
            "elaboration:boom/The_Book",
            "an elaboration's name is lowercase letters, digits and hyphens",
        ),
        (
            "elaboration:boom/-the-book",
            "beginning and ending with a letter or a digit",
        ),
        ("elaboration:boom/", "an elaboration's name is"),
        (
            "elaboration:Boom/the-book",
            "a repository's name is kebab case",
        ),
    ] {
        let outcome = from_origins(&place, &[origin]);
        assert_eq!(outcome.code, 2, "{origin}: {outcome:?}");
        assert!(outcome.stderr.contains(words), "{origin}: {outcome:?}");
    }
    let sounding = from_origins(&place, &["elaboration:boom/design--the-book-2"]);
    assert_eq!(sounding.code, 0, "{sounding:?}");
    assert_eq!(place.log().len(), 2);
}

#[test]
fn a_version_names_one_elaboration_at_most() {
    let place = Place::new();
    place.made();
    let outcome = from_origins(&place, &["elaboration:boom/one", "elaboration:boom/two"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains("a version came from one elaboration at most"),
        "{outcome:?}"
    );
    assert_eq!(place.log().len(), 1);
    let beside = from_origins(
        &place,
        &[
            "elaboration:boom/one",
            &format!("git:sluice@{COMMIT}:design/overview.svg"),
        ],
    );
    assert_eq!(beside.code, 0, "{beside:?}");
}

#[test]
fn two_elaborations_appended_by_hand_count_for_nothing() {
    let place = Place::new();
    place.made();
    let mut claim = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "status-on-a-socket",
        "Status is read from a socket.",
        Vec::new(),
        None,
        None,
        None,
    );
    claim.origin = ["one", "two"]
        .map(|name| boom::claim::Origin::Elaboration {
            repository: "boom".to_owned(),
            name: name.to_owned(),
        })
        .to_vec();
    claim.version = claim.fingerprint(None);
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.append_by_hand(&entry, None);
    let proposed = place.log().pop().unwrap();
    assert_eq!(proposed["counted"], false, "{proposed}");
    assert!(
        proposed["reason"]
            .as_str()
            .unwrap()
            .contains("a version came from one elaboration at most"),
        "{proposed}"
    );
    let shown = place.run(&["show", "status-on-a-socket"]);
    assert_eq!(shown.code, 2, "{shown:?}");
}

// A version names the intent versions it came from

const ORDERS: &str = "orders-ship-in-a-day";
const SHIPS: &str = "each-order-ships-in-a-day";

/// ada's own version of the intent `orders-ship-in-a-day`, in progress,
/// giving ada's key and its words.
fn an_intent(place: &Place) -> (String, String) {
    let ada = place.made();
    let answer = place.json(&[
        "intent",
        "propose",
        ORDERS,
        "Each order ships within a day.",
        "--key",
        &ada,
    ]);
    (ada, answer["version"].as_str().unwrap().to_owned())
}

/// An agent's proposal of the invariant `each-order-ships-in-a-day` with
/// `extra`, giving its answer.
fn from_intents(place: &Place, extra: &[&str]) -> Value {
    let mut args = vec![
        "propose",
        "invariant",
        SHIPS,
        "Each order ships within a day of its payment.",
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    place.json(&args)
}

/// A claim proposed with `--intent <name>` stores the intent's words.
#[test]
fn a_claim_from_an_intent() {
    let place = Place::new();
    let (_, v1) = an_intent(&place);
    let answer = from_intents(&place, &["--intent", ORDERS]);
    assert_eq!(answer["intents"], json!([format!("{ORDERS}@{v1}")]));
    assert_eq!(
        last_claim(&place)["intents"],
        json!([format!("{ORDERS}@{v1}")])
    );
}

/// One intent version given two times is stored one time.
#[test]
fn one_intent_given_two_times() {
    let place = Place::new();
    let (_, v1) = an_intent(&place);
    let named = format!("{ORDERS}@{v1}");
    from_intents(&place, &["--intent", &named, "--intent", &named]);
    assert_eq!(last_claim(&place)["intents"], json!([named]));
}

/// Two versions of one intent are refused: a version names each intent
/// one time.
#[test]
fn two_versions_of_one_intent() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let v2 = place.json(&[
        "intent",
        "propose",
        ORDERS,
        "Each order ships within a day, weekends too.",
        "--amends",
        &v1,
        "--key",
        &ada,
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.refused(
        &[
            "propose",
            "invariant",
            SHIPS,
            "Each order ships within a day of its payment.",
            "--intent",
            &format!("{ORDERS}@{v1}"),
            "--intent",
            &format!("{ORDERS}@{v2}"),
            "--provenance",
            "run-1",
        ],
        "a version names each intent one time",
    );
}

/// An intent that the log does not hold is refused.
#[test]
fn an_intent_that_the_log_does_not_hold() {
    let place = Place::new();
    place.made();
    place.refused(
        &[
            "propose",
            "invariant",
            SHIPS,
            "Each order ships within a day of its payment.",
            "--intent",
            "no-such-intent",
            "--provenance",
            "run-1",
        ],
        "no intent holds the name no-such-intent",
    );
}

/// `boom supersede` of an accepted decision with `--intent` stores the
/// intent's words in the new version.
#[test]
fn a_supersession_from_an_intent() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let body = place.decision_body();
    let one = place.json(&[
        "propose",
        "decision",
        "orders-ship-from-one-store",
        "Orders ship from one store.",
        "--body",
        &body,
        "--system",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("orders-ship-from-one-store", &one, &ada);
    let answer = place.json(&[
        "supersede",
        "orders-ship-from-one-store",
        "orders-ship-from-each-store",
        "Orders ship from the store nearest the buyer.",
        "--body",
        &body,
        "--reason",
        "The nearest store ships faster.",
        "--intent",
        ORDERS,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["intents"], json!([format!("{ORDERS}@{v1}")]));
    let claim = last_claim(&place);
    assert_eq!(claim["intents"], json!([format!("{ORDERS}@{v1}")]));
    assert_eq!(
        claim["supersedes"],
        json!([{
            "claim": format!("orders-ship-from-one-store@{one}"),
            "reason": "The nearest store ships faster.",
        }])
    );
}

// A next version serves the intents of the version before it

/// The version that an answer of boom gives.
fn version_in(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// A next version of `each-order-ships-in-a-day` that amends `base`, by
/// an agent, with `extra`, giving its answer.
fn next_version(place: &Place, base: &str, extra: &[&str]) -> Value {
    let mut args = vec![
        "propose",
        "invariant",
        SHIPS,
        "Each order ships within a day of its payment, weekends too.",
        "--amends",
        base,
        "--provenance",
        "run-2",
    ];
    args.extend(extra);
    place.json(&args)
}

/// An accepted version serves an intent in progress, and a next version
/// that names no intent serves it too, at its newest version, stored as if
/// the proposal had named it. The answer says where it came from, and the
/// intent has the next version among its claims.
#[test]
fn a_next_version_serves_the_intents_of_the_one_before() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let first = version_in(&from_intents(&place, &["--intent", ORDERS]));
    place.accepted(SHIPS, &first, &ada);
    let v2 = version_in(&place.json(&[
        "intent",
        "propose",
        ORDERS,
        "Each order ships within a day, weekends too.",
        "--amends",
        &v1,
        "--key",
        &ada,
    ]));
    let answer = next_version(&place, &first, &[]);
    let carried = json!([format!("{ORDERS}@{v2}")]);
    assert_eq!(answer["intents"], carried, "{answer}");
    assert_eq!(answer["intents_from"], "base");
    assert_eq!(answer["intents_left"], json!([]));
    assert_eq!(
        answer["serves"],
        json!([format!(
            "intent: {ORDERS}@{v2}, carried over from {SHIPS}@{first}, which serves {ORDERS}@{v1}"
        )])
    );
    assert_eq!(last_claim(&place)["intents"], carried);
    assert_eq!(place.event_names().last().unwrap(), "v5.Proposed");
    let second = version_in(&answer);
    let shown = place.json(&["intent", "show", ORDERS]);
    assert!(
        shown["claims"]
            .as_array()
            .unwrap()
            .iter()
            .any(|claim| claim["version"] == json!(second)),
        "{shown}"
    );
    // The same version as a proposal that names the intent.
    let named = next_version(&place, &first, &["--intent", ORDERS]);
    assert_eq!(named["version"], json!(second));
}

/// A next version that names another intent serves that one alone, and the
/// answer says that the proposal names it.
#[test]
fn a_next_version_that_names_other_intents() {
    let place = Place::new();
    let (ada, _) = an_intent(&place);
    let first = version_in(&from_intents(&place, &["--intent", ORDERS]));
    let tracked = version_in(&place.json(&[
        "intent",
        "propose",
        "orders-are-tracked",
        "Each order is tracked until it arrives.",
        "--key",
        &ada,
    ]));
    let answer = next_version(&place, &first, &["--intent", "orders-are-tracked"]);
    let named = format!("orders-are-tracked@{tracked}");
    assert_eq!(answer["intents"], json!([named]), "{answer}");
    assert_eq!(answer["intents_from"], "proposal");
    assert_eq!(
        answer["serves"],
        json!([format!("intent: {named}, which the proposal names")])
    );
    assert_eq!(last_claim(&place)["intents"], json!([named]));
}

/// `--no-intent` gives a next version that serves none, and the answer
/// says that the proposal says so. With `--intent` too, it is refused.
#[test]
fn a_next_version_that_serves_no_intent() {
    let place = Place::new();
    an_intent(&place);
    let first = version_in(&from_intents(&place, &["--intent", ORDERS]));
    let entries = place.log().len();
    let both = place.run(&[
        "propose",
        "invariant",
        SHIPS,
        "Each order ships within a day of its payment, weekends too.",
        "--amends",
        &first,
        "--intent",
        ORDERS,
        "--no-intent",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(both.code, 2, "{both:?}");
    assert_eq!(place.log().len(), entries);
    let answer = next_version(&place, &first, &["--no-intent"]);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(answer["intents_from"], "proposal");
    assert_eq!(
        answer["serves"],
        json!(["it serves no intent: the proposal says so"])
    );
    assert_eq!(last_claim(&place).get("intents"), None);
}

/// Of a version that serves a done intent, a canceled one and one in
/// progress, a next version serves the last alone, and the answer names
/// the two others with their states.
#[test]
fn a_next_version_leaves_an_intent_that_ended() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let intent = |name: &str, subject: &str| {
        version_in(&place.json(&["intent", "propose", name, subject, "--key", &ada]))
    };
    let tracked = intent(
        "orders-are-tracked",
        "Each order is tracked until it arrives.",
    );
    let wrapped = intent("gifts-are-wrapped", "Each gift is wrapped.");
    let first = version_in(&from_intents(
        &place,
        &[
            "--intent",
            ORDERS,
            "--intent",
            "gifts-are-wrapped",
            "--intent",
            "orders-are-tracked",
        ],
    ));
    place.json(&["intent", "done", ORDERS, "--key", &ada]);
    place.json(&["intent", "cancel", "gifts-are-wrapped", "--key", &ada]);
    let answer = next_version(&place, &first, &[]);
    assert_eq!(
        answer["intents"],
        json!([format!("orders-are-tracked@{tracked}")]),
        "{answer}"
    );
    assert_eq!(
        answer["intents_left"],
        json!([
            {"intent": format!("{ORDERS}@{v1}"), "state": "done"},
            {"intent": format!("gifts-are-wrapped@{wrapped}"), "state": "canceled"},
        ])
    );
    assert_eq!(
        answer["serves"][0],
        json!(format!(
            "not carried over from {SHIPS}@{first}: {ORDERS}@{v1}, whose intent is done"
        ))
    );
}

/// Where the one intent of the version before is done, the next version
/// serves none, and the answer names the intent and says so.
#[test]
fn a_next_version_whose_every_intent_ended() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let first = version_in(&from_intents(&place, &["--intent", ORDERS]));
    place.json(&["intent", "done", ORDERS, "--key", &ada]);
    let answer = next_version(&place, &first, &[]);
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(
        answer["intents_left"],
        json!([{"intent": format!("{ORDERS}@{v1}"), "state": "done"}])
    );
    assert_eq!(
        answer["serves"][1],
        json!(format!(
            "it serves no intent: each one of the version before it, {SHIPS}@{first}, has ended; --intent names one"
        ))
    );
    assert_eq!(last_claim(&place).get("intents"), None);
}

/// A first version that names no intent, and a next version of it, serve
/// none, and each answer says so, in its words too.
#[test]
fn a_version_that_serves_no_intent_says_so() {
    let place = Place::new();
    place.made();
    let answer = from_intents(&place, &[]);
    assert_eq!(answer["intents_from"], Value::Null, "{answer}");
    assert_eq!(
        answer["serves"],
        json!(["it serves no intent: it is a first version, and the proposal names none; --intent names one"])
    );
    let first = version_in(&answer);
    let outcome = place.run(&[
        "propose",
        "invariant",
        SHIPS,
        "Each order ships within a day of its payment, weekends too.",
        "--amends",
        &first,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        outcome.stdout.contains(&format!(
            "\nit serves no intent: the version before it, {SHIPS}@{first}, serves none; --intent names one\n"
        )),
        "{outcome:?}"
    );
}

/// `boom supersede` with an accepted claim to keep proposes that claim's
/// next version, which serves the intents of its accepted version.
#[test]
fn a_supersession_that_keeps_a_claim_keeps_its_intents() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let kept = version_in(&from_intents(&place, &["--intent", ORDERS]));
    place.accepted(SHIPS, &kept, &ada);
    let twin = "orders-ship-within-a-day";
    let retired = place.proposed(twin, "Orders ship within a day.");
    place.accepted(twin, &retired, &ada);
    let answer = place.json(&[
        "supersede",
        twin,
        SHIPS,
        "--reason",
        "a duplicate",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["intents"], json!([format!("{ORDERS}@{v1}")]));
    assert_eq!(answer["intents_from"], "base", "{answer}");
}

// A version's intents are part of its content

/// The same words with one more `--intent` give a second version, with a
/// different fingerprint.
#[test]
fn one_more_intent() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let first = from_intents(&place, &["--intent", ORDERS])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let other = place.json(&[
        "intent",
        "propose",
        "orders-are-tracked",
        "Each order is tracked until it arrives.",
        "--key",
        &ada,
    ]);
    let second = from_intents(
        &place,
        &[
            "--amends",
            &first,
            "--intent",
            &format!("{ORDERS}@{v1}"),
            "--intent",
            "orders-are-tracked",
        ],
    );
    assert_ne!(second["version"], json!(first));
    assert_eq!(
        second["intents"],
        json!([
            format!("{ORDERS}@{v1}"),
            format!("orders-are-tracked@{}", other["version"].as_str().unwrap())
        ])
    );
}

/// Versions proposed with no intent, as before intents came, have the
/// fingerprints that their entries name once this boom builds its views
/// again, and their entries name no intents.
#[test]
fn a_version_from_before_intents() {
    let place = Place::new();
    let ada = place.made();
    let resident = place.proposed(RESIDENT, "flume has one resident on each host.");
    place.accepted(RESIDENT, &resident, &ada);
    let client = place.json(&[
        "propose",
        "invariant",
        CLIENT,
        "Each host holds one GitHub client.",
        "--source",
        RESIDENT,
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.tables_deleted();
    for entry in place.log() {
        if entry["act"] != "proposed" {
            continue;
        }
        let signed: Value = serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
        assert_eq!(signed["claim"].get("intents"), None, "{signed}");
        let name = signed["claim"]["name"].as_str().unwrap();
        let version = signed["claim"]["version"].as_str().unwrap();
        assert_eq!(place.show(&format!("{name}@{version}"))["version"], version);
    }
    assert_eq!(place.status(CLIENT, &client), "proposed");
    assert_eq!(place.status(RESIDENT, &resident), "accepted");
}

// boom show gives the intents of a version

/// `boom show` of a version that names `orders-ship-in-a-day@<v1>` gives
/// it with its subject and the intent's state now, done once ada marks it
/// done.
#[test]
fn a_versions_intents_shown() {
    let place = Place::new();
    let (ada, v1) = an_intent(&place);
    let shipped = from_intents(&place, &["--intent", &format!("{ORDERS}@{v1}")])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.json(&["intent", "done", ORDERS, "--key", &ada]);
    let shown = place.show(&format!("{SHIPS}@{shipped}"));
    assert_eq!(
        shown["intents"],
        json!([{
            "intent": ORDERS,
            "version": v1,
            "subject": "Each order ships within a day.",
            "state": "done",
        }])
    );
    let outcome = place.run(&["show", &format!("{SHIPS}@{shipped}")]);
    assert!(
        outcome.stdout.contains(&format!(
            "intent: {ORDERS}@{v1}, done: Each order ships within a day."
        )),
        "{outcome:?}"
    );
}

// A link to a claim that left force is out of date.

const TOTAL: &str = "no-refund-over-the-total";
const HAND: &str = "refunds-are-checked-by-hand";

/// `<name>@<version>` as its version.
fn version_of(claim: &str) -> &str {
    claim.split_once('@').unwrap().1
}

/// A store with ada and `no-refund-over-the-total@<n1>`, accepted; gives
/// ada's key and the claim.
fn a_total(place: &Place) -> (String, String) {
    let ada = place.made();
    let (kind, name, statement, _) = support::RETIRED[0];
    let n1 = place.of_shop(kind, name, statement, &[]);
    place.json(&["accept", &n1, "--key", &ada]);
    (ada, n1)
}

/// `refund-within-payment@<r1>` proposed and accepted, which supersedes
/// `claim`.
fn taken_out(place: &Place, key: &str, claim: &str) -> String {
    let r1 = place.retiring(&[claim.to_owned()]);
    place.json(&["accept", &r1, "--key", key]);
    r1
}

/// Asserts that `link`, a link of an answer to `claim`, is out of date
/// since `by` superseded the claim.
fn left_by(link: &Value, claim: &str, by: &str) {
    assert_eq!(link["claim"], TOTAL, "{link}");
    assert_eq!(link["version"], version_of(claim), "{link}");
    assert_eq!(link["out_of_date"], true, "{link}");
    assert_eq!(link["accepted"], Value::Null, "{link}");
    assert_eq!(link["superseded_by"], by, "{link}");
}

#[test]
fn left_force_a_source_that_left_force() {
    let place = Place::new();
    let (ada, n1) = a_total(&place);
    let decision = place.of_shop("decision", HAND, "A person checks.", &["--source", &n1]);
    let r1 = taken_out(&place, &ada, &n1);
    let words = place.run(&["show", &decision]).stdout;
    assert!(
        words.contains(&format!(
            "source: {n1}, out of date: {r1} superseded {TOTAL}\n"
        )),
        "{words}"
    );
    left_by(&place.show(&decision)["source"][0], &n1, &r1);
}

#[test]
fn left_force_an_include_and_a_cause_that_left_force() {
    let place = Place::new();
    let (ada, n1) = a_total(&place);
    let story = place.narrative(
        "refunds-end-to-end",
        "Refunds, end to end",
        support::NARRATIVE,
        &["--includes", &n1],
    );
    let story = format!("refunds-end-to-end@{}", story["version"].as_str().unwrap());
    place.json(&["accept", &story, "--key", &ada]);
    let first = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &first, &ada);
    let caused = place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names one currency.",
        "--amends",
        &first,
        "--cause",
        &n1,
        "--provenance",
        "run-2",
    ]);
    let caused = format!("{MONEY}@{}", caused["version"].as_str().unwrap());
    let r1 = taken_out(&place, &ada, &n1);
    left_by(&place.show(&story)["includes"][0], &n1, &r1);
    left_by(&place.show(&caused)["cause"][0], &n1, &r1);
    for shown in [&story, &caused] {
        let words = place.run(&["show", shown]).stdout;
        assert!(
            words.contains(&format!("{n1}, out of date: {r1} superseded {TOTAL}")),
            "{shown}: {words}"
        );
    }
}

#[test]
fn left_force_a_covered_claim_that_left_force() {
    let place = Place::new();
    let (ada, n1) = a_total(&place);
    let plan = place.file("plan.md", "# The plan\n");
    place.json(&["approve", &plan, "--covers", TOTAL, "--key", &ada]);
    let approval = place.log().last().unwrap()["act_hash"]
        .as_str()
        .unwrap()
        .to_owned();
    let root = place.dir.path().join("openspec/changes/refunds");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("proposal.md"), "## Why\n").unwrap();
    std::fs::write(root.join("tasks.md"), "- [ ] 1.1 Build it\n").unwrap();
    place.json(&[
        "record",
        "change",
        "shop:refunds",
        "--approval",
        &approval,
        "--unit",
        "refunds",
        "--bolt",
        "b-1",
        "--covers",
        TOTAL,
        "--provenance",
        "run-1",
    ]);
    let r1 = taken_out(&place, &ada, &n1);
    let walked = place.json(&["lineage", &approval]);
    left_by(&walked["entry"]["covers"][0], &n1, &r1);
    let shown = place.json(&["show", "shop:refunds"]);
    left_by(&shown["versions"][0]["covers"][0], &n1, &r1);
    for args in [["lineage", &approval], ["show", "shop:refunds"]] {
        let words = place.run(&args).stdout;
        assert!(
            words.contains(&format!("{n1}, out of date: {r1} superseded {TOTAL}")),
            "{args:?}: {words}"
        );
    }
}

#[test]
fn left_force_a_link_behind_a_claim_that_moved_on_and_then_left_force() {
    let place = Place::new();
    let (ada, n1) = a_total(&place);
    let decision = place.of_shop("decision", HAND, "A person checks.", &["--source", &n1]);
    let n2 = place.amended(
        TOTAL,
        "The refunds of an order have a limit.",
        version_of(&n1),
    );
    place.accepted(TOTAL, &n2, &ada);
    let r1 = taken_out(&place, &ada, &format!("{TOTAL}@{n2}"));
    left_by(&place.show(&decision)["source"][0], &n1, &r1);
}

#[test]
fn left_force_a_link_to_a_claim_that_came_back() {
    let place = Place::new();
    let (ada, n1) = a_total(&place);
    let decision = place.of_shop("decision", HAND, "A person checks.", &["--source", &n1]);
    taken_out(&place, &ada, &n1);
    let m1 = place.of_shop("invariant", TOTAL, "Refunds stop at the total.", &[]);
    place.json(&["accept", &m1, "--key", &ada]);
    let source = place.show(&decision)["source"][0].clone();
    assert_eq!(source["out_of_date"], true, "{source}");
    assert_eq!(source["accepted"], version_of(&m1), "{source}");
    assert_eq!(source["superseded_by"], Value::Null, "{source}");
    let words = place.run(&["show", &decision]).stdout;
    assert!(
        words.contains(&format!("source: {n1}, out of date: {m1} is accepted\n")),
        "{words}"
    );
}

#[test]
fn left_force_a_link_to_a_draft() {
    let place = Place::new();
    place.made();
    let d1 = place.of_shop("invariant", TOTAL, "A draft of a rule.", &[]);
    let decision = place.of_shop("decision", HAND, "A person checks.", &["--source", &d1]);
    place.amended(TOTAL, "A second draft of a rule.", version_of(&d1));
    let source = place.show(&decision)["source"][0].clone();
    assert_eq!(source["out_of_date"], false, "{source}");
    assert_eq!(source["superseded_by"], Value::Null, "{source}");
    let words = place.run(&["show", &decision]).stdout;
    assert!(words.contains(&format!("source: {d1}\n")), "{words}");
}
