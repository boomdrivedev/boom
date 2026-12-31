//! A store whose log holds an event that boom does not read, or an entry
//! of a rule set that boom does not know: its tables stop before it and
//! stay as they were, a read answers from them and says that they are
//! stale, and each write is refused before a key is asked
//! (no-event-stops-a-stores-tables,
//! each-event-is-critical-unless-its-schema-marks-it-skippable).

use super::hooks_store::{edit, reason, sluice, started, FORGE};
use super::host::Serving;
use super::page::{served, Response, Served};
use super::support::{self, Holding, Place, NARRATIVE};

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use boom::cli::Outcome;
use boom::host::{self, Host};
use livestore_schema::Event as _;
use serde_json::{json, Value};
use weir_resident::kit::{self, Setup};

const MONEY: &str = "money-has-currency";
const ANSWERED: &str = "v6.IntentAnswered";
const ORIGIN: &str = "elaboration:shop/refunds";

/// What boom says of the tables that stop before entry `number`, `event`.
fn stale(number: u64, event: &str) -> String {
    format!("the tables are stale: they stop before entry {number}, {event}, which this boom does not read; a newer boom reads it")
}

/// ada's store of the repository `shop`, with `money-has-currency` of an
/// agent's as entry 2, and then, from the sync, `event` as entry 3 and
/// another agent's `after-the-stop` as entry 4, giving ada's key and the
/// version of `money-has-currency`.
fn stopped_store(place: &Place, event: &str) -> (String, String) {
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.stopped_by(event);
    (ada, money)
}

/// Each table's rows of the place's store, as its file holds them.
fn tables(place: &Place) -> Vec<(String, Vec<Value>)> {
    let db = place.sqlite();
    boom::ledger::TABLES
        .iter()
        .map(|table| {
            let rows = boom::ledger::rows_of(&db, &table.name).unwrap();
            (table.name.clone(), rows)
        })
        .collect()
}

/// The answer that `outcome` gives with `--json`, exit 0.
fn answered(outcome: &Outcome) -> Value {
    assert_eq!(outcome.code, 0, "{outcome:?}");
    serde_json::from_str(&outcome.stdout).unwrap()
}

/// Asserts that `outcome` says once, on standard error, that the tables
/// stop before entry 3, `event`.
fn says_stale(outcome: &Outcome, event: &str) {
    let words = stale(3, event);
    assert_eq!(outcome.stderr.matches(&words).count(), 1, "{outcome:?}");
}

/// Each table keeps the rows that the entries before the stop made, for
/// an event of the set that boom does not read and for one of no set, and
/// the log holds every event.
#[test]
fn the_tables_stay_as_before_the_stop() {
    for event in [ANSWERED, "v99.Example"] {
        let place = Place::new();
        place.made();
        place.proposed(MONEY, "Every amount names its currency.");
        let before = tables(&place);
        place.stopped_by(event);
        assert_eq!(tables(&place), before, "{event}");
        // A command that opens the store changes none of them.
        assert_eq!(place.run(&["log"]).code, 0);
        assert_eq!(tables(&place), before, "{event}");
        assert_eq!(
            place.event_names(),
            ["v1.Registered", "v1.Proposed", event, "v1.Proposed"]
        );
    }
}

/// Where a boom reads the event that stopped another, its tables, made
/// again from the log, hold every entry. The event takes here the name
/// under which this boom reads an answer.
#[test]
fn the_tables_fill_whole_once_the_event_is_read() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    let changed = place
        .eventlog()
        .execute(
            "UPDATE eventlog SET name = ?1 WHERE seqNumGlobal = 3",
            [boom::events::v7::IntentAnswered::NAME],
        )
        .unwrap();
    assert_eq!(changed, 1);
    place.tables_deleted();
    let outcome = place.run(&["log", "--json"]);
    let log = answered(&outcome);
    assert_eq!(log["stopped"], Value::Null);
    assert_eq!(log["head"]["number"], 4);
    assert_eq!(log["entries"].as_array().unwrap().len(), 4);
    assert!(!outcome.stderr.contains("stale"), "{outcome:?}");
    let found = place.json(&["show", "after-the-stop"]);
    assert_eq!(found["claim"], "after-the-stop", "{found}");
}

