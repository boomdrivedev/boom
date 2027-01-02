//! The command line: its commands, exit codes, JSON answers, no
//! prompts, and repeated writes.

use super::support;

use support::Place;

#[test]
fn the_version() {
    let line = format!(
        "boom tree {}, built by {}\n",
        boom::version::tree(),
        boom::version::build()
    );
    for flag in ["--version", "-V"] {
        let outcome = Place::new().run_bare(&[flag]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        assert_eq!(outcome.stdout, line, "{flag}");
    }
}

#[test]
fn the_log_of_a_new_store() {
    let place = Place::new();
    place.made();
    let log = place.run(&["log"]);
    assert_eq!(log.code, 0, "{log:?}");
    let lines: Vec<&str> = log.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{log:?}");
    assert!(lines[0].starts_with("1 registered by ada"), "{log:?}");
}

const PROPOSAL: [&str; 6] = [
    "propose",
    "invariant",
    "money-has-currency",
    "Every amount names its currency.",
    "--provenance",
    "run-1",
];

#[test]
fn a_proposal_answered_as_json() {
    let place = Place::new();
    place.made();
    let mut args = PROPOSAL.to_vec();
    args.push("--json");
    let outcome = place.run(&args);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-propose/2");
    assert_eq!(answer["claim"], "money-has-currency");
    assert_eq!(answer["version"].as_str().unwrap().len(), 12);
    assert_eq!(answer["status"], "proposed");
    assert!(!outcome.stderr.is_empty(), "the words go to standard error");
}

#[test]
fn an_unknown_kind_is_refused_naming_the_kinds() {
    let place = Place::new();
    place.made();
    let mut args = PROPOSAL.to_vec();
    args[1] = "rule";
    let outcome = place.run(&args);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    for kind in ["invariant", "decision", "assumption"] {
        assert!(outcome.stderr.contains(kind), "{kind}: {outcome:?}");
    }
}

#[test]
fn a_registration_repeated_adds_nothing() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.key("bo", 2);
    let public = format!("{bo}.pub");
    let first = place.json(&["register", "bo", &public, "--key", &ada]);
    let second = place.run(&["register", "bo", &public, "--key", &ada, "--json"]);
    assert_eq!(second.code, 0, "{second:?}");
    let second: serde_json::Value = serde_json::from_str(&second.stdout).unwrap();
    assert_eq!(second, first);
    let registrations = place
        .log()
        .into_iter()
        .filter(|entry| entry["act"] == "registered")
        .count();
    assert_eq!(registrations, 2, "ada's and bo's");
}

fn agents_proposal(place: &Place) -> String {
    place.proposed("money-has-currency", "Every amount names its currency.")
}

#[test]
fn a_refusal_writes_nothing() {
    let place = Place::new();
    place.made();
    let version = agents_proposal(&place);
    let before = place.rows();
    let log = place.log();
    let refused = place.run(&["accept", &format!("money-has-currency@{version}")]);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert_eq!(place.log(), log);
    assert_eq!(place.rows(), before);
}

