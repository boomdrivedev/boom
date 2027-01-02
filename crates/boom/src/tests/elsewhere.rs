//! A drive whose rules are signed in another place: while its file stands,
//! each way to write is refused with the place's name before a key is asked
//! and leaves the store's files as they were, and each read answers.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use boom::cli::Outcome;
use boom::host::{self, Host};
use boom::Failure;
use serde_json::{json, Value};
use weir_resident::kit::{self, Setup};

use super::hooks_store::{many_contexts, sluice, started};
use super::host::Serving;
use super::page::{served, Response, Served};
use super::support::{self, text, Place, DECISION};

const MONEY: &str = "money-has-currency";
const PLACE: &str = "the shop's own drive";
const WORDS: &str = "This drive's rules are signed on the shop's own drive. Propose it there.";

/// The file of `drive` in the place's folder of boom's stores.
fn file_of(place: &Place, drive: &str) -> PathBuf {
    place.store.join("signed-elsewhere").join(drive)
}

/// Lays the file of `drive` down, holding `text`.
fn laid(place: &Place, drive: &str, text: &[u8]) {
    let file = file_of(place, drive);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// Each file under `folder` with its bytes, in the order of their paths.
fn bytes_under(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.is_file() {
                let bytes = std::fs::read(&path).unwrap();
                found.push((path, bytes));
            }
        }
    }
    found.sort();
    found
}

/// Asserts that `outcome` refuses with the words of the place alone.
fn refused(outcome: &Outcome, what: &str) {
    assert_eq!(outcome.code, 2, "{what}: {outcome:?}");
    assert_eq!(outcome.stdout, "", "{what}");
    assert_eq!(
        outcome.stderr,
        format!("boom: refused: {WORDS}\n"),
        "{what}"
    );
}

/// A store with an accepted claim and one that waits, giving ada's key, the
/// accepted version and the one that waits.
fn store_of_two(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    let waits = place.proposed("orders-are-paid-once", "An order is paid once.");
    (ada, money, waits)
}

/// Each command that writes is refused with the same words, asks no key and
/// changes no byte of the store.
#[test]
fn each_command_that_writes_is_refused() {
    let place = Place::new();
    let (ada, money, waits) = store_of_two(&place);
    let bo = format!("{}.pub", place.key("bo", 2));
    let (money, waits) = (
        format!("{MONEY}@{money}"),
        format!("orders-are-paid-once@{waits}"),
    );
    let plan = place.file("plan.md", "# The plan\n");
    let record = place.folder("a-change", &[("proposal.md", "## Why\n")]);
    let approval = "0".repeat(64);
    let rules = place.folder(
        "rules",
        &[(
            "core.md",
            "# shop rules\n\n## Rules\n\n### Orders\n\n- **[core.1]** An order has a total.\n",
        )],
    );
    let page = format!("{rules}/core.md");
    let drafts = place.file(
        "drafts.json",
        &json!({"format": "boom-import-drafts/2", "records": {"core.1": {"name": "an-order-has-a-total"}}})
            .to_string(),
    );
    let ledger = super::import_ledger::file_of_three(&place);
    let decision = place.file("decision.md", DECISION);
    laid(&place, "local", format!("{PLACE}\n").as_bytes());
    let before = bytes_under(&place.store);
    let signatures = place.keys.signatures();
    let agent = ["--provenance", "run-2"];
    let signed = ["--key", ada.as_str()];
    for (args, by) in [
        (
            &["propose", "invariant", "a-new-rule", "A rule."][..],
            &agent[..],
        ),
        (
            &[
                "propose", "decision", "a-way", "One way.", "--body", &decision,
            ],
            &signed,
        ),
        (
            &[
                "supersede",
                MONEY,
                "a-new-rule",
                "A rule.",
                "--reason",
                "It moved.",
            ],
            &agent,
        ),
        (&["withdraw", &waits, "--reason", "A duplicate."], &agent),
        (&["accept", &waits], &signed),
        (&["accept", "--waiting"], &signed),
        (&["reject", &waits, "--reason", "Not now."], &signed),
        (
            &["deprecate", &money, "--reason", "Nobody works by it."],
            &signed,
        ),
        (&["note", &money, "--paragraph", "0", "Say which."], &[]),
        (&["send"], &[]),
        (
            &["intent", "propose", "checkout", "A buyer pays fast."],
            &agent,
        ),
        (
            &["intent", "propose", "checkout", "A buyer pays fast."],
            &signed,
        ),
        (&["intent", "accept", "checkout@123456789012"], &signed),
        (&["intent", "done", "checkout"], &signed),
        (&["init", "--person", "ada"], &signed),
        (&["register", "bo", &bo], &signed),
        (&["key", "add", "ada", &bo], &signed),
        (&["key", "remove", "ada", &bo], &signed),
        (
            &[
                "repo",
                "add",
                "till",
                "--remote",
                "https://github.com/example/till",
            ],
            &signed,
        ),
        (&["repo", "set", "till", "--session", "off"], &signed),
        (&["approve", &plan, "--covers", MONEY], &signed),
        (
            &[
                "record",
                "change",
                "shop:a-change",
                "--folder",
                &record,
                "--approval",
                &approval,
                "--unit",
                "contexts",
                "--bolt",
                "b-12",
            ],
            &agent,
        ),
        (&["append", "sluice.landed"], &agent),
        (
            &[
                "import",
                "rules",
                &page,
                "--repository",
                "shop",
                "--drafts",
                &drafts,
            ],
            &agent,
        ),
        (&["import", "ledger", &ledger], &[]),
    ] {
        let args = [args, by].concat();
        refused(&place.run(&args), &args.join(" "));
    }
    assert_eq!(place.keys.signatures(), signatures, "a key was asked");
    assert!(bytes_under(&place.store) == before, "a file changed");

    let result = place.call(
        "propose",
        json!({"kind": "invariant", "name": "a-new-rule", "statement": "A rule.", "provenance": "run-2"}),
    );
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(
        text(&result),
        json!({"format": "boom-refused/1", "refused": {"reason": WORDS}})
    );
    assert!(bytes_under(&place.store) == before, "a file changed");
}