/// `boom query` exits 0 with the claims as they stood before the stop,
/// gives the stop beside its head and says it on standard error.
#[test]
fn a_query_of_a_stopped_store() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    let before = place.json(&["query", "--repository", "shop"]);
    assert_eq!(before["stopped"], Value::Null, "{before}");
    place.stopped_by(ANSWERED);
    let outcome = place.run(&["query", "--repository", "shop", "--json"]);
    let after = answered(&outcome);
    assert_eq!(after["claims"], before["claims"]);
    assert_eq!(after["head"], before["head"]);
    assert_eq!(after["stopped"], json!({"number": 4, "event": ANSWERED}));
    assert!(outcome.stderr.contains(&stale(4, ANSWERED)), "{outcome:?}");
}

/// A query of a store that is not stopped gives `stopped` as null and
/// says nothing of stale tables.
#[test]
fn a_query_of_a_store_that_is_not_stopped() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["query", "--repository", "shop", "--json"]);
    let answer = answered(&outcome);
    assert_eq!(answer.get("stopped"), Some(&Value::Null), "{answer}");
    assert!(!outcome.stderr.contains("stale"), "{outcome:?}");
}

/// Each command that reads says the stop once, whether or not it answers
/// in JSON, and each answer that gives `head` gives `stopped`.
#[test]
fn a_read_of_a_stopped_store_says_that_it_is_stale() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    for args in [
        &["log"][..],
        &["query", "--repository", "shop"],
        &["rules", "--repository", "shop"],
        &["search", "--all", "currency"],
        &["search", "--proposed", "--all"],
        &["show", MONEY],
        &["sends", "--after", "0"],
        &["acts", "--origin", ORIGIN],
        &["intents"],
        &["intent", "acts", "--after", "0"],
    ] {
        let words = place.run(args);
        assert_eq!(words.code, 0, "{args:?}: {words:?}");
        says_stale(&words, ANSWERED);
        let mut json = args.to_vec();
        json.push("--json");
        let outcome = place.run(&json);
        let answer = answered(&outcome);
        says_stale(&outcome, ANSWERED);
        if answer.get("head").is_some() {
            assert_eq!(
                answer["stopped"],
                json!({"number": 3, "event": ANSWERED}),
                "{args:?}: {answer}"
            );
        }
    }
}

/// A read through `boom host`, and one through a command that holds the
/// store, give the stop as a command that opens the store itself does.
#[test]
fn a_read_through_another_process_gives_the_stop() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    let asked = ["query", "--repository", "shop", "--json"];
    let alone = answered(&place.run(&asked));
    assert_eq!(alone["stopped"], json!({"number": 3, "event": ANSWERED}));

    let holding = Holding::with(&place, |location| {
        boom::store::Store::open(location).unwrap()
    });
    let outcome = place.run(&asked);
    assert_eq!(answered(&outcome), alone);
    says_stale(&outcome, ANSWERED);
    holding.release();

    let serving = Serving::of(&place.store, None);
    let outcome = place.run(&asked);
    assert_eq!(answered(&outcome), alone);
    says_stale(&outcome, ANSWERED);
    drop(serving);
}

/// Each write to a stopped store exits 3 with the stop's words, asks no
/// key and changes nothing.
#[test]
fn a_write_to_a_stopped_store_is_refused_before_a_key_is_asked() {
    let place = Place::new();
    let (ada, money) = stopped_store(&place, ANSWERED);
    let rows = place.rows();
    let signatures = place.keys.signatures();
    let target = format!("{MONEY}@{money}");
    for args in [
        &[
            "propose",
            "invariant",
            "refund-within-payment",
            "A refund never exceeds the payment.",
            "--repository",
            "shop",
            "--provenance",
            "run-2",
        ][..],
        &["accept", &target, "--key", &ada],
        &["reject", &target, "--reason", "Not now.", "--key", &ada],
        &["note", &target, "--paragraph", "0", "Say which."],
        &["send"],
        &[
            "repo",
            "add",
            "till",
            "--remote",
            "https://github.com/example/till",
            "--key",
            &ada,
        ],
        &[
            "intent",
            "propose",
            "checkout",
            "A buyer pays in under a minute.",
            "--key",
            &ada,
        ],
    ] {
        let outcome = place.run(args);
        assert_eq!(outcome.code, 3, "{args:?}: {outcome:?}");
        assert!(
            outcome.stderr.contains(&stale(3, ANSWERED)),
            "{args:?}: {outcome:?}"
        );
    }
    assert_eq!(place.keys.signatures(), signatures, "a key was asked");
    assert_eq!(place.rows(), rows);
}

