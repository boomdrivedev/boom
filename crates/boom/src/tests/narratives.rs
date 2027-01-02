//! A narrative: a claim of the kind `narrative`, with a title and a body
//! of Markdown text, the claims it includes at the version each meant,
//! and the paragraphs of its body; a person accepts it, and no one checks
//! it.

use super::support;

use serde_json::{json, Value};
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const STATUS: &str = "status-read-from-events";
const STATUS_WORDS: &str = "A record never holds its status.";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

#[test]
fn a_narrative_proposed() {
    let place = Place::new();
    place.made();
    let answer = place.narrative(NAME, TITLE, NARRATIVE, &["--repository", "boom"]);
    assert_eq!(answer["kind"], "narrative");
    let shown = place.show(NAME);
    assert_eq!(shown["kind"], "narrative");
    assert_eq!(shown["versions"].as_array().unwrap().len(), 1);
    assert_eq!(shown["newest"]["status"], "proposed");
    assert_eq!(shown["newest"]["statement"], TITLE);
    assert_eq!(shown["newest"]["body"], NARRATIVE);
    assert_eq!(shown["newest"]["repositories"], json!(["boom"]));
}

#[test]
fn a_narrative_with_its_title_and_body() {
    let place = Place::new();
    place.made();
    place.narrative(NAME, TITLE, NARRATIVE, &[]);
    assert_eq!(place.show(NAME)["kind"], "narrative");
}

#[test]
fn a_narrative_with_no_body() {
    let place = Place::new();
    place.made();
    place.refused(
        &["propose", "narrative", NAME, TITLE, "--provenance", "run-1"],
        "a narrative needs a body",
    );
}

#[test]
fn a_body_that_is_not_text() {
    let place = Place::new();
    place.made();
    let file = place.dir.path().join("narrative.md");
    std::fs::write(&file, [0x23, 0x20, 0xff, 0xfe, 0x0a]).unwrap();
    let file = support::path_arg(&file);
    place.refused(
        &[
            "propose",
            "narrative",
            NAME,
            TITLE,
            "--body",
            &file,
            "--provenance",
            "run-1",
        ],
        "the body of a narrative is UTF-8 text",
    );
}

#[test]
fn a_claim_that_the_store_does_not_hold() {
    let place = Place::new();
    place.made();
    let file = place.file("narrative.md", NARRATIVE);
    place.refused(
        &[
            "propose",
            "narrative",
            NAME,
            TITLE,
            "--body",
            &file,
            "--includes",
            "record-0005",
            "--provenance",
            "run-1",
        ],
        "record-0005",
    );
}

#[test]
fn includes_on_a_decision() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    let body = place.decision_body();
    place.refused(
        &[
            "propose",
            "decision",
            "amounts-in-cents",
            "Amounts are in cents.",
            "--body",
            &body,
            "--includes",
            STATUS,
            "--provenance",
            "run-1",
        ],
        "only a narrative includes claims",
    );
}

#[test]
fn a_narrative_included() {
    let place = Place::new();
    place.made();
    place.narrative(NAME, TITLE, NARRATIVE, &[]);
    let file = place.file("other.md", "Another narrative.\n");
    place.refused(
        &[
            "propose",
            "narrative",
            "boom-for-a-reader",
            "Boom, for a reader",
            "--body",
            &file,
            "--includes",
            NAME,
            "--provenance",
            "run-1",
        ],
        "a narrative includes claims of other kinds",
    );
}

#[test]
fn a_paragraphs_fingerprint() {
    let place = Place::new();
    place.made();
    let answer = place.narrative(NAME, TITLE, NARRATIVE, &[]);
    let shown = place.show(&format!("{NAME}@{}", version(&answer)));
    let second = &shown["paragraphs"][2];
    assert_eq!(second["number"], 2);
    assert_eq!(
        second["fingerprint"],
        boom::sha256_hex(b"Boom keeps claims.")[..12]
    );
}

