//! The signed part of a person's act on an intent, which boom's judge
//! writes from the store's tables alone, held byte for byte to what
//! `boom intent accept`, `reject`, `split`, `done`, `reopen` and `cancel`
//! give a person's key to sign on the same store, and its refusals to the
//! command's words
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
//! a-person-accepts-rejects-or-splits-an-intents-version;
//! an-intent-is-proposed-in-progress-done-or-canceled).
//!
//! So is a person's new intent, which the page asks for and `boom intent
//! propose --key` writes (what-a-member-makes-is-approved-by-their-act).
//!
//! No key signs those: the store is the example `intents`, brought in as
//! its events stand, and the key that a command asks for its signature
//! keeps the bytes and makes none. The last tests sign, in a store of their
//! own: an act with a field that boom does not know, which boom reads past
//! (a-reader-ignores-properties-its-pinned-set-lacks).

use std::path::Path;
use std::sync::Mutex;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use boom::db::{Db, Row, SqlValue, Stopped};
use boom::sign::{Key, Keys, SignError, Signer};
use boom::Failure;
use boom_judge::act::{self, AskedOfIntent, Ending, IntentMove};
use serde_json::{json, Value};
use ssh_key::PublicKey;

use super::examples::examples;
use super::support::Place;

/// The acts on an intent, each the word of its command.
const ACTS: [&str; 6] = ["accept", "reject", "split", "done", "reopen", "cancel"];

const CARD: &str = "card-checkout-in-under-a-minute";
const GIFT: &str = "gift-wrap-at-checkout";
const ORDERS: &str = "orders-ship-in-a-day";
const RETURNS: &str = "returns-within-a-month";

/// The digest of what a yes starts, the second example of the schema's
/// `starts`.
const STARTS: &str = "378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957";

/// A person's key that no one touches: it keeps each namespace and message
/// that a command asks it to sign, and signs none.
struct Untouched {
    public_key: PublicKey,
    asked: Mutex<Vec<(String, Vec<u8>)>>,
    told: Mutex<String>,
}

impl Untouched {
    /// The one message that a command asked the key to sign, taken.
    fn message(&self) -> Vec<u8> {
        let mut asked = self.asked.lock().unwrap();
        assert_eq!(asked.len(), 1, "a command asks its key to sign one time");
        let (namespace, message) = asked.remove(0);
        assert_eq!(namespace, boom::sign::NAMESPACE);
        message
    }
}

struct UntouchedSigner<'a>(&'a Untouched);

impl Signer for UntouchedSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.0.public_key
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> Result<String, SignError> {
        self.0
            .asked
            .lock()
            .unwrap()
            .push((namespace.to_owned(), message.to_owned()));
        Err(SignError::NotSigned {
            program: "no program".into(),
            why: "no one touched the key".to_owned(),
        })
    }

    fn tell(&self, words: &str) {
        self.0.told.lock().unwrap().push_str(words);
    }
}

impl Keys for Untouched {
    fn signer(&self, _key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        Ok(Box::new(UntouchedSigner(self)))
    }
}

/// The example `intents`, a place whose store holds its events, and the
/// key of its person ada, which no one touches.
fn intents() -> (Value, Place, Untouched) {
    let (_, example) = examples()
        .into_iter()
        .find(|(name, _)| name == "intents")
        .expect("examples/ holds intents");
    let place = Place::new();
    let events = example["events"].as_array().unwrap();
    place
        .opened()
        .commit_inputs(
            events
                .iter()
                .map(|event| {
                    boom::ledger::raw(event["name"].as_str().unwrap(), event["args"].clone())
                        .unwrap()
                })
                .collect(),
        )
        .unwrap();
    // Each event takes the client and the session of the example's log,
    // which the tree's heads hold and each signed act names, and the store
    // builds its tables again from that log.
    for event in events {
        place
            .eventlog()
            .execute(
                "UPDATE eventlog SET clientId = ?1, sessionId = ?2 WHERE seqNumGlobal = ?3",
                rusqlite::params![
                    event["client"].as_str().unwrap(),
                    event["session"].as_str().unwrap(),
                    event["number"].as_i64().unwrap(),
                ],
            )
            .unwrap();
    }
    place.tables_deleted();
    let registered: Value =
        serde_json::from_str(events[0]["args"]["signed"].as_str().unwrap()).unwrap();
    let key = Untouched {
        public_key: PublicKey::from_openssh(registered["key"].as_str().unwrap()).unwrap(),
        asked: Mutex::new(Vec::new()),
        told: Mutex::new(String::new()),
    };
    (example, place, key)
}

/// The arguments of the command that makes the act `asked` of an intent.
fn command(asked: &Value) -> Vec<String> {
    let mut args = vec![
        "intent".to_owned(),
        asked["act"].as_str().unwrap().to_owned(),
        format!(
            "{}@{}",
            asked["intent"].as_str().unwrap(),
            asked["version"].as_str().unwrap()
        ),
    ];
    for made in asked["into"].as_array().into_iter().flatten() {
        args.push("--into".to_owned());
        args.push(format!(
            "{}={}",
            made["name"].as_str().unwrap(),
            made["subject"].as_str().unwrap()
        ));
    }
    args.extend(["--key".to_owned(), "ada".to_owned()]);
    args
}

