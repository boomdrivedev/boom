//! `boom rules`: the text that an agent starts with, each accepted rule
//! of a repository on one line, whole; its order; the entry that it
//! names, which moves only with its claims; and its JSON.

use super::hooks_store::version;
use super::support;

use support::Place;

const QUEUE: &str = "the-queue-lands-one-at-a-time";
const QUEUE_WORDS: &str = "The queue lands one branch at a time.";
const HOST: &str = "sluice-host";
const HOST_WORDS: &str = "The host process of sluice.";
const HOST_GLOB: &str = "sluice:crates/sluice/src/host_process/**";

/// Proposes `args` as an agent, giving the version.
fn proposed(place: &Place, args: &[&str]) -> String {
    let mut all = vec!["propose"];
    all.extend(args);
    all.extend(["--provenance", "run-1"]);
    version(&place.json(&all))
}

/// Proposes `args`, `<kind> <name> …`, and accepts the version with
/// `key`, giving the version and the entry of the accept.
fn accepted(place: &Place, key: &str, args: &[&str]) -> (String, u64) {
    let version = proposed(place, args);
    let answer = place.accepted(args[1], &version, key);
    (version, answer["entry"].as_u64().unwrap())
}

/// What the store gives as the newest entry that changed the text of
/// `sluice`.
fn changed_in(place: &Place) -> u64 {
    let mut store = boom::store::Store::open(&place.location()).unwrap();
    store
        .read(|db| {
            let contexts = boom::store::contexts_in(db, "sluice")?;
            boom::store::rules_changed_in(db, "sluice", &contexts)
        })
        .unwrap()
}

// The newest entry that changed the text

#[test]
fn the_newest_entry_that_changed_the_text() {
    let place = Place::new();
    let ada = place.made();
    assert_eq!(changed_in(&place), 0, "nothing accepted");

    let sluice = ["--repository", "sluice"];
    let flume = ["--repository", "flume"];
    let rule = |name: &'static str, words: &'static str, extra: &[&'static str]| {
        let mut args = vec!["invariant", name, words];
        args.extend(extra);
        args
    };

    // An accept.
    let (queue, entry) = accepted(&place, &ada, &rule(QUEUE, QUEUE_WORDS, &sluice));
    assert_eq!(changed_in(&place), entry, "an accept");

    // A draft, a draft that a newer draft superseded, a rejected version
    // and a rule of another repository change nothing.
    let draft = proposed(&place, &rule("a-draft", "A draft holds.", &sluice));
    let newer = place.amended("a-draft", "A newer draft holds.", &draft);
    assert_eq!(changed_in(&place), entry, "a draft");
    let rejected = place.run(&[
        "reject",
        &format!("a-draft@{newer}"),
        "--reason",
        "no",
        "--key",
        &ada,
    ]);
    assert_eq!(rejected.code, 0, "{rejected:?}");
    assert_eq!(changed_in(&place), entry, "a rejected version");
    accepted(&place, &ada, &rule("of-flume", "Flume has it.", &flume));
    assert_eq!(changed_in(&place), entry, "a rule of flume");

    // An amendment.
    let amended = place.amended(QUEUE, "The queue lands one at a time.", &queue);
    let entry = place.accepted(QUEUE, &amended, &ada)["entry"]
        .as_u64()
        .unwrap();
    assert_eq!(changed_in(&place), entry, "an amendment");

    // An amendment that moves a claim to another repository, and then a
    // version of the claim there.
    let (moves, _) = accepted(&place, &ada, &rule("it-moves", "It moves.", &sluice));
    let mut args = rule("it-moves", "It moved.", &flume);
    args.extend(["--amends", &moves]);
    let (moved, entry) = accepted(&place, &ada, &args);
    assert_eq!(changed_in(&place), entry, "a claim that moved away");
    let again = place.amended("it-moves", "It moved for good.", &moved);
    place.accepted("it-moves", &again, &ada);
    assert_eq!(changed_in(&place), entry, "a claim of flume now");

    // A claim that a version of another repository's claim supersedes.
    accepted(&place, &ada, &rule("it-retires", "It retires.", &sluice));
    let successor = version(&place.json(&[
        "supersede",
        "it-retires",
        "its-successor",
        "Its successor holds in flume.",
        "--reason",
        "flume has it now",
        "--provenance",
        "run-2",
    ]));
    let waits = changed_in(&place);
    let entry = place.accepted("its-successor", &successor, &ada)["entry"]
        .as_u64()
        .unwrap();
    assert!(waits < entry);
    assert_eq!(changed_in(&place), entry, "a claim superseded");
}

/// A context whose new globs leave the repository takes its invariants
/// with it.
#[test]
fn the_newest_entry_that_changed_the_text_with_a_context() {
    let place = Place::new();
    let ada = place.made();
    let (host, entry) = accepted(
        &place,
        &ada,
        &["context", HOST, HOST_WORDS, "--path", HOST_GLOB],
    );
    assert_eq!(changed_in(&place), entry, "a context that comes");
    let one = [
        "invariant",
        "one-read",
        "One read at a time.",
        "--context",
        HOST,
    ];
    let (read, entry) = accepted(&place, &ada, &one);
    assert_eq!(changed_in(&place), entry, "an invariant of the context");
    let (_, entry) = accepted(
        &place,
        &ada,
        &[
            "context",
            HOST,
            HOST_WORDS,
            "--path",
            "flume:src/host/**",
            "--amends",
            &host,
        ],
    );
    assert_eq!(changed_in(&place), entry, "a context that leaves");
    let again = place.amended("one-read", "One read at one time.", &read);
    place.accepted("one-read", &again, &ada);
    assert_eq!(changed_in(&place), entry, "an invariant of flume's context");
}

/// A term of the whole system that the repository's own term replaces is
/// not in the text.
#[test]
fn the_newest_entry_that_changed_the_text_with_a_term() {
    let place = Place::new();
    let ada = place.made();
    let (system, entry) = accepted(
        &place,
        &ada,
        &["term", "link", "A name of an entry.", "--system"],
    );
    assert_eq!(changed_in(&place), entry, "the whole system's term");
    let (_, entry) = accepted(
        &place,
        &ada,
        &["term", "link", "A wire.", "--repository", "sluice"],
    );
    assert_eq!(changed_in(&place), entry, "the repository's own term");
    accepted(
        &place,
        &ada,
        &[
            "term",
            "link",
            "The name of one entry.",
            "--system",
            "--amends",
            &system,
        ],
    );
    assert_eq!(changed_in(&place), entry, "a term that it stands over");
}