/// The number and the kind of each paragraph of the version `answer`
/// names, as `boom show --json` gives them.
fn numbered(place: &Place, name: &str, answer: &Value) -> Vec<(u64, String)> {
    place.show(&format!("{name}@{}", version(answer)))["paragraphs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["number"].as_u64().unwrap(),
                p["kind"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_heading_text_and_a_list() {
    let place = Place::new();
    place.made();
    let answer = place.narrative(
        NAME,
        TITLE,
        "# Boom\n\nBoom keeps claims.\n\n- An agent proposes.\n- A person accepts.\n",
        &[],
    );
    assert_eq!(
        numbered(&place, NAME, &answer),
        [
            (0, "statement".to_owned()),
            (1, "heading".to_owned()),
            (2, "text".to_owned()),
            (3, "item".to_owned()),
            (4, "item".to_owned()),
        ]
    );
}

#[test]
fn a_thematic_break() {
    let place = Place::new();
    place.made();
    let answer = place.narrative(NAME, TITLE, "Before.\n\n---\n\nAfter.\n", &[]);
    assert_eq!(
        numbered(&place, NAME, &answer),
        [
            (0, "statement".to_owned()),
            (1, "text".to_owned()),
            (2, "text".to_owned()),
        ]
    );
}

#[test]
fn the_statement_as_paragraph_0() {
    let place = Place::new();
    place.made();
    let status = place.proposed(STATUS, STATUS_WORDS);
    let shown = place.show(&format!("{STATUS}@{status}"));
    assert_eq!(
        shown["paragraphs"],
        json!([{
            "number": 0,
            "fingerprint": boom::sha256_hex(STATUS_WORDS.as_bytes())[..12],
            "kind": "statement",
            "words": STATUS_WORDS,
        }])
    );
}

#[test]
fn the_paragraphs_of_a_decision_in_words() {
    let place = Place::new();
    place.made();
    let body = place.file(
        "decision.md",
        &support::decision_of("## Context\n\nThe shop needs *one*\nway.\n"),
    );
    let answer = place.json(&[
        "propose",
        "decision",
        "one-way",
        "The shop takes one way.",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]);
    let outcome = place.run(&[
        "show",
        &format!("one-way@{}", version(&answer)),
        "--paragraphs",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        outcome.stdout.starts_with(
            "\u{b6}0 statement: The shop takes one way.\n\u{b6}1 heading: Context\n\u{b6}2 text: The shop needs one way.\n\u{b6}3 heading: Options\n"
        ),
        "{outcome:?}"
    );
}

#[test]
fn the_paragraphs_of_a_claim_with_no_version_named() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    place.refused(
        &["show", STATUS, "--paragraphs"],
        "--paragraphs gives the paragraphs of one version, <name>@<version>",
    );
}

/// The kinds of the paragraphs of `body`, a narrative's body that names
/// `parts.svg` beside it, as `boom show --json` gives them.
fn kinds_with_an_image(body: &str) -> Vec<String> {
    let place = Place::new();
    place.made();
    std::fs::write(
        place.dir.path().join("parts.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#,
    )
    .unwrap();
    let answer = place.narrative(NAME, TITLE, body, &[]);
    let shown = place.show(&format!("{NAME}@{}", version(&answer)));
    assert!(
        shown["body"].as_str().unwrap().contains("](blob:sha256-"),
        "{shown}"
    );
    shown["paragraphs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["kind"].as_str().unwrap().to_owned())
        .collect()
}

/// An image alone on its lines is a paragraph of its own.
#[test]
fn an_image_alone() {
    assert_eq!(
        kinds_with_an_image("# The parts\n\n![The parts](parts.svg)\n\nBoom keeps claims.\n"),
        ["statement", "heading", "image", "text"]
    );
}

/// An image in a sentence stays in the paragraph of its sentence.
#[test]
fn an_image_in_a_sentence() {
    assert_eq!(
        kinds_with_an_image("See ![the parts](parts.svg) here.\n"),
        ["statement", "text"]
    );
}

/// A diagram in a body is a paragraph of code, kept as its source.
#[test]
fn a_diagram_is_a_paragraph() {
    let place = Place::new();
    place.made();
    let block = "```mermaid\nflowchart LR\n  a --> b\n```";
    let body = format!("# The steps\n\n{block}\n");
    let answer = place.narrative(NAME, TITLE, &body, &[]);
    let shown = place.show(&format!("{NAME}@{}", version(&answer)));
    let paragraphs = shown["paragraphs"].as_array().unwrap();
    let kinds: Vec<&str> = paragraphs
        .iter()
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["statement", "heading", "code"], "{shown}");
    assert_eq!(
        paragraphs[2]["fingerprint"],
        boom::sha256_hex(block.as_bytes())[..12]
    );
}

#[test]
fn a_design_accepted_with_one_touch() {
    let place = Place::new();
    let ada = place.made();
    let status = place.proposed(STATUS, STATUS_WORDS);
    let appended = place.proposed("events-are-appended", "boom appends an event.");
    let narrative = version(&place.narrative(
        NAME,
        TITLE,
        NARRATIVE,
        &["--includes", STATUS, "--includes", "events-are-appended"],
    ));
    let before = place.keys.signatures();
    let answer = place.json(&[
        "accept",
        &format!("{STATUS}@{status}"),
        &format!("events-are-appended@{appended}"),
        &format!("{NAME}@{narrative}"),
        "--key",
        &ada,
    ]);
    assert_eq!(
        place.keys.signatures(),
        before + 1,
        "the key signs one time"
    );
    assert_eq!(answer["accepted"].as_array().unwrap().len(), 3);
    for (name, version) in [
        (STATUS, &status),
        ("events-are-appended", &appended),
        (NAME, &narrative),
    ] {
        assert_eq!(place.status(name, version), "accepted", "{name}");
    }
}

#[test]
fn an_include_out_of_date() {
    let place = Place::new();
    let ada = place.made();
    let first = place.proposed(STATUS, STATUS_WORDS);
    place.accepted(STATUS, &first, &ada);
    place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]);
    let second = place.amended(STATUS, "A record never holds its own status.", &first);
    place.accepted(STATUS, &second, &ada);
    let shown = place.show(NAME);
    let include = &shown["newest"]["includes"][0];
    assert_eq!(include["claim"], STATUS);
    assert_eq!(include["version"], first);
    assert_eq!(include["out_of_date"], true);
    assert_eq!(include["accepted"], second);
    let words = place.run(&["show", NAME]).stdout;
    assert!(
        words.contains(&format!(
            "includes: {STATUS}@{first}, out of date: {STATUS}@{second} is accepted"
        )),
        "{words}"
    );
}

#[test]
fn an_open_note_shown() {
    let place = Place::new();
    place.made_by("chuck");
    let answer = place.narrative(NAME, TITLE, NARRATIVE, &[]);
    let target = format!("{NAME}@{}", version(&answer));
    let note = place.noted(&target, 3, "Say what a drive is.");
    let shown = place.show(&target);
    assert_eq!(
        shown["notes"],
        json!([{
            "note": note["note"],
            "claim": NAME,
            "version": version(&answer),
            "paragraph": 3,
            "fingerprint": note["fingerprint"],
            "selected": null,
            "person": "chuck",
            "words": "Say what a drive is.",
            "at": 1_763_424_000u64,
            "entry": note["entry"],
            "elaboration": null,
            "correlation": null,
            "status": "open",
            "answer": null,
        }])
    );
    let words = place.run(&["show", &target]).stdout;
    assert!(words.contains("on paragraph 3"), "{words}");
    assert!(words.contains("  open\n"), "{words}");
}

#[test]
fn a_narrative_is_found_by_its_words_and_queried_with_its_body() {
    let place = Place::new();
    let ada = place.made();
    let answer = place.narrative(NAME, TITLE, NARRATIVE, &["--repository", "boom"]);
    place.accepted(NAME, &version(&answer), &ada);
    let found = place.json(&["search", "proposes", "--repository", "boom"]);
    assert_eq!(found["claims"][0]["name"], NAME);
    let query = place.json(&["query", "--repository", "boom"]);
    assert_eq!(query["claims"][0]["kind"], "narrative");
    assert_eq!(
        query["claims"][0]["body"],
        boom::sha256_hex(NARRATIVE.as_bytes())
    );
}

// A narrative binds one level

#[test]
fn a_narrative_of_one_repository() {
    let place = Place::new();
    place.made();
    place.narrative(NAME, TITLE, NARRATIVE, &["--repository", "boom"]);
}

/// The arguments of a proposal of the narrative with `extra`.
fn narrative_args<'a>(file: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["propose", "narrative", NAME, TITLE, "--body", file];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    args
}

#[test]
fn a_narrative_of_two_repositories() {
    let place = Place::new();
    place.made();
    let file = place.file("narrative.md", NARRATIVE);
    place.refused(
        &narrative_args(&file, &["--repository", "boom", "--repository", "sluice"]),
        "a narrative binds one level",
    );
}

#[test]
fn a_narrative_of_a_repository_and_a_context() {
    let place = Place::new();
    place.made();
    place.json(&[
        "propose",
        "context",
        "sluice-host-process",
        "The one process of sluice on a host.",
        "--path",
        "sluice:crates/sluice/src/host_process/**",
        "--provenance",
        "run-1",
    ]);
    let file = place.file("narrative.md", NARRATIVE);
    place.refused(
        &narrative_args(
            &file,
            &["--repository", "sluice", "--context", "sluice-host-process"],
        ),
        "a narrative binds one level",
    );
}

#[test]
fn an_amendment_keeps_one_level() {
    let place = Place::new();
    place.made();
    let v1 = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--repository", "boom"]));
    let file = place.file("again.md", "Again.\n");
    let answer = place.json(&narrative_args(&file, &["--amends", &v1]));
    assert_eq!(answer["repositories"], json!(["boom"]));
}

// The judge's page of a narrative

/// The judge's page of `name` at `version` in the place's store, with the
/// image address `blob:sha256-`, as JSON.
fn judges_page(place: &Place, name: &str, version: &str) -> Value {
    let page = place
        .opened()
        .read(|conn| boom_judge::host::narrative(name, version, "blob:sha256-", conn))
        .unwrap();
    serde_json::from_str(&page).unwrap()
}

/// The numbers of the paragraphs that `claim` follows on `page`, and
/// whether `unnamed` gives it.
fn placed(page: &Value, claim: &str) -> (Vec<u64>, bool) {
    let follows = page["paragraphs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|paragraph| {
            paragraph["claims"]
                .as_array()
                .unwrap()
                .iter()
                .any(|included| included["claim"] == claim)
        })
        .map(|paragraph| paragraph["number"].as_u64().unwrap())
        .collect();
    let unnamed = page["unnamed"]
        .as_array()
        .unwrap()
        .iter()
        .any(|included| included["claim"] == claim);
    (follows, unnamed)
}