/// `boom host` refuses a commit to a stopped store, naming the event, and
/// the log holds the same events.
#[test]
fn boom_host_refuses_a_commit_to_a_stopped_store() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    let rows = place.rows();
    let serving = Serving::of(&place.store, None);
    let mut client =
        host::Client::connect(&host::socket(&place.store), &host::Identity::own()).unwrap();
    let (name, args) = support::proposal_after_the_stop();
    let refused = client
        .commit_raw("local", 4, vec![json!({"name": name, "args": args})])
        .unwrap_err();
    assert!(
        format!("{refused:?}").contains(&stale(3, ANSWERED)),
        "{refused:?}"
    );
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// `boom host` says one line for a stop, whatever events come after it,
/// with the drive, the entry and the event, and goes on leading the store.
#[test]
fn boom_host_says_a_stop_once() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    let folder = place.store.clone();
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let mut host = Host::new(&folder, None, tasks.tracker(), tasks.token());
        let said = Arc::new(Mutex::new(Vec::<String>::new()));
        let heard = said.clone();
        host.set_say(Arc::new(move |line: &str| {
            heard.lock().unwrap().push(line.to_owned());
        }));
        for _ in 0..3 {
            let answered = host
                .read("local", "SELECT count(*) FROM tree", &[])
                .await
                .unwrap();
            assert_eq!(answered.rows[0].get::<u64>(0).unwrap(), 2);
            host.say_what_changed();
            // A later event, as the sync brings it past the refusal of
            // each write.
            let (name, args) = support::proposal_after_the_stop();
            let open = host.store("local").await.unwrap();
            let later = livestore_schema::EventInput::raw(name, args);
            open.commit(vec![later]).await.unwrap();
            host.say_what_changed();
        }
        let stops: Vec<String> = said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("stale"))
            .cloned()
            .collect();
        assert_eq!(
            stops,
            [format!(
                "the store of the drive local: {}",
                stale(3, ANSWERED)
            )]
        );
        host.shut().await;
    });
    assert_eq!(place.event_names().len(), 7);
}

/// The position that a reader saves is the last entry of the tables, not
/// of the log, so the reader misses no act once a newer boom goes on.
#[test]
fn a_position_never_passes_the_stop() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    for args in [
        &["sends", "--after", "0"][..],
        &["acts", "--origin", ORIGIN, "--after", "0"],
        &["intent", "acts", "--after", "0"],
    ] {
        let answer = place.json(args);
        assert_eq!(answer["head"], 2, "{args:?}: {answer}");
        assert_eq!(answer["stopped"]["number"], 3, "{args:?}: {answer}");
    }
}

/// A position after the tables' last entry is refused, naming that entry
/// as the tables' end: the log goes on past it.
#[test]
fn a_position_after_the_stop_is_refused() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    for args in [
        &["sends", "--after", "3"][..],
        &["acts", "--origin", ORIGIN, "--after", "3"],
        &["intent", "acts", "--after", "3"],
    ] {
        let outcome = place.run(args);
        assert_eq!(outcome.code, 2, "{args:?}: {outcome:?}");
        assert!(
            outcome.stderr.ends_with(
                "boom: refused: --after 3 names an entry after the tables: the tables end at entry 2\n"
            ),
            "{args:?}: {outcome:?}"
        );
        assert!(!outcome.stderr.contains("the log ends"), "{outcome:?}");
    }
}