/// Runs the command that makes the act `asked` with `key`, at the time
/// that it asks.
fn run(place: &mut Place, key: &Untouched, asked: &Value) -> boom::cli::Outcome {
    place.at(asked["at"].as_u64().unwrap());
    let args = command(asked);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    place.run_with(key, &args)
}

/// What the judge gives for `asked` from the place's tables, through the
/// interface that the WebAssembly module exports.
fn judged(place: &Place, asked: &Value) -> Result<Value, Failure> {
    place
        .opened()
        .read(|db| boom_judge::host::act(&asked.to_string(), db).map_err(Failure::from))
        .map(|given| serde_json::from_str(&given).unwrap())
}

/// For each act on an intent of the example `intents`, one of each word,
/// the judge's `signed`, which the example holds, is byte for byte what the
/// command gives the person's key to sign on the same store, and its `signed_data` the bytes
/// that a signature signs over them.
#[test]
fn the_judges_bytes_are_the_commands() {
    let (example, mut place, key) = intents();
    let before = place.log();
    let mut words = Vec::new();
    for act in example["acts"].as_array().unwrap() {
        let asked = &act["asked"];
        if asked["intent"].is_null() {
            continue;
        }
        let outcome = run(&mut place, &key, asked);
        assert!(
            outcome.stderr.contains("no one touched the key"),
            "{asked}: {outcome:?}"
        );
        let message = key.message();
        assert_eq!(
            act["signed"].as_str().unwrap().as_bytes(),
            message,
            "{asked}"
        );
        let given = judged(&place, asked).unwrap();
        assert_eq!(
            given["signed"].as_str().unwrap().as_bytes(),
            message,
            "{asked}"
        );
        assert_eq!(
            URL_SAFE_NO_PAD
                .decode(given["signed_data"].as_str().unwrap())
                .unwrap(),
            boom::sign::signed_data(&message),
            "{asked}"
        );
        words.push(asked["act"].as_str().unwrap().to_owned());
    }
    words.sort_unstable();
    let mut each = ACTS;
    each.sort_unstable();
    assert_eq!(words, each);
    assert_eq!(place.log(), before, "an act that no key signed is appended");
}

/// The act `act` of ada's on `intent@version`, read up to the last event
/// of the example `intents`.
fn asked(act: &str, intent: &str, version: &str) -> Value {
    json!({
        "act": act,
        "intent": intent,
        "version": version,
        "person": "ada",
        "at": 1_763_424_000,
        "fixed": 15,
    })
}

/// The split of `intent@version` into the intents named, each with a
/// subject.
fn split(intent: &str, version: &str, into: &[&str]) -> Value {
    let mut split = asked("split", intent, version);
    split["into"] = into
        .iter()
        .map(|name| json!({"name": name, "subject": "A buyer returns an order."}))
        .collect();
    split
}