/// A drive with no store gets no first entry, and no store is made.
#[test]
fn no_first_entry_is_written() {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let ledger = super::import_ledger::file_of_three(&place);
    laid(&place, "local", PLACE.as_bytes());
    refused(
        &place.run(&["init", "--person", "ada", "--key", &ada]),
        "init",
    );
    refused(&place.run(&["import", "ledger", &ledger]), "import ledger");
    assert!(!place.store.join("stores").exists());
}

/// The form `body` sent from the page's own form to `path`.
fn sent(page: &Served, path: &str, body: &str) -> Response {
    page.send(
        "POST",
        &format!("/{}/{path}", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        body,
    )
}

/// boom's page still shows each claim, and writes no act and no note.
#[test]
fn the_page_reads_and_writes_nothing() {
    let place = Place::new();
    let (ada, money, _) = store_of_two(&place);
    place.settings_key(&ada);
    place.noted(&format!("{MONEY}@{money}"), 0, "Say in what form.");
    let page = served(&place, &[]);
    laid(&place, "local", PLACE.as_bytes());
    let (rows, signatures) = (place.rows(), place.keys.signatures());
    let said = WORDS.replace('\'', "&#39;");
    let says = |body: &str| body.contains(WORDS) || body.contains(&said);

    sent(
        &page,
        "waiting/act",
        "batch=ruling-orders-are-paid-once&act=accept&reason=&back=%2Fwaiting",
    );
    let waiting = page.at("waiting").body;
    assert!(says(&waiting), "{waiting}");
    let target = format!("{MONEY}@{money}");
    sent(
        &page,
        &format!("claims/{target}/note"),
        "paragraph=0&words=Say+which.",
    );
    let shown = page.at(&format!("claims/{target}")).body;
    assert!(says(&shown), "{shown}");
    assert!(shown.contains("Say which."), "the note's words are lost");
    let sends = sent(&page, "send", "back=%2Fwaiting").body;
    assert!(says(&sends), "{sends}");

    assert_eq!(place.keys.signatures(), signatures, "a key was asked");
    assert_eq!(place.rows(), rows);
}

/// Each read answers as it did before the file was laid down.
#[test]
fn each_read_answers_as_before() {
    let place = Place::new();
    let (_, money, _) = store_of_two(&place);
    let target = format!("{MONEY}@{money}");
    let reads = [
        &["rules", "--repository", "shop"][..],
        &["show", MONEY],
        &["show", &target, "--paragraphs"],
        &["query", "--repository", "shop"],
        &["search", "--all", "currency"],
        &["search", "--proposed", "--all"],
        &["accept", "--waiting"],
        &["wait", &target],
        &["log"],
        &["verify"],
        &["sends"],
        &["acts", "--origin", "elaboration:shop/refunds"],
        &["intents"],
        &["intent", "acts"],
        &["key", "show"],
        &["repo", "show"],
        &["outline"],
    ];
    let answers = || {
        reads
            .iter()
            .map(|args| (args.join(" "), place.run(args)))
            .collect::<Vec<_>>()
    };
    let before = answers();
    for (args, outcome) in &before {
        assert_eq!(outcome.code, 0, "{args}: {outcome:?}");
    }
    laid(&place, "local", PLACE.as_bytes());
    for ((args, before), (_, after)) in before.iter().zip(answers()) {
        assert_eq!(after.code, before.code, "{args}: {after:?}");
        assert_eq!(after.stdout, before.stdout, "{args}");
        assert_eq!(after.stderr, before.stderr, "{args}");
    }
}

/// An event of an agent's proposal of `name`, as a command hands it over.
fn event(name: &str) -> Value {
    let (event, args) = support::proposal_of(name, boom::judge::RULES);
    json!({"name": event, "args": args})
}

/// A running `boom host` counts a file laid down, changed or taken away
/// while it holds the store, whatever command asks it.
#[test]
fn a_file_laid_down_while_boom_host_runs() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let mut client =
        host::Client::connect(&host::socket(&place.store), &host::Identity::own()).unwrap();
    let last = |committed| match committed {
        host::Committed::Committed(last) => last,
        moved => panic!("{moved:?}"),
    };
    let first = client.commit_raw("local", 1, vec![event("a-first-rule")]);
    assert_eq!(last(first.unwrap()), 2);

    for named in [PLACE, "another drive"] {
        laid(&place, "local", named.as_bytes());
        let words = WORDS.replace(PLACE, named);
        let (name, args) = support::proposal_of("a-second-rule", boom::judge::RULES);
        for answer in [
            client
                .commit_raw("local", 2, vec![event("a-second-rule")])
                .map(|_| ()),
            client.look("local", &[(name.to_owned(), args)]).map(|_| ()),
        ] {
            assert!(
                matches!(&answer, Err(Failure::Refused(why)) if *why == words),
                "{answer:?}"
            );
        }
    }
    let read = client.read("local", "SELECT act FROM acts", &[]).unwrap();
    assert_eq!(read.rows.len(), 2);

    std::fs::remove_file(file_of(&place, "local")).unwrap();
    let second = client.commit_raw("local", 2, vec![event("a-second-rule")]);
    assert_eq!(last(second.unwrap()), 3);
    drop(client);
    drop(serving);
}