/// `boom wait` on a round that has not ended before the stop exits 3 with
/// the stop's words.
#[test]
fn a_wait_past_a_stop_exits_3() {
    let place = Place::new();
    let (_, money) = stopped_store(&place, ANSWERED);
    let outcome = place.run(&["wait", &format!("{MONEY}@{money}")]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(outcome.stderr.contains(&stale(3, ANSWERED)), "{outcome:?}");
}

/// A `boom wait` that waits as the sync brings the event ends with exit 3
/// and the stop's words.
#[test]
fn a_wait_that_waits_as_the_store_stops() {
    let mut place = Place::new();
    place.env.wait_poll = Duration::from_millis(50);
    place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let args = [
        "wait".to_owned(),
        format!("{MONEY}@{money}"),
        "--store".to_owned(),
        place.store_arg(),
    ];
    let env = place.env.clone();
    let keys = place.dir.path().join("keys");
    let waiting = std::thread::spawn(move || {
        let keys = support::SoftKeys::new(&keys);
        boom::cli::run(args.iter().map(String::as_str), &keys, &env)
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(!waiting.is_finished(), "boom wait ended before the stop");
    place.stopped_by(ANSWERED);
    let outcome = waiting.join().unwrap();
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(outcome.stderr.contains(&stale(3, ANSWERED)), "{outcome:?}");
}

/// `boom wait` on a round that ended before the stop gives its act.
#[test]
fn a_wait_on_a_round_that_ended_before_the_stop() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    place.stopped_by(ANSWERED);
    let outcome = place.run(&["wait", &format!("{MONEY}@{money}"), "--json"]);
    let answer = answered(&outcome);
    assert!(answer.to_string().contains("accept"), "{answer}");
}

/// `boom verify` holds the entries before the stop to the log, says that
/// the rest are not checked, and exits 3.
#[test]
fn verify_of_a_stopped_store() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    let outcome = place.run(&["verify", "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["head"]["number"], 2);
    assert_eq!(answer["tree"], "holds");
    assert_eq!(answer["rebuilt"], json!([]));
    assert_eq!(answer["stopped"], json!({"number": 3, "event": ANSWERED}));
    let words = place.run(&["verify"]);
    assert_eq!(words.code, 3, "{words:?}");
    assert!(
        words
            .stdout
            .contains("The entries from 3, v6.IntentAnswered, on are not checked"),
        "{words:?}"
    );
}

/// `boom verify` names an entry before the stop that was changed.
#[test]
fn verify_of_an_entry_changed_before_the_stop() {
    let place = Place::new();
    stopped_store(&place, ANSWERED);
    place.alter_event(2, "Every amount", "Each amount");
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(outcome.stderr.contains("entry 2"), "{outcome:?}");
}

/// `boom hook <event>` on the place's store, given `event`.
fn hook(place: &Place, name: &str, given: &Value) -> Value {
    let outcome = boom::cli::run_with_input(
        ["hook", name, "--store", &place.store_arg()],
        &place.keys,
        &place.env,
        &mut given.to_string().as_bytes(),
    );
    answered(&outcome)
}

/// The start of a session on a stopped store gives the stop's words in
/// its line and in its text, which stays under the limit.
#[test]
fn a_hook_at_the_start_of_a_session() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let next = place.log().len() as u64 + 1;
    place.stopped_by(ANSWERED);
    let answer = hook(&place, "session-start", &started("s-1", &folder, "startup"));
    let words = stale(next, ANSWERED);
    let line = answer["systemMessage"].as_str().unwrap();
    assert!(line.contains(&words), "{line}");
    let text = answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.contains(&words), "{text}");
    assert!(text.chars().count() < 5_000, "{text}");
}

/// The first edit in a context on a stopped store is stopped with the
/// context's rules, and the reason gives the stop's words.
#[test]
fn a_hook_at_the_first_edit_in_a_context() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let next = place.log().len() as u64 + 1;
    place.stopped_by(ANSWERED);
    let answer = hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "let a = 1;"),
    );
    let words = stale(next, ANSWERED);
    let given = reason(&answer);
    assert!(given.contains(super::hooks_store::ONE_READ), "{given}");
    assert!(given.contains(&words), "{given}");
    let line = answer["systemMessage"].as_str().unwrap();
    assert!(line.contains(&words), "{line}");
}