/// The judge refuses each act that the state of an intent does not allow
/// with the words that the command refuses it with, and no key is asked to
/// sign.
#[test]
fn the_judges_refusals_are_the_commands() {
    let (example, mut place, key) = intents();
    let version = |table: &str, column: &str, name: &str| {
        example["tables"][table]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap()[column]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let words = |name| version("intents", "words", name);
    let waits = version("intent_versions", "version", RETURNS);
    let none = "000000000000";
    let cases = [
        (
            asked("accept", "no-such-intent", none),
            "no intent holds the name no-such-intent".to_owned(),
        ),
        (
            asked("accept", RETURNS, none),
            format!("the intent {RETURNS} holds no version {none}"),
        ),
        (
            asked("reject", CARD, &words(CARD)),
            format!(
                "the version {CARD}@{} is accepted and waits on no answer",
                words(CARD)
            ),
        ),
        (
            split(CARD, &words(CARD), &["one-part", "another-part"]),
            format!(
                "the version {CARD}@{} is accepted and waits on no answer",
                words(CARD)
            ),
        ),
        (
            split(RETURNS, &waits, &["one-part", ORDERS]),
            format!("an intent holds {ORDERS}: a split makes two new intents"),
        ),
        (
            split(RETURNS, &waits, &["one-part", "one-part"]),
            "a split makes two intents of two names: it names one-part twice".to_owned(),
        ),
        (
            asked("done", RETURNS, &waits),
            format!("the intent {RETURNS} is proposed: only an intent in progress is marked done"),
        ),
        (
            asked("reopen", GIFT, &words(GIFT)),
            format!("the intent {GIFT} is canceled: only a done intent is reopened"),
        ),
        (
            asked("cancel", ORDERS, &words(ORDERS)),
            format!("the intent {ORDERS} is done: only an intent in progress is canceled"),
        ),
        (
            asked("done", CARD, none),
            format!(
                "the words of {CARD} are {}: an act on it names its words, and this one names {none}",
                words(CARD)
            ),
        ),
    ];
    for (asked, words) in cases {
        let outcome = run(&mut place, &key, &asked);
        assert_eq!(outcome.code, 2, "{asked}: {outcome:?}");
        assert!(outcome.stderr.contains(&words), "{asked}: {outcome:?}");
        match judged(&place, &asked) {
            Err(Failure::Refused(why)) => assert_eq!(why, words, "{asked}"),
            other => panic!("the judge refuses {asked}: {other:?}"),
        }
    }
    assert!(key.asked.lock().unwrap().is_empty());
}

/// ada's mark done and cancel that the log holds already: the command adds
/// nothing and asks for no signature, and the judge gives no signed part,
/// naming the entry.
#[test]
fn an_act_that_the_log_holds() {
    let (example, mut place, key) = intents();
    for (act, name) in [("done", ORDERS), ("cancel", GIFT)] {
        let row = example["tables"]["intents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap();
        let asked = asked(act, name, row["words"].as_str().unwrap());
        let outcome = run(&mut place, &key, &asked);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        match judged(&place, &asked) {
            Err(Failure::Refused(why)) => assert_eq!(
                why,
                format!(
                    "the act repeats entry {}, and adds nothing",
                    row["changed_in"]
                )
            ),
            other => panic!("the judge gives no act for {asked}: {other:?}"),
        }
    }
    assert!(key.asked.lock().unwrap().is_empty());
}

/// The judge refuses an act on an intent that it does not read, and one of
/// no one that the store registers, or read up to an entry with no head
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_an_act_on_an_intent() {
    let (example, place, _) = intents();
    let accept = example["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|act| &act["asked"])
        .find(|asked| asked["intent"] == RETURNS && asked["act"] == "accept")
        .unwrap();
    let changed = |field: &str, value: Value| {
        let mut asked = accept.clone();
        asked[field] = value;
        asked
    };
    let without = |field: &str| {
        let mut asked = accept.clone();
        asked.as_object_mut().unwrap().remove(field);
        asked
    };
    let starting = |act: &str| {
        let mut asked = changed("act", json!(act));
        asked["starts"] = json!(STARTS);
        asked
    };
    let cases = [
        (without("act"), "the act has no act"),
        (without("version"), "the act has no version"),
        (without("person"), "the act has no person"),
        (without("at"), "the act has no at"),
        (without("fixed"), "the act has no fixed"),
        (
            changed("act", json!("drop")),
            "an act on an intent is propose, accept, reject, split, done, reopen or cancel: drop is not",
        ),
        (
            changed("into", json!([{"name": "one-part", "subject": "One."}])),
            "only a split names the intents it makes: this act is accept",
        ),
        (
            changed("act", json!("split")),
            "a split makes two intents: this one makes 0",
        ),
        (
            changed("starts", json!("9A".repeat(32))),
            "an accept names what it starts by its digest, 64 lowercase hexadecimal characters: starts is not",
        ),
        (
            starting("reject"),
            "only an accept names what it starts: this act is reject",
        ),
        (
            starting("done"),
            "only an accept names what it starts: this act is done",
        ),
        (
            changed("claim", json!(RETURNS)),
            "the act is not as boom reads it: unknown field `claim`, expected one of `act`, `intent`, `version`, `person`, `at`, `fixed`, `into`, `starts`",
        ),
        (
            changed("at", json!(1.5)),
            "at is a time in seconds, a whole number of 0 or more: 1.5 is not",
        ),
        (
            changed("person", json!("zed")),
            "no person zed is registered",
        ),
        (
            changed("fixed", json!(16)),
            "the store's tree holds no head at entry 16",
        ),
    ];
    for (asked, words) in cases {
        match judged(&place, &asked) {
            Err(Failure::Refused(why)) => assert_eq!(why, words, "{asked}"),
            other => panic!("the judge refuses {asked}: {other:?}"),
        }
    }
}

/// What the person reads before their key signs `asked`.
fn told(place: &mut Place, key: &Untouched, asked: &Value) -> String {
    let outcome = run(place, key, asked);
    assert!(
        outcome.stderr.contains("no one touched the key"),
        "{asked}: {outcome:?}"
    );
    key.message();
    std::mem::take(&mut *key.told.lock().unwrap())
}

/// Before their key signs, the person reads the words that they sign: the
/// version's subject and its body, and for a split each subject that it
/// makes. A control character, and one that turns the words around it,
/// shows as its escape.
#[test]
fn the_person_reads_the_words_that_they_sign() {
    let (example, mut place, key) = intents();
    let first = example["tables"]["intent_versions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == RETURNS)
        .unwrap()["version"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        told(&mut place, &key, &asked("accept", RETURNS, &first)),
        format!(
            "This act accepts the intent {RETURNS}@{first}: A buyer returns an order within a month.\n"
        )
    );
    let body = place.dir.path().join("body.md");
    std::fs::write(&body, "Pay it back.\n\u{1b}[1AShip it.\n").unwrap();
    let proposed = place.json(&[
        "intent",
        "propose",
        RETURNS,
        "A buyer keeps \u{1b}[2K\u{202e}an order.",
        "--amends",
        &first,
        "--body",
        body.to_str().unwrap(),
        "--provenance",
        "run-3",
    ]);
    let version = proposed["version"].as_str().unwrap();
    let words = format!(
        "{RETURNS}@{version}: A buyer keeps \\u{{1b}}[2K\\u{{202e}}an order.\n  Pay it back.\n  \\u{{1b}}[1AShip it.\n"
    );
    for (act, does) in [("accept", "accepts"), ("reject", "rejects")] {
        assert_eq!(
            told(&mut place, &key, &asked(act, RETURNS, version)),
            format!("This act {does} the intent {words}")
        );
    }
    let split = split(RETURNS, version, &["one-part", "another-part"]);
    let read = told(&mut place, &key, &split);
    let made = |name: &str| {
        let from = boom::entry::Named {
            name: RETURNS.to_owned(),
            version: version.to_owned(),
        };
        let made = boom::intent::version(name, None, "A buyer returns an order.", None, Some(from));
        format!("  {name}@{}: A buyer returns an order.\n", made.version)
    };
    assert_eq!(
        read,
        format!(
            "This act splits the intent {words}It makes these intents:\n{}{}",
            made("one-part"),
            made("another-part")
        )
    );
}

/// The split that the log holds from ada, again, adds nothing; another
/// split of the same version is refused, and never answered as that one.
#[test]
fn another_split_is_not_the_split_that_the_log_holds() {
    let (example, mut place, key) = intents();
    let signed: Value =
        serde_json::from_str(example["events"][3]["args"]["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["answer"], "split");
    let (name, version) = (
        signed["name"].as_str().unwrap(),
        signed["version"].as_str().unwrap(),
    );
    let mut same = asked("split", name, version);
    same["into"] = signed["into"]
        .as_array()
        .unwrap()
        .iter()
        .map(|made| json!({"name": made["name"], "subject": made["subject"]}))
        .collect();
    let outcome = run(&mut place, &key, &same);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    match judged(&place, &same) {
        Err(Failure::Refused(why)) => {
            assert_eq!(why, "the act repeats entry 4, and adds nothing");
        }
        other => panic!("the judge gives no act that the log holds: {other:?}"),
    }
    let other = split(name, version, &["one-part", "another-part"]);
    let words = format!("the version {name}@{version} is rejected and waits on no answer");
    let outcome = run(&mut place, &key, &other);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains(&words), "{outcome:?}");
    match judged(&place, &other) {
        Err(Failure::Refused(why)) => assert_eq!(why, words),
        other => panic!("the judge refuses another split: {other:?}"),
    }
    assert!(key.asked.lock().unwrap().is_empty());
}

/// The judge refuses each act of the example, on an intent and on a batch,
/// where the person had read up to entry 6 alone, before each version that
/// waits or is an intent's words was proposed, but for the card's, which
/// entry 4 proposed.
#[test]
fn an_act_on_a_version_that_its_person_had_not_read() {
    let (example, place, _) = intents();
    let mut refused = 0;
    for act in example["acts"].as_array().unwrap() {
        let mut asked = act["asked"].clone();
        if asked["intent"] == CARD {
            continue;
        }
        asked["fixed"] = json!(6);
        match judged(&place, &asked) {
            Err(Failure::Refused(why)) => {
                assert!(why.contains(act::UNREAD_VERSION), "{asked}: {why}");
                assert!(
                    why.contains(asked["version"].as_str().unwrap()),
                    "{asked}: {why}"
                );
            }
            other => panic!("the judge refuses {asked}: {other:?}"),
        }
        refused += 1;
    }
    assert!(refused > 3, "{refused}");
}

/// Tables that the event 16 stopped, over the tables that it reads.
pub(super) struct Stale<'a>(pub(super) &'a dyn Db);

/// The event that stops the tables of [`Stale`].
pub(super) fn stopping() -> Stopped {
    Stopped {
        number: 16,
        event: "v7.RepositorySet".to_owned(),
        rules: None,
    }
}

impl Db for Stale<'_> {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        self.0.rows(sql, binds)
    }

    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        Ok(Some(stopping()))
    }
}

/// Where the tables stopped, the judge gives no bytes to sign, of an act on
/// an intent or on a batch: by the tables that it reads, and by the event
/// that a host of the module names.
#[test]
fn no_bytes_to_sign_from_stopped_tables() {
    let (example, place, _) = intents();
    let words = stopping().words();
    for act in example["acts"].as_array().unwrap() {
        let mut asked = act["asked"].clone();
        asked["stopped"] = Value::Null;
        judged(&place, &asked).unwrap();
        asked["stopped"] = json!({"number": 16, "event": "v7.RepositorySet"});
        match judged(&place, &asked) {
            Err(Failure::NotRun(why)) => assert_eq!(why, words, "{asked}"),
            other => panic!("the judge gives no act from stopped tables: {other:?}"),
        }
        asked["stopped"] = json!({
            "number": 16, "event": "v1.Proposed", "rules": 99, "words": "as the judge gives them"
        });
        match judged(&place, &asked) {
            Err(Failure::NotRun(why)) => assert!(why.contains("of rule set 99"), "{why}"),
            other => panic!("the judge gives no act from stopped tables: {other:?}"),
        }
        asked["stopped"] = json!(true);
        assert!(
            matches!(judged(&place, &asked), Err(Failure::Refused(why)) if why.starts_with("stopped is null, or"))
        );
    }
    let mut store = place.opened();
    let of_intent = store.read(|db| {
        act::written_of_intent(
            &Stale(db),
            &AskedOfIntent {
                act: IntentMove::Accept { starts: None },
                intent: RETURNS.to_owned(),
                version: "1106102d1dbb".to_owned(),
                person: "ada".to_owned(),
                at: 1_763_424_000,
                fixed: 15,
            },
        )
    });
    assert!(matches!(of_intent, Err(Failure::NotRun(why)) if why == words));
    let of_batch = store.read(|db| {
        act::written(
            &Stale(db),
            &act::Asked {
                ending: Ending::Accept,
                batches: vec![act::Head::of(
                    "each-paid-order-ships-in-a-day",
                    "11695a46abce",
                )],
                person: "ada".to_owned(),
                at: 1_763_424_000,
                fixed: 15,
                reason: String::new(),
            },
        )
    });
    assert!(matches!(of_batch, Err(Failure::NotRun(why)) if why == words));
}

/// In a drive of the cloud whose cloud has taken no event, each act of a
/// person's on a proposal that their key signs, an intent's or a claim's,
/// waits for the push, then says that the proposal is not in the cloud, and
/// asks for no key.
#[test]
fn an_act_on_a_proposal_that_the_cloud_does_not_hold() {
    let (example, mut place, key) = intents();
    super::host::attached(&mut place, &[boom::store::LOCAL]);
    place.env.push_wait = boom::store::PushWait(std::time::Duration::from_millis(100));
    let before = example["events"].as_array().unwrap().len();
    let returns = format!("{RETURNS}@1106102d1dbb");
    let ships = "each-paid-order-ships-in-a-day@11695a46abce";
    let commands: [&[&str]; 5] = [
        &["intent", "accept", &returns],
        &["intent", "reject", &returns],
        &["accept", ships],
        &["reject", ships, "--drop"],
        &["reject", ships, "--reason", "Not yet."],
    ];
    for command in commands {
        let mut args = command.to_vec();
        args.extend(["--key", "ada"]);
        let outcome = place.run_with(&key, &args);
        assert_eq!(outcome.code, 2, "{command:?}: {outcome:?}");
        assert!(
            outcome
                .stderr
                .contains("This proposal is not in the cloud yet."),
            "{command:?}: {outcome:?}"
        );
    }
    assert!(key.asked.lock().unwrap().is_empty());
    assert!(key.told.lock().unwrap().is_empty());
    super::support::end_host(&place.store);
    assert_eq!(place.log().len(), before);
}

/// In a drive of the cloud whose cloud has taken no event, a person's note
/// on a proposal is written, and names nothing that the cloud must hold
/// first (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).
#[test]
fn a_note_on_a_proposal_that_the_cloud_does_not_hold() {
    let (example, mut place, key) = intents();
    super::host::attached(&mut place, &[boom::store::LOCAL]);
    // A wait for the push would outlast the test's own bound.
    place.env.push_wait = boom::store::PushWait(std::time::Duration::from_secs(600));
    let before = example["events"].as_array().unwrap().len();
    let ships = "each-paid-order-ships-in-a-day@11695a46abce";
    let outcome = place.run_with(
        &key,
        &[
            "note",
            ships,
            "--paragraph",
            "0",
            "Say which day.",
            "--person",
            "ada",
        ],
    );
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(key.asked.lock().unwrap().is_empty());
    assert!(key.told.lock().unwrap().is_empty());
    super::support::end_host(&place.store);
    let log = place.log();
    assert_eq!(log.len(), before + 1);
    let last = log.last().unwrap();
    assert_eq!(last["act"], "noted", "{last}");
    assert_eq!(last["actor"], json!({"person": "ada"}), "{last}");
    assert_eq!(last["signature"], Value::Null, "{last}");
    assert_eq!(last["counted"], true, "{last}");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert!(signed.get("read_up_to").is_none(), "{signed}");
}

/// Brings ada's `act` on an intent as the sync brings it, its signed part
/// with a field `name` that boom does not know, signed whole by ada's key
/// `key`: the signed part, where its entry is the log's last and counts.
fn brought_with_a_field(place: &Place, key: &str, act: boom::entry::Act, name: &str) -> String {
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: Some(place.opened().reading("ada").unwrap()),
        actor: boom::entry::Actor::Person("ada".to_owned()),
        act,
    };
    let mut signed: Value = serde_json::from_str(&entry.signed_part()).unwrap();
    signed[name] = json!("It shipped.");
    let signed = signed.to_string();
    let signature = place
        .keys
        .sign_with(Path::new(key), "boom", signed.as_bytes());
    place.synced_by_hand(&[boom::entry::Event::of(&signed, Some(&signature), &[])]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["signed"], signed.as_str());
    assert_eq!(logged["counted"], true, "{logged}");
    signed
}