/// `boom host` says in its log each change of a drive's file once, its loss
/// among them.
#[test]
fn boom_host_says_each_change_of_the_file() {
    let place = Place::new();
    place.made();
    let folder = place.store.clone();
    let file = file_of(&place, "local");
    laid(&place, "local", PLACE.as_bytes());
    kit::run(Setup::default(), |kit| async move {
        let tasks = kit.tasks();
        let mut host = Host::new(&folder, None, tasks.tracker(), tasks.token());
        let said = Arc::new(Mutex::new(Vec::<String>::new()));
        let heard = said.clone();
        host.set_say(Arc::new(move |line: &str| {
            heard.lock().unwrap().push(line.to_owned());
        }));
        host.store("local").await.unwrap();
        host.say_what_changed();
        host.say_what_changed();
        std::fs::write(&file, "").unwrap();
        host.say_what_changed();
        std::fs::remove_file(&file).unwrap();
        host.say_what_changed();
        host.say_what_changed();
        let lines: Vec<String> = said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("rules of the drive local"))
            .cloned()
            .collect();
        assert_eq!(
            lines,
            [
                "the rules of the drive local are signed on the shop's own drive: its store takes no entry from this computer",
                "the file that says where the rules of the drive local are signed does not read, it names no place: its store takes no entry from this computer",
                "the file that said where the rules of the drive local are signed is gone: its store takes entries from this computer",
            ]
        );
        host.shut().await;
    });
}