/// Each page of `boom page` on a stopped store says so at its top, and
/// shows the store as it stood before the stop.
#[test]
fn a_page_of_a_stopped_store() {
    let place = Place::new();
    place.made_by("ada");
    place.narrative("boom-end-to-end", "Boom, end to end", NARRATIVE, &[]);
    place.stopped_by(ANSWERED);
    let page = served(&place, &[]);
    for html in [
        page.page("boom-end-to-end").body,
        page.at("waiting").body,
        page.at("claims").body,
        page.at("search?q=boom").body,
    ] {
        let main = &html[html.find("<main>").expect("a page")..];
        assert!(
            main.starts_with(&format!(
                "<main>\n<p class=\"stale\" role=\"status\">This page is stale: {}.</p>",
                stale(3, ANSWERED)
            )),
            "{main}"
        );
        assert!(!html.contains("after-the-stop"), "{html}");
    }
}

/// A page that a stopped store does not have is a 404 that says first that
/// the tables are stale, since the log may hold what they lack.
#[test]
fn a_page_that_a_stopped_store_lacks() {
    let place = Place::new();
    place.made_by("ada");
    let paths = [
        "claims/after-the-stop",
        "claims/after-the-stop@0123456789ab",
        "n/after-the-stop",
        "v/after-the-stop",
    ];
    {
        let page = served(&place, &[]);
        for path in paths {
            let lacks = page.at(path);
            assert_eq!(lacks.status, 404, "{path}: {}", lacks.body);
            assert!(!lacks.body.contains("stale"), "{path}: {}", lacks.body);
        }
    }
    place.stopped_by(ANSWERED);
    let page = served(&place, &[]);
    for path in paths {
        let lacks = page.at(path);
        assert_eq!(lacks.status, 404, "{path}: {}", lacks.body);
        assert!(
            lacks.body.contains(&format!(
                "<body><p class=\"stale\" role=\"status\">This page is stale: {}.</p>",
                stale(2, ANSWERED)
            )),
            "{path}: {}",
            lacks.body
        );
    }
}

/// Each tool of `boom mcp` that reads a stopped store gives its command's
/// JSON, with the stop as `stopped`, and then the stop's words, as does
/// one that refuses for what the tables lack: an agent gets no standard
/// error. The server's own list names the tools that read, so one with no
/// call here fails.
#[test]
fn a_tool_that_reads_a_stopped_store() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    place.json(&[
        "intent",
        "propose",
        "checkout",
        "A buyer pays in under a minute.",
        "--provenance",
        "run-1",
    ]);
    let entry = place.log()[1]["act_hash"].as_str().unwrap().to_owned();
    let next = place.log().len() as u64 + 1;
    let calls = [
        (
            "rules",
            json!({"repository": "shop"}),
            &["rules", "--repository", "shop"][..],
        ),
        (
            "outline",
            json!({"repository": "shop"}),
            &["outline", "--repository", "shop"],
        ),
        ("show", json!({"target": MONEY}), &["show", MONEY]),
        ("intents", json!({}), &["intents"]),
        (
            "intent_show",
            json!({"name": "checkout"}),
            &["intent", "show", "checkout"],
        ),
        ("lineage", json!({"target": entry}), &["lineage", &entry]),
        (
            "query",
            json!({"repository": "shop"}),
            &["query", "--repository", "shop"],
        ),
        ("log", json!({}), &["log"]),
        (
            "search",
            json!({"words": ["currency"], "all": true}),
            &["search", "currency", "--all"],
        ),
    ];
    let listed = place.mcp(&[
        support::initialize(1),
        support::request(2, "tools/list", json!({})),
    ]);
    let reads: BTreeSet<&str> = listed[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|tool| tool["annotations"]["readOnlyHint"] == true)
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        reads,
        calls.iter().map(|(tool, _, _)| *tool).collect(),
        "each tool that reads has a call here"
    );
    let writes = [
        "import_adr",
        "import_rules",
        "intent_propose",
        "propose",
        "record_change",
    ];
    for tool in listed[1]["result"]["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        assert!(
            reads.contains(name) || writes.contains(&name),
            "{name} is marked as no read, and is no write that this test names"
        );
    }
    for (tool, arguments, _) in &calls {
        let result = place.call(tool, arguments.clone());
        assert_eq!(result["isError"], false, "{tool}: {result}");
        let given = support::text(&result);
        assert_eq!(given.get("stopped"), Some(&Value::Null), "{tool}: {given}");
    }
    place.stopped_by(ANSWERED);
    let words = json!({"type": "text", "text": format!("boom: {}", stale(next, ANSWERED))});
    for (tool, arguments, args) in &calls {
        let result = place.call(tool, arguments.clone());
        assert_eq!(result["isError"], false, "{tool}: {result}");
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 2, "{tool}: {result}");
        let given: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(given, place.json(args), "{tool}");
        assert_eq!(
            given["stopped"],
            json!({"number": next, "event": ANSWERED}),
            "{tool}: {given}"
        );
        assert_eq!(content[1], words, "{tool}");
    }
    let lacks = place.call("show", json!({"target": "after-the-stop"}));
    assert_eq!(lacks["isError"], true, "{lacks}");
    let why = lacks["content"][0]["text"].as_str().unwrap();
    assert!(
        why.contains("no claim has the name after-the-stop"),
        "{why}"
    );
    assert_eq!(lacks["content"][1], words, "{lacks}");
}