#[test]
fn a_refusal_answered_as_json() {
    let place = Place::new();
    place.made();
    let version = agents_proposal(&place);
    let outcome = place.run(&["accept", &format!("money-has-currency@{version}"), "--json"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-refused/1");
    let reason = answer["refused"]["reason"].as_str().unwrap();
    assert!(reason.starts_with("only a person accepts"), "{reason}");
}

#[test]
fn a_key_whose_program_cannot_sign_could_not_run() {
    let place = Place::new();
    let ada = place.made();
    let version = agents_proposal(&place);
    let log = place.log();
    let keygen = boom::sign::SshKeygen {
        program: place.dir.path().join("no-such-ssh-keygen"),
    };
    let outcome = place.run_with(
        &keygen,
        &[
            "accept",
            &format!("money-has-currency@{version}"),
            "--key",
            &ada,
        ],
    );
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("the key's program did not sign"),
        "{outcome:?}"
    );
    assert_eq!(place.log(), log);
}

#[test]
fn not_run_answered_as_json() {
    let place = Place::new();
    let outcome = place.run(&["show", "money-has-currency", "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-not-run/1");
    let reason = answer["not_run"]["reason"].as_str().unwrap();
    assert!(
        reason.contains(&support::path_arg(&place.store_folder())),
        "{reason}"
    );
}

#[test]
fn an_altered_entry_not_run_answered_as_json() {
    let place = Place::new();
    place.three_entries();
    place.alter_event(2, "its currency", "any currency");
    // An older entry changed is found by boom verify.
    let outcome = place.run(&["verify", "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-not-run/1");
    let reason = answer["not_run"]["reason"].as_str().unwrap();
    assert!(reason.contains("entry 2"), "{reason}");
}

#[test]
fn an_import_answered_as_json() {
    let place = Place::new();
    place.made();
    let dir = place.folder(
        "adr",
        &[(
            "0001-record-architecture-decisions.md",
            "---\nstatus: accepted\n---\n\n# Record architecture decisions\n",
        )],
    );
    let outcome = place.run(&[
        "import",
        "adr",
        &dir,
        "--repository",
        "shop",
        "--dry-run",
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-import/2");
    assert!(!outcome.stderr.is_empty(), "the words go to standard error");
}

#[test]
fn a_kind_it_does_not_take() {
    let place = Place::new();
    place.made();
    let outcome = place.refused(
        &[
            "propose",
            "widget",
            "money-has-currency",
            "Every amount names its currency.",
            "--provenance",
            "run-1",
        ],
        "invalid value 'widget'",
    );
    assert!(
        outcome
            .stderr
            .contains("invariant, decision, assumption, term, context"),
        "{outcome:?}"
    );
}

#[test]
fn a_note_answered_as_json() {
    let place = Place::new();
    place.made_by("chuck");
    let version = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let target = format!("boom-end-to-end@{version}");
    let outcome = place.run(&["note", &target, "--paragraph", "1", "A word.", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-note/2");
    assert_eq!(answer["note"].as_str().unwrap().len(), 12);
}

#[test]
fn a_note_on_an_invariant_answered_as_json() {
    let place = Place::new();
    place.made_by("chuck");
    let version = place.proposed(
        "status-read-from-events",
        "A record never holds its status.",
    );
    let outcome = place.run(&[
        "note",
        &format!("status-read-from-events@{version}"),
        "--paragraph",
        "0",
        "--selected",
        "status",
        "Which status?",
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-note/2");
    assert_eq!(answer["note"].as_str().unwrap().len(), 12);
    assert_eq!(answer["claim"], "status-read-from-events");
    assert_eq!(answer["paragraph"], 0);
    assert_eq!(answer["selected"]["words"], "status");
}

#[test]
fn a_show_answered_as_json() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let outcome = place.run(&["show", &format!("money-has-currency@{version}"), "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-show/3");
}

#[test]
fn the_commands() {
    let place = Place::new();
    let help = place.run_bare(&["--help"]).stdout;
    for command in [
        "init", "register", "key", "propose", "accept", "reject", "show", "log", "verify",
        "import", "repo", "rules", "terms", "policy", "note", "send", "sends", "acts", "page",
        "host", "hook", "mcp",
    ] {
        assert!(
            help.lines()
                .any(|line| line.trim_start().starts_with(&format!("{command} "))),
            "{command}: {help}"
        );
    }
    let import = place.run_bare(&["import", "--help"]).stdout;
    assert!(
        import
            .lines()
            .any(|line| line.trim_start().starts_with("ledger ")),
        "{import}"
    );
    let key = place.run_bare(&["key", "--help"]).stdout;
    for command in ["add", "remove", "show"] {
        assert!(
            key.lines()
                .any(|line| line.trim_start().starts_with(&format!("{command} "))),
            "{command}: {key}"
        );
    }
    place.made();
    place.refused(&["page", "--json"], "boom page takes no --json");
    place.refused(&["host", "--json"], "boom host takes no --json");
    place.refused(&["host", "--drive", "d-1"], "boom host takes no --drive");
}

/// With no file, the refusal says what the command takes.
#[test]
fn policy_check_takes_a_file() {
    let outcome = Place::new().run_bare(&["policy", "check"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains("<FILE>"), "{outcome:?}");
}

#[test]
fn the_rules_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let mut args = PROPOSAL.to_vec();
    args.extend(["--repository", "shop"]);
    let version = place.json(&args)["version"].as_str().unwrap().to_owned();
    place.accepted("money-has-currency", &version, &ada);
    let outcome = place.run(&["rules", "--repository", "shop", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-rules/1");
}

/// Each command names the store's folder and its drive: each command
/// takes --store, and each but host --drive.
#[test]
fn each_command_takes_the_store_and_its_drive() {
    fn leaves(command: &clap::Command, words: &str, found: &mut Vec<(String, clap::Command)>) {
        let subcommands: Vec<&clap::Command> = command
            .get_subcommands()
            .filter(|sub| sub.get_name() != "help")
            .collect();
        if subcommands.is_empty() {
            found.push((words.trim().to_owned(), command.clone()));
        }
        for sub in subcommands {
            leaves(sub, &format!("{words} {}", sub.get_name()), found);
        }
    }
    let mut found = Vec::new();
    let mut definition = boom::cli::definition();
    definition.build();
    leaves(&definition, "", &mut found);
    assert!(found.iter().any(|(words, _)| words == "host"));
    assert!(found.iter().any(|(words, _)| words == "import ledger"));
    for (words, command) in &found {
        let takes = |id: &str| command.get_arguments().any(|arg| arg.get_id() == id);
        assert!(takes("store"), "boom {words} takes --store");
        assert!(
            takes("drive"),
            "boom {words} takes --drive, refused where it names none"
        );
    }
}

/// A drive named on the command line: `--drive d-7` opens the store
/// `stores/boom_d-7` of the store's folder.
#[test]
fn a_drive_named_on_the_command_line() {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-7"]);
    assert_eq!(init.code, 0, "{init:?}");
    let log = place.run(&["log", "--drive", "d-7", "--json"]);
    assert_eq!(log.code, 0, "{log:?}");
    let answer: serde_json::Value = serde_json::from_str(&log.stdout).unwrap();
    assert_eq!(answer["entries"].as_array().unwrap().len(), 1);
    assert!(place.store.join("stores/boom_d-7/eventlog.db").is_file());
}

/// `boom verify --json` answers with one line of JSON: its format, the
/// head and the views it rebuilt.
#[test]
fn verify_answered_as_json() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["verify", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-verify/2");
    assert_eq!(answer["head"], place.head());
    assert_eq!(answer["rebuilt"], serde_json::json!([]));
}

#[test]
fn a_reject_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let target = format!("money-has-currency@{version}");
    let outcome = place.run(&["reject", &target, "--drop", "--key", &ada, "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-reject/4");
    assert_eq!(answer["round"], "drop");
}

#[test]
fn a_send_answered_as_json() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &chuck);
    let note = place.noted(
        &format!("money-has-currency@{version}"),
        0,
        "Which currency?",
    );
    let outcome = place.run(&["send", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-send/1");
    assert_eq!(answer["sent"], place.log().len());
    assert_eq!(answer["notes"][0]["note"], note["note"]);
    assert_eq!(answer["notes"].as_array().unwrap().len(), 1);
}

#[test]
fn the_sends_answered_as_json() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["sends", "--after", "0", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-sends/1");
    assert_eq!(answer["sends"], serde_json::json!([]));
    assert_eq!(answer["head"], 1);
}

#[test]
fn the_acts_answered_as_json() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["acts", "--origin", "elaboration:shop/refunds", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-acts/1");
    assert_eq!(answer["acts"], serde_json::json!([]));
    assert_eq!(answer["waits"], serde_json::json!([]));
    assert_eq!(answer["head"], 1);
}

#[test]
fn a_wait_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    let target = format!("money-has-currency@{version}");
    let outcome = place.run(&["wait", &target, "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-wait/1");
    assert_eq!(answer["ended"], "accepted");
}

/// boom wait exits 3 on a send back, and its answer is the send back,
/// not a run that could not run.
#[test]
fn boom_wait_on_a_send_back() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let target = format!("money-has-currency@{version}");
    place.json(&[
        "reject",
        &target,
        "--send-back",
        "--reason",
        "Name the currency's code.",
        "--key",
        &ada,
    ]);
    let outcome = place.run(&["wait", &target, "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-wait/1");
    assert_eq!(answer["ended"], "sent_back");
}

/// The one JSON object that `args` answers with, exiting 0.
fn one_json_object(place: &Place, args: &[&str]) -> serde_json::Value {
    let outcome = place.run(args);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    serde_json::from_str(&outcome.stdout).unwrap()
}

/// A store where ada registered bo with bo's security key: ada's key,
/// bo's security key and bo's passkey.
fn bo_and_a_passkey(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    (ada, bo, place.passkey("bo-passkey", 4))
}

#[test]
fn a_key_added_answered_as_json() {
    let place = Place::new();
    let (ada, _, passkey) = bo_and_a_passkey(&place);
    let public = format!("{passkey}.pub");
    let answer = one_json_object(
        &place,
        &["key", "add", "bo", &public, "--key", &ada, "--json"],
    );
    let key = place.keys.public_key(std::path::Path::new(&passkey));
    assert_eq!(answer["format"], "boom-key/1");
    assert_eq!(answer["person"], "bo");
    assert_eq!(answer["act"], "added");
    assert_eq!(answer["key"], boom::sign::key_line(&key));
    assert_eq!(answer["fingerprint"], boom::sign::fingerprint(&key));
    assert_eq!(answer["entry"], place.log().len());
}

#[test]
fn a_key_removed_answered_as_json() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_and_a_passkey(&place);
    place.json(&["key", "add", "bo", &format!("{passkey}.pub"), "--key", &ada]);
    let key = place.keys.public_key(std::path::Path::new(&bo));
    let fingerprint = boom::sign::fingerprint(&key);
    let answer = one_json_object(
        &place,
        &["key", "remove", "bo", &fingerprint, "--key", &ada, "--json"],
    );
    assert_eq!(answer["format"], "boom-key/1");
    assert_eq!(answer["person"], "bo");
    assert_eq!(answer["act"], "removed");
    assert_eq!(answer["key"], boom::sign::key_line(&key));
    assert_eq!(answer["fingerprint"], fingerprint);
    assert_eq!(answer["entry"], place.log().len());
}

#[test]
fn the_keys_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let answer = one_json_object(&place, &["key", "show", "--json"]);
    let key = place.keys.public_key(std::path::Path::new(&ada));
    assert_eq!(answer["format"], "boom-keys/1");
    let persons = answer["persons"].as_array().unwrap();
    assert_eq!(persons.len(), 1, "{answer}");
    assert_eq!(persons[0]["person"], "ada");
    assert_eq!(persons[0]["keys"][0]["key"], boom::sign::key_line(&key));
}

// The commands of an intent

#[test]
fn an_intents_version_answered_as_json() {
    let place = Place::new();
    place.made();
    let answer = one_json_object(
        &place,
        &[
            "intent",
            "propose",
            "checkout-in-under-a-minute",
            "Users complete checkout in under a minute.",
            "--provenance",
            "run-1",
            "--json",
        ],
    );
    assert_eq!(answer["format"], "boom-intent-act/1");
    assert_eq!(answer["version"].as_str().unwrap().len(), 12);
}

#[test]
fn the_intents_answered_as_json() {
    let place = Place::new();
    place.made();
    let answer = one_json_object(&place, &["intents", "--json"]);
    assert_eq!(answer["format"], "boom-intents/1");
    assert!(answer["intents"].is_array(), "{answer}");
}

#[test]
fn one_intent_answered_as_json() {
    let place = Place::new();
    place.made();
    place.json(&[
        "intent",
        "propose",
        "checkout-in-under-a-minute",
        "Users complete checkout in under a minute.",
        "--provenance",
        "run-1",
    ]);
    let answer = one_json_object(
        &place,
        &["intent", "show", "checkout-in-under-a-minute", "--json"],
    );
    assert_eq!(answer["format"], "boom-intent/1");
    for field in ["state", "versions", "acts", "claims"] {
        assert!(!answer[field].is_null(), "{field}: {answer}");
    }
}

#[test]
fn the_intent_acts_answered_as_json() {
    let place = Place::new();
    place.made();
    let answer = one_json_object(&place, &["intent", "acts", "--after", "0", "--json"]);
    assert_eq!(answer["format"], "boom-intent-acts/1");
    assert!(answer["acts"].is_array(), "{answer}");
    assert_eq!(answer["head"], 1);
}