/// Ada's accept of an intent's version that waits, a `v7.IntentAnswered`
/// whose signed part holds a field `seen_on` that she signed with the rest,
/// counts, and the intent is in progress.
#[test]
fn an_answer_with_a_field_that_boom_does_not_know() {
    let place = Place::new();
    let ada = place.made();
    let proposed = place.json(&[
        "intent",
        "propose",
        ORDERS,
        "Each order ships within a day.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(place.json(&["intent", "show", ORDERS])["state"], "proposed");
    let accept = boom::entry::Act::IntentAnswered {
        name: ORDERS.to_owned(),
        version: proposed["version"].as_str().unwrap().to_owned(),
        answer: boom::entry::IntentAnswer::Accept,
        starts: None,
        into: Vec::new(),
    };
    brought_with_a_field(&place, &ada, accept, "seen_on");
    assert_eq!(
        place.event_names().last().map(String::as_str),
        Some("v7.IntentAnswered")
    );
    assert_eq!(
        place.json(&["intent", "show", ORDERS])["state"],
        "in_progress"
    );
}

/// A place of ada's, her key, and the versions of `ORDERS` and `RETURNS`
/// that an agent proposed, which wait.
fn two_that_wait() -> (Place, String, [(&'static str, String); 2]) {
    let place = Place::new();
    let ada = place.made();
    let proposed = [
        (ORDERS, "Each order ships within a day."),
        (RETURNS, "A buyer returns an order within a month."),
    ]
    .map(|(name, subject)| {
        let proposed = place.json(&["intent", "propose", name, subject, "--provenance", "run-1"]);
        (name, proposed["version"].as_str().unwrap().to_owned())
    });
    (place, ada, proposed)
}

/// Ada's accept of `intent@version` as the judge gives it for the page,
/// read up to the log's last entry, with `starts` where it starts work.
fn accept_given(place: &Place, intent: &str, version: &str, starts: Option<&str>) -> String {
    let mut accept = asked("accept", intent, version);
    accept["fixed"] = json!(place.opened().last().unwrap());
    if let Some(starts) = starts {
        accept["starts"] = json!(starts);
    }
    let given = judged(place, &accept).unwrap();
    let signed = given["signed"].as_str().unwrap().to_owned();
    assert_eq!(
        URL_SAFE_NO_PAD
            .decode(given["signed_data"].as_str().unwrap())
            .unwrap(),
        boom::sign::signed_data(signed.as_bytes())
    );
    signed
}

/// Brings `signed`, an act on an intent, as the sync brings it with ada's
/// signature over `over`: the entry as `boom log --json` gives it.
fn brought_signed(place: &Place, key: &str, signed: &str, over: &str) -> Value {
    let signature = place
        .keys
        .sign_with(Path::new(key), "boom", over.as_bytes());
    place.synced_by_hand(&[boom::entry::Event::of(signed, Some(&signature), &[])]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["signed"], signed);
    logged
}

/// One yes to two intents that wait is two accepts, for each of which the
/// judge gives a signed part that holds the digest as asked, and nothing
/// else that an accept without it lacks. Ada's key signs each, boom commits
/// each, both count, and both intents are in progress.
#[test]
fn one_yes_to_two_intents_names_what_it_starts_in_each_accept() {
    let (place, ada, proposed) = two_that_wait();
    for (name, version) in &proposed {
        let signed = accept_given(&place, name, version, Some(STARTS));
        let without = accept_given(&place, name, version, None);
        assert_eq!(
            signed.replace(&format!(r#","starts":"{STARTS}""#), ""),
            without
        );
        assert_ne!(signed, without);
        let signature = place
            .keys
            .sign_with(Path::new(&ada), "boom", signed.as_bytes());
        let event = boom::entry::Event::of(&signed, Some(&signature), &[]);
        assert_eq!(event.name, "v7.IntentAnswered");
        place.opened().commit_events(&[event]).unwrap();
        let logged = place.log().pop().unwrap();
        assert_eq!(logged["signed"], signed.as_str());
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(
            place.json(&["intent", "show", name])["state"],
            "in_progress"
        );
    }
    assert_eq!(place.run(&["verify"]).code, 0);
}

/// An accept whose `starts` was taken out, or changed, after ada signed it
/// counts for nothing: her signature covers the digest.
#[test]
fn a_starts_changed_after_the_signature() {
    let (place, ada, [(orders, version), _]) = two_that_wait();
    let signed = accept_given(&place, orders, &version, Some(STARTS));
    for changed in [
        signed.replace(&format!(r#","starts":"{STARTS}""#), ""),
        signed.replace(STARTS, &"9a".repeat(32)),
    ] {
        assert_ne!(changed, signed);
        let logged = brought_signed(&place, &ada, &changed, &signed);
        assert_eq!(logged["counted"], false, "{logged}");
        assert!(
            logged["reason"]
                .as_str()
                .unwrap()
                .contains("does not verify"),
            "{logged}"
        );
        assert_eq!(place.json(&["intent", "show", orders])["state"], "proposed");
    }
}

/// An accept whose `starts` is no digest is refused at a commit, and the
/// store holds what it held. Where the log holds one, signed whole, it
/// counts, as it counts for a boom that does not know the field.
#[test]
fn a_starts_that_is_no_digest() {
    let (place, ada, [(orders, version), _]) = two_that_wait();
    let signed =
        accept_given(&place, orders, &version, Some(STARTS)).replace(STARTS, "a faster checkout");
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", signed.as_bytes());
    let rows = place.rows();
    let event = boom::entry::Event::of(&signed, Some(&signature), &[]);
    match place.opened().commit_events(&[event]) {
        Err(Failure::Refused(why)) => assert_eq!(
            why,
            "the event v7.IntentAnswered does not hold to its entry's form: an accept names what it starts by its digest, 64 lowercase hexadecimal characters: starts is not"
        ),
        other => panic!("boom commits no such accept: {other:?}"),
    }
    assert_eq!(place.rows(), rows);
    let logged = brought_signed(&place, &ada, &signed, &signed);
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(
        place.json(&["intent", "show", orders])["state"],
        "in_progress"
    );
}

/// Ada's mark done of an intent in progress, a `v6.IntentMarkedDone` whose
/// signed part holds a field `reason` that she signed with the rest,
/// counts, the intent is done, and the signed part does not hold to
/// `intent_marked_done_entry`.
#[test]
fn a_mark_done_with_a_field_that_it_does_not_hold() {
    let place = Place::new();
    let ada = place.made();
    let proposed = place.json(&[
        "intent",
        "propose",
        ORDERS,
        "Each order ships within a day.",
        "--key",
        &ada,
    ]);
    assert_eq!(
        place.json(&["intent", "show", ORDERS])["state"],
        "in_progress"
    );
    let done = boom::entry::Act::IntentMarkedDone {
        name: ORDERS.to_owned(),
        version: proposed["version"].as_str().unwrap().to_owned(),
    };
    let signed = brought_with_a_field(&place, &ada, done, "reason");
    assert_eq!(place.json(&["intent", "show", ORDERS])["state"], "done");
    assert_eq!(
        boom::entry::held_to_definition("v6.IntentMarkedDone", &signed),
        Err(
            "its signed part does not hold to intent_marked_done_entry: its root fails `additionalProperties`"
                .to_owned()
        )
    );
}

/// Ada's new intent of `subject`, as the page asks for it, read up to the
/// last event of the example `intents`.
fn new_intent(subject: &str) -> Value {
    json!({
        "act": "propose",
        "subject": subject,
        "person": "ada",
        "at": 1_763_424_000,
        "fixed": 15,
    })
}

/// `asked` with `field` as `value`.
fn with(asked: &Value, field: &str, value: Value) -> Value {
    let mut asked = asked.clone();
    asked[field] = value;
    asked
}

/// The words with which the judge refuses `asked`.
fn refusal(place: &Place, asked: &Value) -> String {
    match judged(place, asked) {
        Err(Failure::Refused(why)) => why,
        other => panic!("the judge refuses {asked}: {other:?}"),
    }
}

/// For the same words, person and time, the judge's signed part of a new
/// intent is byte for byte what `boom intent propose --key` gives the
/// person's key to sign, with a body, with an empty one and with none, and
/// the answer names the version and the body as the signed part does.
#[test]
fn a_new_intents_bytes_are_the_commands() {
    const NAME: &str = "refunds-within-a-day";
    const SUBJECT: &str = "Each refund  reaches its buyer\u{2019}s bank within a day. ";
    let (_, mut place, key) = intents();
    let before = place.log();
    for body in [
        Some("# Refunds\r\n\nA buyer waits a day.\n"),
        Some(""),
        None,
    ] {
        let mut asked = with(&new_intent(SUBJECT), "intent", json!(NAME));
        asked["body"] = json!(body);
        place.at(asked["at"].as_u64().unwrap());
        let file = body.map(|body| place.file("intent.md", body));
        let mut args = vec!["intent", "propose", NAME, SUBJECT, "--key", "ada"];
        if let Some(file) = &file {
            args.extend(["--body", file]);
        }
        let outcome = place.run_with(&key, &args);
        assert!(
            outcome.stderr.contains("no one touched the key"),
            "{asked}: {outcome:?}"
        );
        let message = key.message();
        let given = judged(&place, &asked).unwrap();
        assert_eq!(
            given["signed"].as_str().unwrap(),
            std::str::from_utf8(&message).unwrap()
        );
        assert_eq!(
            URL_SAFE_NO_PAD
                .decode(given["signed_data"].as_str().unwrap())
                .unwrap(),
            boom::sign::signed_data(&message)
        );
        let signed: Value = serde_json::from_slice(&message).unwrap();
        assert_eq!(given["intent"], NAME);
        assert_eq!(given["version"], signed["intent"]["version"]);
        assert_eq!(
            given["body"],
            json!(body.map(|body| boom::sha256_hex(body.as_bytes())))
        );
        assert_eq!(given["body"], signed["intent"]["body"]);
    }
    assert_eq!(place.log(), before, "an act that no key signed is appended");
}

/// Ada's new intent, signed by her key over the judge's bytes, counts and
/// is in progress at once. The same words then give the intent that stands,
/// and other words that make the same name take a name of their own.
#[test]
fn a_new_intent_is_in_progress_once_its_person_signs() {
    const SUBJECT: &str = "Each order ships within a day.";
    const NAME: &str = "each-order-ships-within-a-day";
    let place = Place::new();
    let ada = place.made();
    let asked = |subject: &str| {
        let fixed = place.opened().last().unwrap();
        with(&new_intent(subject), "fixed", json!(fixed))
    };
    let given = judged(&place, &asked(SUBJECT)).unwrap();
    assert_eq!(given["intent"], NAME);
    let signed = given["signed"].as_str().unwrap();
    let logged = brought_signed(&place, &ada, signed, signed);
    assert_eq!(logged["counted"], true, "{logged}");
    let shown = place.json(&["intent", "show", NAME]);
    assert_eq!(shown["state"], "in_progress");
    assert_eq!(shown["words"]["version"], given["version"]);
    assert_eq!(
        judged(&place, &asked(SUBJECT)).unwrap(),
        json!({"stands": {
            "intent": NAME,
            "version": given["version"],
            "state": "in_progress",
        }})
    );
    let second = judged(&place, &asked("Each order ships: within a day!")).unwrap();
    assert_eq!(second["intent"], format!("{NAME}-2"));
    let signed = second["signed"].as_str().unwrap();
    let logged = brought_signed(&place, &ada, signed, signed);
    assert_eq!(logged["counted"], true, "{logged}");
    let third = judged(&place, &asked("Each order ships within a day?")).unwrap();
    assert_eq!(third["intent"], format!("{NAME}-3"));
}

/// The subject of an intent that is proposed or in progress, in other case
/// and with other spaces, gives that intent and nothing to sign, whatever
/// name and body are asked. The subject of one that is done, canceled,
/// rejected or split, or of a version that another replaced, makes a new
/// intent.
#[test]
fn the_same_words_as_an_intent_that_stands() {
    let (example, place, _) = intents();
    let standing = [
        (
            CARD,
            "in_progress",
            " a CARD payment completes\tcheckout in  under a minute.",
        ),
        (
            RETURNS,
            "proposed",
            "A buyer returns an order within a Month. ",
        ),
    ];
    for (name, state, subject) in standing {
        let version = example["tables"]["intent_versions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap()["version"]
            .clone();
        let mut asked = new_intent(subject);
        let stands = json!({"stands": {"intent": name, "version": version, "state": state}});
        assert_eq!(judged(&place, &asked).unwrap(), stands);
        asked["intent"] = json!("another-name");
        asked["body"] = json!("More words.");
        assert_eq!(judged(&place, &asked).unwrap(), stands);
    }
    for subject in [
        "Each order ships within a day.",
        "A buyer wraps a gift at checkout.",
        "A wallet payment completes checkout in under a minute.",
        "Users complete checkout in under a minute, on any device.",
        "Users complete checkout in under a minute.",
    ] {
        let given = judged(&place, &new_intent(subject)).unwrap();
        assert!(given["signed"].is_string(), "{given}");
    }
}

/// The judge refuses a new intent that it does not read, or that would
/// count for nothing, and the terminal says the same where it can be asked
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_a_new_intent() {
    let (example, place, key) = intents();
    let good = new_intent("Each refund reaches its buyer within a day.");
    let words = example["tables"]["intents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == ORDERS)
        .unwrap()["words"]
        .as_str()
        .unwrap();
    let large = "a".repeat(262_145);
    let shared = [
        (
            with(&good, "intent", json!(ORDERS)),
            format!("an intent holds the name {ORDERS}: a new version of it amends its newest version, {words}"),
        ),
        (
            with(&good, "intent", json!("Refunds_Fast")),
            "an intent's name is kebab case, lowercase letters and digits in words joined by single hyphens: \"Refunds_Fast\" is not".to_owned(),
        ),
        (
            with(&good, "subject", json!(" ")),
            "an intent's subject is one line of words: this one is empty".to_owned(),
        ),
        (
            with(&good, "subject", json!("One line.\nAnother.")),
            "an intent's subject is one line: this one holds a line break".to_owned(),
        ),
        (
            with(&good, "body", json!(large)),
            "the body is 262 145 bytes: a body is 256 KiB or less".to_owned(),
        ),
    ];
    for (asked, words) in shared {
        assert_eq!(refusal(&place, &asked), words);
        let file = asked["body"]
            .as_str()
            .map(|body| place.file("large.md", body));
        let mut args = vec![
            "intent",
            "propose",
            asked["intent"].as_str().unwrap_or("refunds-within-a-day"),
            asked["subject"].as_str().unwrap(),
            "--key",
            "ada",
        ];
        if let Some(file) = &file {
            args.extend(["--body", file]);
        }
        let outcome = place.run_with(&key, &args);
        assert_eq!(outcome.code, 2, "{outcome:?}");
        assert!(outcome.stderr.contains(&words), "{outcome:?}");
    }
    assert!(key.asked.lock().unwrap().is_empty());
    let without = |field: &str| {
        let mut asked = good.clone();
        asked.as_object_mut().unwrap().remove(field);
        asked
    };
    let unknown = |field: &str| {
        format!("the act is not as boom reads it: unknown field `{field}`, expected one of `act`, `intent`, `subject`, `body`, `person`, `at`, `fixed`")
    };
    let cases = [
        (without("subject"), "the act has no subject".to_owned()),
        (without("person"), "the act has no person".to_owned()),
        (without("at"), "the act has no at".to_owned()),
        (without("fixed"), "the act has no fixed".to_owned()),
        (with(&good, "version", json!(words)), unknown("version")),
        (with(&good, "claim", json!(ORDERS)), unknown("claim")),
        (
            with(&good, "person", json!("zed")),
            "no person zed is registered".to_owned(),
        ),
        (
            with(&good, "fixed", json!(16)),
            "the store's tree holds no head at entry 16".to_owned(),
        ),
    ];
    for (asked, words) in cases {
        assert_eq!(refusal(&place, &asked), words, "{asked}");
    }
    let stopped = json!({"number": 16, "event": "v7.RepositorySet"});
    assert!(matches!(
        judged(&place, &with(&good, "stopped", stopped)),
        Err(Failure::NotRun(_))
    ));
}