/// The input of a server whose store is a link: before each line, the link
/// is put on the store that the line is asked of.
struct Turns {
    link: PathBuf,
    turns: std::vec::IntoIter<(PathBuf, String)>,
}

impl std::io::Read for Turns {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let Some((store, line)) = self.turns.next() else {
            return Ok(0);
        };
        let _ = std::fs::remove_file(&self.link);
        std::os::unix::fs::symlink(store, &self.link)?;
        let line = format!("{line}\n");
        assert!(line.len() <= into.len(), "one read takes one line");
        into[..line.len()].copy_from_slice(line.as_bytes());
        Ok(line.len())
    }
}

/// One server answers many calls, and each result gives the stop of the
/// store that its own call read: none after a stopped store's, the stop
/// after a whole store's, and none for a call that opens no store.
#[test]
fn a_server_gives_no_stop_of_an_earlier_call() {
    let whole = Place::new();
    whole.made();
    whole.proposed(MONEY, "Every amount names its currency.");
    let stopped = Place::new();
    stopped_store(&stopped, ANSWERED);
    let show = json!({"target": MONEY});
    // An argument that no tool takes is refused before the command runs,
    // and a target beside an artifact by the command, before it opens a
    // store.
    let untaken = json!({"target": MONEY, "drive": "other"});
    let both = json!({"target": MONEY, "artifact": "0".repeat(64)});
    let asked = [
        (&whole, &show, false, false),
        (&stopped, &show, false, true),
        (&whole, &show, false, false),
        (&stopped, &show, false, true),
        (&stopped, &untaken, true, false),
        (&stopped, &show, false, true),
        (&stopped, &both, true, false),
        (&whole, &show, false, false),
    ];
    let turns: Vec<(PathBuf, String)> = asked
        .iter()
        .zip(1..)
        .map(|((place, arguments, _, _), id)| {
            let call = json!({"name": "show", "arguments": arguments});
            let line = support::request(id, "tools/call", call).to_string();
            (place.store.clone(), line)
        })
        .collect();
    let link = whole.dir.path().join("link");
    let input = std::io::BufReader::new(Turns {
        link: link.clone(),
        turns: turns.into_iter(),
    });
    let mut output = Vec::new();
    boom::mcp::serve(input, &mut output, Some(&link), &whole.env);
    let output = String::from_utf8(output).unwrap();
    let answers: Vec<Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(answers.len(), asked.len(), "{output}");
    for (answer, (_, _, refused, stop)) in answers.iter().zip(&asked) {
        let result = &answer["result"];
        assert_eq!(result["isError"], *refused, "{answer}");
        let content = result["content"].as_array().unwrap();
        let words: Vec<&str> = content[1..]
            .iter()
            .map(|item| item["text"].as_str().unwrap())
            .collect();
        let expected = if *stop {
            vec![format!("boom: {}", stale(3, ANSWERED))]
        } else {
            vec![]
        };
        assert_eq!(words, expected, "{answer}");
        if !refused {
            let given: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
            assert_eq!(given["stopped"].is_object(), *stop, "{answer}");
        }
    }
}

