//! The store of sluice's claims that the tests of `boom hook` read, in
//! the crate and through the plugin, with the events that they give the
//! hooks. No one test file uses all of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use boom::claim::{Kind, Proposal};
use boom::entry::{Act, Actor, Attach, Entry};
use boom::store::{Append, Store};

use super::support::{path_arg, Place};

pub const SLUICE: &str = "https://github.com/boomdrivedev/sluice";

pub const HOST: &str = "sluice-host";

pub const HOST_GLOB: &str = "sluice:crates/sluice/src/host_process/**";

pub const FORGE: &str = "crates/sluice/src/host_process/forge.rs";

pub const RUNS: &str = "crates/sluice/src/host_process/runs.rs";

pub const ONE_READ: &str = "one-forge-read-per-repository-per-interval";

pub const ONE_READ_WORDS: &str =
    "A resident reads the forge one time at most in each interval for each repository.";

pub const ONE_READ_BODY: &str = "A resident reads the forge one time at most in each interval for each repository.\n\nBreaks the rule:\n- a forge read for each client request\n\nDoes not break it:\n- a test with a paused clock that counts the reads of an idle repository\n";

pub const QUEUE: &str = "the-queue-lands-one-at-a-time";

pub const QUEUE_WORDS: &str = "The queue lands one branch at a time.";

/// The version of an answer.
pub fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// Proposes with `args` and accepts the version with `key`, giving it.
pub fn accepted(place: &Place, key: &str, args: &[&str]) -> String {
    let mut all = args.to_vec();
    all.extend(["--provenance", "run-1"]);
    let version = version(&place.json(&all));
    place.accepted(args[2], &version, key);
    version
}

/// A store of ada's that registers `sluice`, with a worktree of it:
/// - the invariant `the-queue-lands-one-at-a-time`, bound to `sluice`;
/// - the term `run-log` of `sluice`, which replaces `drive log`;
/// - the decision `one-worker-limit-per-tool`, bound to `sluice`;
/// - the context `sluice-host`, with one glob;
/// - the invariant `one-forge-read-...`, with a body, bound only to
///   `sluice-host`;
/// - the decision `sluices-runs-end-with-its-host-process`, bound only to
///   `sluice-host`.
///
/// It gives ada's key and the folder of the worktree.
pub fn sluice(place: &Place) -> (String, PathBuf) {
    let ada = place.made();
    place.repo_added(&ada, "sluice", SLUICE);
    let folder = place.repository("sluice", Some(SLUICE));
    std::fs::create_dir_all(folder.join("crates/sluice/src/host_process")).unwrap();
    accepted(
        place,
        &ada,
        &[
            "propose",
            "invariant",
            QUEUE,
            QUEUE_WORDS,
            "--repository",
            "sluice",
        ],
    );
    accepted(
        place,
        &ada,
        &[
            "propose",
            "term",
            "run-log",
            "The log of a run.",
            "--repository",
            "sluice",
            "--replaces",
            "drive log",
        ],
    );
    let body = place.decision_body();
    accepted(
        place,
        &ada,
        &[
            "propose",
            "decision",
            "one-worker-limit-per-tool",
            "Each tool has one limit of workers on a host.",
            "--body",
            &body,
            "--repository",
            "sluice",
        ],
    );
    accepted(
        place,
        &ada,
        &[
            "propose",
            "context",
            HOST,
            "The host process of sluice: its forge reads, its runs and its workers.",
            "--path",
            HOST_GLOB,
        ],
    );
    let rule_body = place.file("rule.md", ONE_READ_BODY);
    accepted(
        place,
        &ada,
        &[
            "propose",
            "invariant",
            ONE_READ,
            ONE_READ_WORDS,
            "--body",
            &rule_body,
            "--context",
            HOST,
        ],
    );
    accepted(
        place,
        &ada,
        &[
            "propose",
            "decision",
            "sluices-runs-end-with-its-host-process",
            "The runs of sluice end with its host process.",
            "--body",
            &body,
            "--context",
            HOST,
        ],
    );
    (ada, folder)
}