#[test]
fn the_judges_page_gives_its_paragraphs() {
    let place = Place::new();
    place.made();
    let body =
        "# What Boom is\n\nBoom keeps claims.\n\n- An agent proposes.\n- A person accepts.\n";
    let v = version(&place.narrative(NAME, TITLE, body, &[]));
    let page = judges_page(&place, NAME, &v);
    let shown = place.show(&format!("{NAME}@{v}"));
    assert_eq!(page["claim"], NAME);
    assert_eq!(page["kind"], "narrative");
    assert_eq!(page["version"], v.as_str());
    let paragraphs = page["paragraphs"].as_array().unwrap();
    let numbers: Vec<u64> = paragraphs
        .iter()
        .map(|p| p["number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [0, 1, 2, 3, 4]);
    let kinds: Vec<&str> = paragraphs
        .iter()
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["statement", "heading", "text", "item", "item"]);
    for paragraph in paragraphs {
        let shown = shown["paragraphs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|shown| shown["number"] == paragraph["number"])
            .unwrap();
        assert_eq!(paragraph["fingerprint"], shown["fingerprint"], "{page}");
    }
}

#[test]
fn the_judges_page_gives_a_claim_at_its_paragraph() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    let body = "# What Boom is\n\nA record never holds its status: `status-read-from-events` says how.\n\nBoom keeps claims.\n";
    let v = version(&place.narrative(NAME, TITLE, body, &["--includes", STATUS]));
    let page = judges_page(&place, NAME, &v);
    assert_eq!(placed(&page, STATUS), (vec![2], false), "{page}");
}

#[test]
fn the_judges_page_gives_a_claim_that_two_paragraphs_name_after_the_first() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    let body = "# What Boom is\n\nA record never holds its status: `status-read-from-events` says how.\n\nBoom keeps claims.\n\nSo `status-read-from-events` holds for each record.\n";
    let v = version(&place.narrative(NAME, TITLE, body, &["--includes", STATUS]));
    let page = judges_page(&place, NAME, &v);
    assert_eq!(placed(&page, STATUS), (vec![2], false), "{page}");
}