/// `body` sent from the page's own form at `path` under its token.
fn sent(page: &Served, path: &str, body: &str) -> Response {
    let host = page.host();
    page.send(
        "POST",
        &format!("/{}/{path}", page.token),
        &[("Host", &host), ("Origin", &format!("http://{host}"))],
        body,
    )
}

/// A note and an act sent from a page of a stopped store are refused with
/// the stop's words, no key is asked, and the form keeps its words.
#[test]
fn a_note_from_a_page_of_a_stopped_store() {
    let place = Place::new();
    let ada = place.made_by("ada");
    place.settings_key(&ada);
    let story = place.narrative("boom-end-to-end", "Boom, end to end", NARRATIVE, &[]);
    let version = story["version"].as_str().unwrap();
    place.stopped_by(ANSWERED);
    let signatures = place.keys.signatures();
    let rows = place.rows();
    let page = served(&place, &[]);
    let target = format!("boom-end-to-end@{version}");
    for (path, body, words) in [
        (
            format!("n/{target}/note"),
            "paragraph=1&words=Say+what+a+drive+is.",
            "Say what a drive is.",
        ),
        (
            "waiting/act".to_owned(),
            "batch=narrative-boom-end-to-end&act=drop&reason=Not+this+month.",
            "Not this month.",
        ),
    ] {
        let told = sent(&page, &path, body);
        assert_eq!(told.status, 303, "{path}: {}", told.body);
        let at = told.header("Location").unwrap();
        let at = at.split('#').next().unwrap();
        let html = page.send("GET", at, &[("Host", &page.host())], "").body;
        assert!(html.contains("was not written"), "{path}: {html}");
        assert!(html.matches(&stale(3, ANSWERED)).count() >= 2, "{html}");
        assert!(html.contains(words), "{path}: {html}");
    }
    assert_eq!(place.keys.signatures(), signatures, "a key was asked");
    assert_eq!(place.rows(), rows);
}

// An entry of a rule set that boom does not know

/// A rule set later than boom's.
const LATER: u32 = boom::judge::RULES + 1;

/// What boom says of the tables that stop before entry 3, a `v1.Proposed`
/// of the rule set [`LATER`].
fn stale_by_rule_set() -> String {
    format!("the tables are stale: they stop before entry 3, v1.Proposed, of rule set {LATER}, which this boom does not know; a newer boom judges it")
}

/// The stop before that entry, as an answer gives it.
fn stop_by_rule_set() -> Value {
    json!({"number": 3, "event": "v1.Proposed", "rules": LATER})
}

/// The tables stand as of the entry before the one of a later rule set,
/// with no judgment of it or of the good entry after it, and the log holds
/// all four.
#[test]
fn the_tables_stay_as_before_an_entry_of_a_later_rule_set() {
    let place = Place::new();
    place.made();
    place.proposed(MONEY, "Every amount names its currency.");
    let before = tables(&place);
    place.stopped_by_rule_set(LATER);
    assert_eq!(tables(&place), before);
    assert_eq!(place.run(&["log"]).code, 0);
    assert_eq!(tables(&place), before);
    assert_eq!(
        place.event_names(),
        ["v1.Registered", "v1.Proposed", "v1.Proposed", "v1.Proposed"]
    );
}