/// A `SessionStart` event of the session `session` in `cwd`.
pub fn started(session: &str, cwd: &Path, source: &str) -> Value {
    json!({
        "session_id": session,
        "transcript_path": "/dev/null",
        "cwd": path_arg(cwd),
        "hook_event_name": "SessionStart",
        "source": source,
    })
}

/// An `Edit` event of the session `session` of `file` in `folder`, whose
/// new text is `text`.
pub fn edit(session: &str, folder: &Path, file: &str, text: &str) -> Value {
    json!({
        "session_id": session,
        "transcript_path": "/dev/null",
        "cwd": path_arg(folder),
        "hook_event_name": "PreToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path_arg(&folder.join(file)),
            "old_string": "a",
            "new_string": text,
        },
    })
}

/// The reason of a stop.
pub fn reason(answer: &Value) -> String {
    assert_eq!(answer["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    answer["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The number of the log's last entry.
pub fn head(place: &Place) -> u64 {
    place.log().len() as u64
}

/// The store's tables are not a database, so the store does not open.
pub fn unreadable(place: &Place) {
    let tables = place.tables_file();
    place.tables_deleted();
    std::fs::write(
        place.store_folder().join(tables),
        b"not a database, of any SQLite",
    )
    .unwrap();
}

/// Proposes each claim of `claims`, with what it binds, through the
/// library, and accepts them all in one act with `key`.
pub fn accepted_together(place: &Place, key: &str, claims: Vec<(Proposal, Attach)>) {
    let targets: Vec<String> = claims
        .iter()
        .map(|(claim, _)| format!("{}@{}", claim.name, claim.version))
        .collect();
    let signed: Vec<String> = claims
        .into_iter()
        .map(|(claim, attach)| {
            Entry {
                at: 1_763_424_600,
                rules: boom::judge::RULES,
                read: None,
                actor: Actor::Agent {
                    provenance: "many-claims".to_owned(),
                },
                act: Act::Proposed {
                    claim: Box::new(claim),
                    imported: None,
                    attach: Some(attach),
                    correlation: None,
                },
            }
            .signed_part()
        })
        .collect();
    let appends: Vec<Append<'_>> = signed
        .iter()
        .map(|signed| Append {
            signed,
            signature: None,
            blobs: &[],
        })
        .collect();
    let mut store = Store::open(&place.location()).unwrap();
    store.append_all(&appends).unwrap();
    drop(store);
    let mut args = vec!["accept"];
    args.extend(targets.iter().map(String::as_str));
    args.extend(["--key", key]);
    place.json(&args);
}

/// `count` invariants of `sluice` of 150 characters each, accepted by
/// `key`, giving the line of each in the text of `boom rules`.
pub fn many_rules(place: &Place, key: &str, count: usize) -> Vec<String> {
    let mut lines = Vec::with_capacity(count);
    let claims = (0..count)
        .map(|at| {
            let name = format!("rule-number-{at:03}");
            let statement = format!("{:a<149}.", format!("Rule number {at} holds, "));
            assert_eq!(statement.len(), 150);
            lines.push(format!("{name}: {statement}"));
            let claim = Proposal::new(
                Kind::Invariant,
                &name,
                &statement,
                Vec::new(),
                None,
                None,
                None,
            );
            (claim, of_sluice())
        })
        .collect();
    accepted_together(place, key, claims);
    lines
}

/// `count` contexts of `sluice` with names of 30 characters, accepted by
/// `key`, giving their names.
pub fn many_contexts(place: &Place, key: &str, count: usize) -> Vec<String> {
    let mut names = Vec::with_capacity(count);
    let claims = (0..count)
        .map(|at| {
            let name = format!("{:a<26}-{at:03}", "sluice-context-");
            assert_eq!(name.len(), 30);
            let mut claim = Proposal::new(
                Kind::Context,
                &name,
                "A part of sluice.",
                Vec::new(),
                None,
                None,
                None,
            );
            claim.paths = vec![format!("sluice:src/part-{at}/**")];
            claim.version = claim.fingerprint(None);
            names.push(name);
            (claim, of_sluice())
        })
        .collect();
    accepted_together(place, key, claims);
    names
}

fn of_sluice() -> Attach {
    Attach {
        repositories: vec!["sluice".to_owned()],
        contexts: Vec::new(),
    }
}