#[test]
fn the_judges_page_gives_a_claim_that_no_paragraph_names_as_unnamed() {
    let place = Place::new();
    place.made();
    place.proposed("events-are-appended", "boom appends an event.");
    let v = version(&place.narrative(
        NAME,
        TITLE,
        NARRATIVE,
        &["--includes", "events-are-appended"],
    ));
    let page = judges_page(&place, NAME, &v);
    assert_eq!(
        placed(&page, "events-are-appended"),
        (vec![], true),
        "{page}"
    );
}

#[test]
fn the_judges_page_gives_a_claim_that_the_title_names_as_unnamed() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    let v = version(&place.narrative(
        NAME,
        "Boom, and status-read-from-events",
        "# What Boom is\n\nBoom keeps claims.\n",
        &["--includes", STATUS],
    ));
    let page = judges_page(&place, NAME, &v);
    assert_eq!(placed(&page, STATUS), (vec![], true), "{page}");
}

#[test]
fn the_judges_page_of_a_version_that_is_no_narrative() {
    let place = Place::new();
    place.made();
    let status = place.proposed(STATUS, STATUS_WORDS);
    place.narrative(NAME, TITLE, NARRATIVE, &[]);
    let page = judges_page(&place, STATUS, &status);
    assert_eq!(page["kind"], "invariant", "{page}");
    let paragraphs = page["paragraphs"].as_array().unwrap();
    assert_eq!(paragraphs.len(), 1, "{page}");
    assert_eq!(paragraphs[0]["number"], 0);
    assert_eq!(paragraphs[0]["claims"], json!([]));
    assert_eq!(page["unnamed"], json!([]));
    assert_eq!(judges_page(&place, NAME, &status), Value::Null);
}