/// Each read, in words and in JSON, alone and through `boom host`, says
/// that the tables stopped, before which entry, of which rule set, and
/// that a newer boom judges it.
#[test]
fn a_read_of_a_store_stopped_by_a_rule_set() {
    let place = Place::new();
    place.made();
    place.proposed(MONEY, "Every amount names its currency.");
    place.stopped_by_rule_set(LATER);
    let says = |args: &[&str]| {
        let outcome = place.run(args);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        let words = stale_by_rule_set();
        assert_eq!(outcome.stderr.matches(&words).count(), 1, "{outcome:?}");
        outcome
    };
    let reads = [
        &["log"][..],
        &["query", "--repository", "shop"],
        &["rules", "--repository", "shop"],
        &["search", "--proposed", "--all"],
        &["show", MONEY],
        &["intents"],
    ];
    let read = || {
        for args in reads {
            says(args);
            let json = says(&[args, &["--json"]].concat());
            assert_eq!(answered(&json)["stopped"], stop_by_rule_set(), "{args:?}");
        }
    };
    read();
    let serving = Serving::of(&place.store, None);
    read();
    drop(serving);
}

/// `boom page` says it on the page of what waits, which gives no batch of
/// an entry from the stop on.
#[test]
fn a_page_of_a_store_stopped_by_a_rule_set() {
    let place = Place::new();
    place.made_by("ada");
    place.proposed(MONEY, "Every amount names its currency.");
    place.stopped_by_rule_set(LATER);
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(
        html.contains(&format!("This page is stale: {}.", stale_by_rule_set())),
        "{html}"
    );
    assert!(html.contains(MONEY), "{html}");
    assert!(!html.contains("after-the-stop"), "{html}");
}

/// A write exits 3 with the stop's words, and `boom verify` checks the
/// entries before the stop, names the rule set and exits 3.
#[test]
fn a_write_and_a_verify_of_a_store_stopped_by_a_rule_set() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.stopped_by_rule_set(LATER);
    let signatures = place.keys.signatures();
    let accept = place.run(&["accept", &format!("{MONEY}@{money}"), "--key", &ada]);
    assert_eq!(accept.code, 3, "{accept:?}");
    assert!(accept.stderr.contains(&stale_by_rule_set()), "{accept:?}");
    assert_eq!(place.keys.signatures(), signatures, "a key was asked");
    assert_eq!(place.event_names().len(), 4);
    let verify = place.run(&["verify"]);
    assert_eq!(verify.code, 3, "{verify:?}");
    assert!(
        verify.stdout.contains(&format!(
            "The entries from 3, v1.Proposed, on are not checked: this boom does not know its rule set {LATER}."
        )),
        "{verify:?}"
    );
}

/// Once the entry's rule set is one that boom knows, the tables, made
/// again from the log, hold every entry, each counted. The entry takes
/// here boom's own rule set: the judge's tests read one log, unchanged, by
/// a judge that knows a rule set and by one that does not.
#[test]
fn the_tables_fill_whole_once_the_rule_set_is_known() {
    let place = Place::new();
    place.made();
    place.proposed(MONEY, "Every amount names its currency.");
    place.stopped_by_rule_set(LATER);
    place.alter_event(
        3,
        &format!(r#"\"rules\":{LATER}"#),
        &format!(r#"\"rules\":{}"#, boom::judge::RULES),
    );
    place.tables_deleted();
    let log = place.json(&["log"]);
    assert_eq!(log["stopped"], Value::Null, "{log}");
    let entries = log["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 4, "{log}");
    assert!(
        entries.iter().all(|entry| entry["counted"] == true),
        "{log}"
    );
    for name in ["of-a-later-rule-set", "after-the-stop"] {
        assert_eq!(place.json(&["show", name])["claim"], name);
    }
}

/// `boom host` commits no entry of a rule set that boom does not know,
/// which would stop the store's tables.
#[test]
fn boom_host_refuses_an_entry_of_a_later_rule_set() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let serving = Serving::of(&place.store, None);
    let mut client =
        host::Client::connect(&host::socket(&place.store), &host::Identity::own()).unwrap();
    let (name, args) = support::proposal_of("of-a-later-rule-set", LATER);
    let refused = client
        .commit_raw("local", 1, vec![json!({"name": name, "args": args})])
        .unwrap_err();
    assert!(
        format!("{refused:?}").contains(&format!("rule set {LATER}")),
        "{refused:?}"
    );
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}