/// `boom status` gives each state of the file by its own word, and a write
/// is taken only where there is none. A file that does not read is no
/// refusal that names a place: boom could not run.
#[test]
fn the_status_of_each_file() {
    let place = Place::new();
    place.made();
    let path = support::path_arg(&file_of(&place, "local"));
    for (at, (text, state, named, reason, code)) in [
        (None, "absent", None, None, 0),
        (
            Some(&b"the shop's own drive\n"[..]),
            "stands",
            Some(PLACE),
            None,
            2,
        ),
        (
            Some(b" \n"),
            "unreadable",
            None,
            Some("it names no place"),
            3,
        ),
        (
            Some(b"one\ntwo\n"),
            "unreadable",
            None,
            Some("it holds more than one line of plain words"),
            3,
        ),
        (
            Some(b"\xff\xfe"),
            "unreadable",
            None,
            Some("stream did not contain valid UTF-8"),
            3,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(text) = text {
            laid(&place, "local", text);
        }
        let status = place.json(&["status"]);
        assert_eq!(
            status,
            json!({
                "format": "boom-status/1",
                "drive": "local",
                "store_made": true,
                "signed_elsewhere": {
                    "state": state,
                    "place": named,
                    "reason": reason,
                    "file": path,
                },
            })
        );
        let name = format!("rule-{at}");
        let outcome = place.run(&[
            "propose",
            "invariant",
            &name,
            "A rule.",
            "--provenance",
            "r",
        ]);
        assert_eq!(outcome.code, code, "{state}: {outcome:?}");
    }
}

/// A wiped folder says that it has no file and no store.
#[test]
fn a_wiped_folder_is_said() {
    let place = Place::new();
    place.made();
    laid(&place, "local", PLACE.as_bytes());
    std::fs::remove_dir_all(&place.store).unwrap();
    let status = place.json(&["status"]);
    assert_eq!(status["signed_elsewhere"]["state"], "absent", "{status}");
    assert_eq!(status["store_made"], false, "{status}");
    let words = place.run(&["status"]).stdout;
    assert!(words.starts_with("There is no file "), "{words}");
    assert!(
        words.contains("This computer holds no store of the drive."),
        "{words}"
    );
    assert!(!place.store.exists(), "boom status made a folder");
}

/// A drive beside it with no file writes as ever.
#[test]
fn a_drive_beside_it_writes() {
    let place = Place::new();
    place.made();
    laid(&place, "d-2", PLACE.as_bytes());
    place.proposed(MONEY, "Every amount names its currency.");
    assert_eq!(place.acts(), ["registered", "proposed"]);
    let ada = place.key("ada", 1);
    let beside = ["init", "--person", "ada", "--key", &ada, "--drive", "d-2"];
    refused(&place.run(&beside), "init of d-2");
}

/// The text that a session's start in `folder` gives the agent.
fn start_text(place: &Place, folder: &Path) -> String {
    let store = place.store_arg();
    let outcome = boom::cli::run_with_input(
        ["hook", "session-start", "--store", &store],
        &place.keys,
        &place.env,
        &mut started("s-1", folder, "startup").to_string().as_bytes(),
    );
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
    answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A session's start says in one line where to propose, in place of how to
/// propose here, and changes no other line.
#[test]
fn a_sessions_start_says_where_to_propose() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let before = start_text(&place, &folder);
    let line = before
        .lines()
        .find(|line| line.starts_with("- boom propose "))
        .unwrap();
    for (file, said) in [
        (
            PLACE,
            "- This drive's rules are signed on the shop's own drive. Propose a claim there: boom refuses it here.",
        ),
        (
            "",
            "- boom takes no claim here: it cannot tell where this drive's rules are signed. The file that says it does not read, it names no place.",
        ),
    ] {
        laid(&place, "local", file.as_bytes());
        assert_eq!(start_text(&place, &folder), before.replace(line, said));
    }

    // The longest text: a name of many characters beside many contexts.
    std::fs::remove_file(file_of(&place, "local")).unwrap();
    many_contexts(&place, &ada, 200);
    laid(&place, "local", "a".repeat(9_000).as_bytes());
    let long = start_text(&place, &folder);
    assert!(long.chars().count() < 5_000, "{long}");
    assert!(long.contains("a. Propose a claim there"), "{long}");

    std::fs::remove_file(file_of(&place, "local")).unwrap();
    assert!(start_text(&place, &folder).contains(line));
}