#[test]
fn the_judges_page_of_a_version_that_the_tables_do_not_hold() {
    let place = Place::new();
    place.made();
    place.proposed(STATUS, STATUS_WORDS);
    assert_eq!(judges_page(&place, STATUS, "000000000000"), Value::Null);
    assert_eq!(
        judges_page(&place, "no-such-claim", "000000000000"),
        Value::Null
    );
}

#[test]
fn the_judges_page_of_an_invariant() {
    let place = Place::new();
    place.made();
    let status = place.proposed(STATUS, STATUS_WORDS);
    let page = judges_page(&place, STATUS, &status);
    let shown = place.show(&format!("{STATUS}@{status}"));
    assert_eq!(page["kind"], "invariant");
    let paragraph = &page["paragraphs"][0];
    assert_eq!(paragraph["number"], 0);
    assert_eq!(paragraph["kind"], "statement");
    assert_eq!(
        paragraph["fingerprint"],
        shown["paragraphs"][0]["fingerprint"]
    );
    assert_eq!(paragraph["words"], shown["paragraphs"][0]["words"]);
    assert_eq!(page["unnamed"], json!([]));
}

/// The judge's page of the first version of the decision `one-way`, with
/// the statement `statement` and the context `context`.
fn a_decisions_page(place: &Place, statement: &str, context: &str) -> Value {
    let file = place.file("decision.md", &support::decision_of(context));
    let v = version(&place.json(&[
        "propose",
        "decision",
        "one-way",
        statement,
        "--body",
        &file,
        "--provenance",
        "run-1",
    ]));
    judges_page(place, "one-way", &v)
}

#[test]
fn the_judges_page_of_a_decision() {
    let place = Place::new();
    place.made();
    let page = a_decisions_page(
        &place,
        "The shop takes one way.",
        "## Context\n\nThe shop needs one way.\n\nWe take this one.\n",
    );
    let kinds: Vec<(u64, &str)> = page["paragraphs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["number"].as_u64().unwrap(), p["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        kinds[..7],
        [
            (0, "statement"),
            (1, "heading"),
            (2, "text"),
            (3, "text"),
            (4, "heading"),
            (5, "item"),
            (6, "item"),
        ]
    );
}

#[test]
fn the_judges_page_gives_a_paragraphs_words() {
    let place = Place::new();
    place.made();
    let page = a_decisions_page(
        &place,
        "The shop takes one way.",
        "## Context\n\nBoom keeps *every*  claim in \n`the log`.\n",
    );
    assert_eq!(
        page["paragraphs"][2]["words"],
        "Boom keeps every claim in the log."
    );
}

#[test]
fn the_judges_page_gives_the_statements_paragraph() {
    let place = Place::new();
    place.made();
    let page = a_decisions_page(
        &place,
        "A record <b>never</b> holds its status.",
        "## Context\n\nThe shop needs one way.\n",
    );
    let statement = &page["paragraphs"][0];
    assert_eq!(
        statement["words"],
        "A record <b>never</b> holds its status."
    );
    assert_eq!(
        statement["html"],
        "<p>A record &lt;b&gt;never&lt;/b&gt; holds its status.</p>"
    );
    assert_eq!(statement["claims"], json!([]));
}

#[test]
fn the_judges_page_gives_an_included_claim_as_json() {
    let place = Place::new();
    let ada = place.made();
    let status = place.proposed(STATUS, STATUS_WORDS);
    place.accepted(STATUS, &status, &ada);
    let v = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let page = judges_page(&place, NAME, &v);
    assert_eq!(
        page["paragraphs"][3]["claims"],
        json!([{
            "claim": STATUS,
            "version": status,
            "kind": "invariant",
            "statement": STATUS_WORDS,
            "status": "accepted",
        }]),
        "{page}"
    );
}

#[test]
fn the_judges_page_gives_an_included_version_that_a_later_version_superseded() {
    let place = Place::new();
    let ada = place.made();
    let first = place.proposed(STATUS, STATUS_WORDS);
    place.accepted(STATUS, &first, &ada);
    let v = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let second = place.amended(STATUS, "A record never holds its own status.", &first);
    place.accepted(STATUS, &second, &ada);
    let page = judges_page(&place, NAME, &v);
    let included = &page["paragraphs"][3]["claims"][0];
    assert_eq!(included["version"], first.as_str(), "{page}");
    assert_eq!(included["status"], "superseded", "{page}");
}
