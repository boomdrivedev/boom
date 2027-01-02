//! `boom hook`: what boom gives the session of an agent, and when. At
//! session start, how to read the rules of the
//! repository, within the limit of the harness. Before the first edit of a file in a
//! context, a stop with the rules of the context and their bodies. One
//! line for the person. The record of a session, outside each repository
//! and outside the store.

use super::hooks_store::{
    accepted, edit, head, many_contexts, many_rules, reason, sluice, started, unreadable, version,
    FORGE, HOST, HOST_GLOB, ONE_READ, ONE_READ_WORDS, QUEUE, QUEUE_WORDS, RUNS, SLUICE,
};
use super::support;

use std::path::PathBuf;

use serde_json::{json, Value};
use support::{path_arg, Holding, Place, SHORT_WAIT};

const READER: &str = "sluice-reader";
const SITE: &str = "sluice-site";

/// The line that session start gives after a compaction alone.
const COMPACTED: &str = "Your conversation was compacted. Read again, with `boom show`, each rule that your plan, your brief or your draft names.\n";

/// `boom hook <event>` on the place's store, with `event` on standard
/// input and the place's environment.
fn hook(place: &Place, event: &str, given: &Value) -> boom::cli::Outcome {
    hook_with(place, &place.env, event, given)
}

/// `boom hook <event>` as [`hook`] runs it, in `env`.
fn hook_with(
    place: &Place,
    env: &boom::cli::Env,
    event: &str,
    given: &Value,
) -> boom::cli::Outcome {
    let store = place.store_arg();
    boom::cli::run_with_input(
        ["hook", event, "--store", &store],
        &place.keys,
        env,
        &mut given.to_string().as_bytes(),
    )
}

/// The answer on standard output, asserting the hook answered with one.
fn answer(outcome: &boom::cli::Outcome) -> Value {
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stderr, "", "{outcome:?}");
    assert!(outcome.stdout.ends_with('\n'), "{outcome:?}");
    serde_json::from_str(&outcome.stdout).unwrap()
}

/// The text that a hook of session start gives the agent.
fn agents_text(answer: &Value) -> String {
    answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The text that a start of `source` in `folder` gives the agent.
fn text_at(place: &Place, folder: &std::path::Path, source: &str) -> String {
    agents_text(&answer(&hook(
        place,
        "session-start",
        &started("s-1", folder, source),
    )))
}

/// Asserts the hook exited 0 with both streams empty.
fn silent(outcome: &boom::cli::Outcome) {
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        (outcome.stdout.as_str(), outcome.stderr.as_str()),
        ("", ""),
        "{outcome:?}"
    );
}

/// The folder of the record of the session `session`.
fn record(place: &Place, session: &str) -> PathBuf {
    place.dir.path().join("state/boom/sessions").join(session)
}

// boom hook answers an event of Claude Code

#[test]
fn json_is_refused() {
    let place = Place::new();
    for event in ["session-start", "pre-tool-use"] {
        let outcome = place.run(&["hook", event, "--json"]);
        assert_eq!(outcome.code, 2, "{outcome:?}");
        assert!(
            outcome
                .stderr
                .contains("a hook always answers in the JSON of Claude Code"),
            "{outcome:?}"
        );
    }
}

#[test]
fn the_store_does_not_change() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    // Tables of an older shape: each hook answers from the tables built
    // again from the log, and commits nothing. The test reads the log's
    // events itself, so no command of its own builds the tables first.
    let tables = place.tables_file();
    let stem = tables.trim_end_matches(".db");
    let current = || {
        place.state_files().iter().any(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(stem)
        })
    };
    let before = place.rows();
    for (event, given) in [
        ("session-start", started("s-1", &folder, "startup")),
        ("pre-tool-use", edit("s-1", &folder, FORGE, "x")),
    ] {
        place.older_form();
        assert!(!current(), "the tables are of an older shape");
        let answered = answer(&hook(&place, event, &given));
        assert!(current(), "{event} built the tables again");
        match event {
            "session-start" => assert!(answered["systemMessage"]
                .as_str()
                .unwrap()
                .starts_with("Boom: 4 claims for sluice")),
            _ => assert!(reason(&answered).contains(ONE_READ), "{answered}"),
        }
        assert_eq!(place.rows(), before, "{event} committed nothing");
    }
}

// Session start

#[test]
fn the_text_at_a_start() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    many_rules(&place, &ada, 31);
    accepted(
        &place,
        &ada,
        &["propose", "term", "link", "A name of an entry.", "--system"],
    );
    let entry = head(&place);
    let answer = answer(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
    assert_eq!(
        answer["systemMessage"],
        format!("Boom: 36 claims for sluice, at entry {entry}")
    );
    assert_eq!(
        answer["hookSpecificOutput"]["hookEventName"],
        "SessionStart"
    );
    // Three numbers, and no statement, no rule and no decision.
    assert_eq!(
        agents_text(&answer),
        format!(
            "Where your instructions open the rules with 'These are the accepted rules that bind work in this repository', you hold them. Otherwise you do not hold them yet. 35 rules bind sluice at entry {entry}: 1 of the whole system, 33 of sluice, 1 of its contexts.
Before you plan, design or judge work: run `boom rules`, save the text to a file, and read the file whole, in parts where your reader has a limit.
Before you build: read each rule that your plan or your brief names, with `boom show <name>`.
More:
- boom search <words>: the claims whose words hold <words>.
- boom show <name>: a claim in full, with its version. A rule gives what breaks it and what does not.
- boom propose <kind> <name> \"<statement>\": propose a claim for a person to accept. Load the skill boom:proposing-claims first.
Contexts, 1, whose rules come at your first edit of a file in each: sluice-host.
"
        )
    );
}

#[test]
fn the_words_by_which_an_agent_knows_that_it_holds_the_rules() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let text = text_at(&place, &folder, "startup");
    let quoted = text.split('\'').nth(1).unwrap();
    let rules = place.run_in(&folder, &["rules"]);
    assert_eq!(rules.code, 0, "{rules:?}");
    assert!(quoted.len() > 20, "{text}");
    assert!(rules.stdout.starts_with(quoted), "{quoted}: {rules:?}");
}

#[test]
fn a_repository_with_no_context() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "sluice", SLUICE);
    let folder = place.repository("sluice", Some(SLUICE));
    accepted(
        &place,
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
    let text = text_at(&place, &folder, "startup");
    let entry = head(&place);
    assert!(
        text.contains(&format!(
            "1 rule binds sluice at entry {entry}: 0 of the whole system, 1 of sluice.\n"
        )),
        "{text}"
    );
    assert!(!text.to_lowercase().contains("context"), "{text}");
}

#[test]
fn a_claim_bound_to_a_context_only() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    assert_eq!(
        place.show(ONE_READ)["kind"],
        "invariant",
        "bound to {HOST} alone"
    );
    let text = text_at(&place, &folder, "startup");
    let entry = head(&place);
    assert!(
        text.contains(&format!(
            "3 rules bind sluice at entry {entry}: 0 of the whole system, 2 of sluice, 1 of its contexts.\n"
        )),
        "{text}"
    );
    assert!(text.contains(&format!("in each: {HOST}.\n")), "{text}");
}

/// The start and `boom rules` give the same three numbers, each the
/// number of distinct names that `boom rules` lists there: a rule in two
/// contexts, which it lists under both, counts one time.
#[test]
fn the_same_numbers_as_boom_rules() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    many_rules(&place, &ada, 3);
    for (kind, name, words, bound) in [
        ("term", "link", "A name of an entry.", &["--system"][..]),
        (
            "context",
            SITE,
            "The site of sluice.",
            &["--path", "sluice:site/**"],
        ),
        (
            "invariant",
            "it-binds-two-contexts",
            "It binds two contexts.",
            &["--context", HOST, "--context", SITE],
        ),
        (
            "invariant",
            "it-binds-both",
            "It binds sluice and a context.",
            &["--repository", "sluice", "--context", HOST],
        ),
    ] {
        let mut args = vec!["propose", kind, name, words];
        args.extend(bound);
        accepted(&place, &ada, &args);
    }

    let rules = place.run_in(&folder, &["rules"]);
    assert_eq!(rules.code, 0, "{rules:?}");
    let rules = rules.stdout;
    assert_eq!(
        rules.matches("it-binds-two-contexts:").count(),
        2,
        "{rules}"
    );
    // The names under each heading that opens so, each one time.
    let names = |heading: &str| -> usize {
        rules
            .split("\n\n")
            .filter(|part| part.starts_with(heading))
            .flat_map(|part| part.lines().skip(1))
            .map(|line| line.split_once(": ").unwrap().0)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    let system = names("The rules of the whole system:");
    let own = names("The rules of sluice, ");
    let contexts = names("The rules of the context ");
    assert_eq!((system, own, contexts), (1, 6, 2), "{rules}");

    assert!(
        rules.contains(&format!(
            "\nThe rules of sluice, {own}, beside the {system} of the whole system above and the {contexts} of its contexts below, at entry "
        )),
        "{rules}"
    );
    let text = text_at(&place, &folder, "startup");
    assert!(
        text.contains(&format!(
            " {} rules bind sluice at entry {}: {system} of the whole system, {own} of sluice, {contexts} of its contexts.\n",
            system + own + contexts,
            head(&place)
        )),
        "{text}"
    );
}

/// A rule that a person took out of force is in none of the numbers.
#[test]
fn a_deprecated_rule_at_a_start() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let counted = || {
        let given = hook(&place, "session-start", &started("s-1", &folder, "startup"));
        answer(&given)["systemMessage"].as_str().unwrap().to_owned()
    };
    assert!(counted().starts_with("Boom: 4 claims for sluice"));
    let version = place.show(QUEUE)["accepted"].as_str().unwrap().to_owned();
    place.json(&[
        "deprecate",
        &format!("{QUEUE}@{version}"),
        "--reason",
        "The queue is gone.",
        "--key",
        &ada,
    ]);
    assert!(counted().starts_with("Boom: 3 claims for sluice"));
}

#[test]
fn many_rules_at_a_start() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "sluice", SLUICE);
    let folder = place.repository("sluice", Some(SLUICE));
    many_rules(&place, &ada, 300);
    let text = text_at(&place, &folder, "startup");
    assert!(text.chars().count() < 5_000, "{text}");
    assert!(text.contains("300 rules bind sluice at entry "), "{text}");
}

/// Asserts the text of a start of `source` where `sluice` has 200
/// contexts: their number, and no name.
fn many_contexts_at(source: &str) -> String {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "sluice", SLUICE);
    let folder = place.repository("sluice", Some(SLUICE));
    let names = many_contexts(&place, &ada, 200);
    let text = text_at(&place, &folder, source);
    assert!(text.chars().count() < 5_000, "{text}");
    assert!(
        text.contains("This repository has 200 contexts, whose rules come at your first edit of a file in each. `boom rules` lists them.\n"),
        "{text}"
    );
    for name in &names {
        assert!(!text.contains(name.as_str()), "{name}: {text}");
    }
    let rules = place.run_in(&folder, &["rules"]).stdout;
    for name in &names {
        assert!(rules.contains(name.as_str()), "{name}: {rules}");
    }
    text
}

#[test]
fn many_contexts_at_a_startup() {
    many_contexts_at("startup");
}

// After a compaction

#[test]
fn compacted_session_is_told_to_read_its_rules_again() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let start = text_at(&place, &folder, "startup");
    assert_eq!(
        text_at(&place, &folder, "compact"),
        format!("{start}{COMPACTED}")
    );
}

#[test]
fn compacted_is_said_at_no_other_start() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let start = text_at(&place, &folder, "startup");
    assert!(!start.contains("compacted"), "{start}");
    for source in ["resume", "clear"] {
        assert_eq!(text_at(&place, &folder, source), start, "{source}");
    }
}

#[test]
fn compacted_session_with_many_contexts() {
    let text = many_contexts_at("compact");
    assert!(text.ends_with(COMPACTED), "{text}");
}

#[test]
fn session_start_of_a_repository_with_no_claim_says_nothing() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "sluice", SLUICE);
    let folder = place.repository("sluice", Some(SLUICE));
    silent(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
}

#[test]
fn session_start_in_no_registered_repository() {
    let place = Place::new();
    let (_, _) = sluice(&place);
    let shop = place.repository("shop", Some("https://github.com/a/shop"));
    silent(&hook(
        &place,
        "session-start",
        &started("s-1", &shop, "startup"),
    ));
    let outside = place.empty_folder("outside");
    silent(&hook(
        &place,
        "session-start",
        &started("s-1", &outside, "startup"),
    ));
}

#[test]
fn no_store_is_made() {
    let place = Place::new();
    let folder = place.repository("sluice", Some(SLUICE));
    silent(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert!(!place.store.exists());
}

#[test]
fn a_launcher_name_not_registered() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let mut env = place.env.clone();
    env.boom_repository = Some("nowhere".to_owned());
    let outcome = hook_with(
        &place,
        &env,
        "session-start",
        &started("s-1", &folder, "startup"),
    );
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains("nowhere"), "{outcome:?}");
    env.boom_repository = Some("Shop".to_owned());
    let outcome = hook_with(
        &place,
        &env,
        "session-start",
        &started("s-1", &folder, "startup"),
    );
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains("Shop"), "{outcome:?}");
}

// The edit

#[test]
fn the_rules_of_a_context_come_before_the_first_edit_in_it() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let entry = head(&place);
    let first = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert_eq!(
        first["systemMessage"],
        "Boom: 1 rule and 1 decision for sluice-host"
    );
    let host = place.show(HOST)["accepted"].as_str().unwrap().to_owned();
    let rule = place.show(ONE_READ)["accepted"]
        .as_str()
        .unwrap()
        .to_owned();
    let expected = format!(
        "Boom: 1 rule and 1 decision for sluice-host, at entry {entry}
This is the first edit in this session of a file in the context sluice-host. Boom stopped it so that you read the rules of the context first. Make the edit again, so that it holds these rules.
context sluice-host@{host}: The host process of sluice: its forge reads, its runs and its workers.
  paths: {HOST_GLOB}
Rules, 1:
invariant {ONE_READ}@{rule}: {ONE_READ_WORDS}
  Breaks the rule:
  - a forge read for each client request

  Does not break it:
  - a test with a paused clock that counts the reads of an idle repository
Decisions, 1, by name:
decision sluices-runs-end-with-its-host-process
More: boom show <name> gives a claim in full."
    );
    assert_eq!(reason(&first), expected);
    // The record holds the context, and the worktree holds no new file.
    assert!(record(&place, "s-1").join(HOST).is_file());
    let mut files: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(files, [".git", "crates"]);
    // The edit made again, and another file of the same context.
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, RUNS, "x"),
    ));
    // Another session gets the rules again.
    let other = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-2", &folder, RUNS, "x"),
    ));
    assert!(reason(&other).contains(ONE_READ));
}

#[test]
fn a_file_in_no_context() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, "README.md", "x"),
    ));
    assert!(!record(&place, "s-1").exists());
}

#[test]
fn a_context_with_no_claim() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "context",
            SITE,
            "The site of sluice.",
            "--path",
            "sluice:site/**",
        ],
    );
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, "site/index.md", "x"),
    ));
    assert!(!record(&place, "s-1").join(SITE).exists());
}

/// An agent's proposal of the relationship `name`, the second of `sides`
/// conforming to the first, with `extra`, giving its version.
fn relating(place: &Place, name: &str, sides: [&str; 2], extra: &[&str]) -> String {
    let mut args = vec![
        "propose",
        "relationship",
        name,
        "The one takes the words of the other as they are.",
        "--pattern",
        "conformist",
        "--upstream",
        sides[0],
        "--downstream",
        sides[1],
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    version(&place.json(&args))
}

/// The store of [`sluice`] with the accepted context `sluice-site`, which
/// no claim binds, giving ada's key and the folder.
fn with_site(place: &Place) -> (String, PathBuf) {
    let (ada, folder) = sluice(place);
    accepted(
        place,
        &ada,
        &[
            "propose",
            "context",
            SITE,
            "The site of sluice.",
            "--path",
            "sluice:site/**",
        ],
    );
    (ada, folder)
}

/// A first edit in a context that a rule binds and a relationship names
/// gets the relationship's line, and then the rule with its body
/// (session-context's "A context with a relationship and a rule").
#[test]
fn relationships_with_a_rule() {
    let place = Place::new();
    let (ada, folder) = with_site(&place);
    let held = relating(&place, "the-host-conforms", [SITE, HOST], &[]);
    place.accepted("the-host-conforms", &held, &ada);
    let stopped = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert_eq!(
        stopped["systemMessage"],
        "Boom: 1 relationship, 1 rule and 1 decision for sluice-host"
    );
    let text = reason(&stopped);
    let line = text
        .find(&format!(
            "relationship the-host-conforms@{held}: sluice-site -> sluice-host: conformist\n"
        ))
        .unwrap_or_else(|| panic!("{text}"));
    let rule = text.find(&format!("invariant {ONE_READ}@")).unwrap();
    assert!(line < rule, "{text}");
    assert!(
        text.contains("a forge read for each client request"),
        "{text}"
    );
}

/// A first edit in a context that no claim binds and a relationship names
/// is stopped with the relationship's line, and the record of the session
/// holds the context (session-context's "A context with a relationship
/// alone").
#[test]
fn relationships_alone() {
    let place = Place::new();
    let (ada, folder) = with_site(&place);
    let held = relating(&place, "the-host-conforms", [SITE, HOST], &[]);
    place.accepted("the-host-conforms", &held, &ada);
    let site = edit("s-1", &folder, "site/index.md", "x");
    let stopped = answer(&hook(&place, "pre-tool-use", &site));
    assert_eq!(
        stopped["systemMessage"],
        "Boom: 1 relationship for sluice-site"
    );
    let text = reason(&stopped);
    assert!(
        text.contains("sluice-site -> sluice-host: conformist"),
        "{text}"
    );
    assert!(
        text.contains("so that you read the relationships of the context first"),
        "{text}"
    );
    assert!(record(&place, "s-1").join(SITE).is_file());
    silent(&hook(&place, "pre-tool-use", &site));
}

/// A first edit gives one line for each of two relationships of the same
/// two contexts, by name (session-context's "Two relationships of the same
/// two contexts").
#[test]
fn relationships_of_the_same_two_contexts() {
    let place = Place::new();
    let (ada, folder) = with_site(&place);
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "term",
            "page-view",
            "One read of a page.",
            "--repository",
            "sluice",
        ],
    );
    let first = relating(
        &place,
        "the-host-conforms",
        [SITE, HOST],
        &["--term", "page-view=sluice-site"],
    );
    place.accepted("the-host-conforms", &first, &ada);
    let second = relating(
        &place,
        "a-site-conforms",
        [HOST, SITE],
        &["--term", "run-log=sluice-host"],
    );
    place.accepted("a-site-conforms", &second, &ada);
    let text = reason(&answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, "site/index.md", "x"),
    )));
    assert!(
        text.contains(&format!(
            "relationship a-site-conforms@{second}: sluice-host -> sluice-site: conformist; run-log crosses, sluice-host defines it\n\
             relationship the-host-conforms@{first}: sluice-site -> sluice-host: conformist; page-view crosses, sluice-site defines it\n"
        )),
        "{text}"
    );
}

/// An edit in a context that only a waiting relationship names passes in
/// silence (session-context's "A relationship that waits").
#[test]
fn relationships_that_wait() {
    let place = Place::new();
    let (_, folder) = with_site(&place);
    relating(&place, "the-host-conforms", [SITE, HOST], &[]);
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, "site/index.md", "x"),
    ));
    assert!(!record(&place, "s-1").join(SITE).exists());
}

#[test]
fn a_file_in_two_contexts() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "context",
            READER,
            "The reader of the forge.",
            "--path",
            "sluice:crates/sluice/src/host_process/forge.rs",
        ],
    );
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "invariant",
            "one-read-in-flight",
            "Many triggers of one read make one read in flight.",
            "--context",
            READER,
        ],
    );
    // The record holds sluice-host: the reason gives sluice-reader only.
    answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, RUNS, "x"),
    ));
    let both = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert_eq!(both["systemMessage"], "Boom: 1 rule for sluice-reader");
    let text = reason(&both);
    assert!(text.contains("one-read-in-flight"), "{text}");
    assert!(!text.contains(ONE_READ), "{text}");
    // A new session gets both contexts in one stop.
    let new = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-2", &folder, FORGE, "x"),
    ));
    assert_eq!(
        new["systemMessage"],
        "Boom: 2 rules and 1 decision for sluice-host and sluice-reader"
    );
    let text = reason(&new);
    assert!(
        text.contains("a file in the contexts sluice-host and sluice-reader"),
        "{text}"
    );
    assert!(text.contains(ONE_READ) && text.contains("one-read-in-flight"));
}

#[test]
fn another_tool() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let bash = json!({
        "session_id": "s-1",
        "cwd": path_arg(&folder),
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": {"command": "echo drive log > crates/sluice/src/host_process/forge.rs"},
    });
    silent(&hook(&place, "pre-tool-use", &bash));
}

// The record of a session

#[test]
fn a_session_id_that_is_not_a_name() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    for session in ["../x", "", "a b", "a/b"] {
        silent(&hook(
            &place,
            "pre-tool-use",
            &edit(session, &folder, FORGE, "x"),
        ));
    }
    assert!(!place.dir.path().join("state/boom/x").exists());
    assert!(!place.dir.path().join("state/boom/sessions").exists());
    // The terms are still checked.
    let stopped = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("../x", &folder, FORGE, "the drive log"),
    ));
    assert!(reason(&stopped).contains("\"drive log\""));
    assert!(!reason(&stopped).contains(ONE_READ));
}

#[test]
fn a_cleared_or_compacted_session_gets_the_rules_again() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    // Resumed: the transcript still holds the rules.
    answer(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "resume"),
    ));
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    for source in ["compact", "clear"] {
        answer(&hook(
            &place,
            "session-start",
            &started("s-1", &folder, source),
        ));
        assert!(!record(&place, "s-1").exists(), "{source}");
        let again = answer(&hook(
            &place,
            "pre-tool-use",
            &edit("s-1", &folder, FORGE, "x"),
        ));
        assert!(reason(&again).contains(ONE_READ), "{source}");
    }
}

#[test]
fn a_record_that_no_hook_changed_in_30_days_is_deleted() {
    let mut place = Place::new();
    let (_, folder) = sluice(&place);
    answer(&hook(
        &place,
        "pre-tool-use",
        &edit("old", &folder, FORGE, "x"),
    ));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let day = 24 * 60 * 60;
    place.at(now + 29 * day);
    answer(&hook(
        &place,
        "session-start",
        &started("new", &folder, "startup"),
    ));
    assert!(record(&place, "old").exists());
    place.at(now + 31 * day);
    answer(&hook(
        &place,
        "session-start",
        &started("new", &folder, "startup"),
    ));
    assert!(!record(&place, "old").exists());
}

// Old words and rules in one answer

#[test]
fn an_old_word_only() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let stopped = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, "README.md", "Read the drive log."),
    ));
    assert_eq!(stopped["systemMessage"], "Boom: 1 old word in README.md");
    let file = path_arg(&folder.join("README.md"));
    assert_eq!(
        reason(&stopped),
        format!(
            "Boom: 1 old word of an accepted term: write the term in place of each.\n\
             {file}, line 1 of the new text: \"drive log\" is replaced by run log in sluice: The log of a run."
        )
    );
}

#[test]
fn an_old_word_in_a_new_context() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let stopped = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "Read the drive log."),
    ));
    assert_eq!(
        stopped["systemMessage"],
        format!("Boom: 1 old word in {FORGE}, and 1 rule and 1 decision for sluice-host")
    );
    let text = reason(&stopped);
    let old = text.find("\"drive log\"").unwrap();
    let rules = text.find(ONE_READ).unwrap();
    assert!(old < rules, "{text}");
    assert!(record(&place, "s-1").join(HOST).is_file());
    // The edit made again with the term: the hook is silent.
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "Read the run log."),
    ));
}

// Silent where nothing applies

#[test]
fn delivery_off() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let off = place.run(&["repo", "set", "sluice", "--session", "off", "--key", &ada]);
    assert_eq!(off.code, 0, "{off:?}");
    silent(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert!(!record(&place, "s-1").exists());
    // The terms are still checked.
    let stopped = answer(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &folder, FORGE, "the drive log"),
    ));
    assert_eq!(
        stopped["systemMessage"],
        format!("Boom: 1 old word in {FORGE}")
    );
}

#[test]
fn a_file_in_no_registered_repository() {
    let place = Place::new();
    sluice(&place);
    let shop = place.repository("shop", Some("https://github.com/a/shop"));
    silent(&hook(
        &place,
        "pre-tool-use",
        &edit("s-1", &shop, "a.md", "the drive log"),
    ));
}

// A hook names what it cannot read

#[test]
fn a_store_that_cannot_be_read() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    unreadable(&place);
    let outcome = hook(&place, "pre-tool-use", &edit("s-1", &folder, FORGE, "x"));
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains(&support::path_arg(&place.store_folder())),
        "{outcome:?}"
    );
    assert_eq!(outcome.stdout, "");
}

/// Asserts that session start answered as where it cannot read the store:
/// exit 0, one line for the person that names the store, and for the
/// agent the cause and `boom rules`. It gives the cause.
fn no_claims_given(place: &Place, outcome: &boom::cli::Outcome) -> String {
    let answer = answer(outcome);
    let line = answer["systemMessage"].as_str().unwrap();
    assert!(!line.contains('\n'), "{line}");
    let cause = line
        .strip_prefix("Boom: no claims given: ")
        .unwrap_or_else(|| panic!("{line}"));
    assert!(
        cause.contains(&support::path_arg(&place.store_folder())),
        "{line}"
    );
    assert_eq!(
        answer["hookSpecificOutput"]["hookEventName"],
        "SessionStart"
    );
    let text = answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.contains(cause.trim_end_matches('.')), "{text}");
    assert!(
        text.contains("`boom rules` gives the rules of this repository."),
        "{text}"
    );
    cause.to_owned()
}

#[test]
fn a_store_that_cannot_be_read_after_a_compaction() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    unreadable(&place);
    let outcome = hook(&place, "session-start", &started("s-1", &folder, "compact"));
    no_claims_given(&place, &outcome);
    let text = agents_text(&answer(&outcome));
    assert!(text.ends_with(&format!("\n{COMPACTED}")), "{text}");
    let text = text_at(&place, &folder, "startup");
    assert!(!text.contains("compacted"), "{text}");
}

#[test]
fn a_store_that_cannot_be_read_for_a_long_cause() {
    let cause = "a long cause ".repeat(500);
    let cause = &cause[..6_000];
    for compacted in [false, true] {
        let answer = boom::hook::no_claims_given(cause, compacted);
        assert_eq!(
            answer["systemMessage"],
            format!("Boom: no claims given: {}", cause.trim())
        );
        let text = agents_text(&answer);
        assert!(text.contains(&cause[..1_000]), "{text}");
        assert!(!text.contains(&cause[..1_001]), "{text}");
        assert!(text.contains("`boom rules`"), "{text}");
        assert!(text.chars().count() < 5_000, "{text}");
    }
}

#[test]
fn a_session_starts_on_a_store_that_cannot_be_read() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    unreadable(&place);
    let outcome = hook(&place, "session-start", &started("s-1", &folder, "startup"));
    no_claims_given(&place, &outcome);
}

// A session starts while another process holds the store

/// The forced order of 2026-12-11: another boom command holds the store
/// alone, and a session starts in a worktree of `sluice`. The hook reads
/// the store through that command, while it still holds it.
#[test]
fn a_session_starts_while_a_command_holds_the_store() {
    let mut place = Place::new();
    let (_, folder) = sluice(&place);
    let entry = head(&place);
    place.env.store_wait = SHORT_WAIT;
    let holding = Holding::with(&place, |location| {
        boom::store::Store::open(location).unwrap()
    });
    let outcome = hook(&place, "session-start", &started("s-1", &folder, "startup"));
    holding.release();
    let answer = answer(&outcome);
    assert_eq!(
        answer["systemMessage"],
        format!("Boom: 4 claims for sluice, at entry {entry}")
    );
    let text = agents_text(&answer);
    assert!(
        text.contains(&format!("3 rules bind sluice at entry {entry}: ")),
        "{text}"
    );
}

/// A process that answers no read holds the store past the wait, as
/// LiveStore holds it while it opens the store, and a session starts in
/// a worktree of `sluice`: the hook exits 0 with the cause.
#[test]
fn a_session_starts_while_the_store_is_held_past_the_wait() {
    let mut place = Place::new();
    let (_, folder) = sluice(&place);
    place.env.store_wait = SHORT_WAIT;
    let held = place.held_raw();
    let outcome = hook(&place, "session-start", &started("s-1", &folder, "startup"));
    drop(held);
    let cause = no_claims_given(&place, &outcome);
    assert!(cause.contains("is held by another process"), "{cause}");
}

#[test]
fn an_event_that_is_not_json() {
    let place = Place::new();
    let store = place.store_arg();
    let outcome = boom::cli::run_with_input(
        ["hook", "pre-tool-use", "--store", &store],
        &place.keys,
        &place.env,
        &mut "not json".as_bytes(),
    );
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains("not JSON"), "{outcome:?}");
}

// The plugin's hooks, as Claude Code runs them, with the boom the tree
// builds.

#[test]
fn session_start_gives_no_narrative() {
    let place = Place::new();
    let ada = place.made();
    let shop = "https://github.com/example/shop";
    place.repo_added(&ada, "shop", shop);
    let folder = place.repository("shop", Some(shop));
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "invariant",
            "refund-within-payment",
            "A refund never exceeds the payment.",
            "--repository",
            "shop",
        ],
    );
    let narrative = version(&place.narrative(
        "shop-end-to-end",
        "The shop, end to end",
        support::NARRATIVE,
        &["--repository", "shop"],
    ));
    place.accepted("shop-end-to-end", &narrative, &ada);
    let target = format!("shop-end-to-end@{narrative}");
    place.noted(&target, 2, "Say what a claim is.");
    place.noted(&target, 3, "Say who reads the status.");
    let answer = answer(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
    let text = answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.contains("1 rule binds shop at entry "), "{text}");
    assert_eq!(
        answer["systemMessage"],
        format!("Boom: 1 claim for shop, at entry {}", head(&place))
    );
    for absent in ["shop-end-to-end", "narrative", "note", "Say what"] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
}

#[test]
fn session_start_gives_no_outline() {
    let place = Place::new();
    let ada = place.made();
    let shop = "https://github.com/example/shop";
    place.repo_added(&ada, "shop", shop);
    let folder = place.repository("shop", Some(shop));
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "invariant",
            "refund-within-payment",
            "A refund never exceeds the payment.",
            "--system",
        ],
    );
    let narrative = version(&place.narrative(
        "shop-end-to-end",
        "The shop, end to end",
        support::NARRATIVE,
        &["--repository", "shop"],
    ));
    place.accepted("shop-end-to-end", &narrative, &ada);
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "outline",
            "shop-design-book",
            "The design book of the shop",
            "--view",
            "book",
            "--narrative",
            "shop-end-to-end",
        ],
    );
    let answer = answer(&hook(
        &place,
        "session-start",
        &started("s-1", &folder, "startup"),
    ));
    let text = answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(text.contains("1 rule binds shop at entry "), "{text}");
    for absent in ["shop-design-book", "outline", "The design book"] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
}

// The first edit in a context gives its terms

const CART: &str = "What a person will buy.";

/// The store of [`sluice`] with the context `checkout` and the term `cart`
/// of it, which replaces `basket`, accepted; giving ada's key, the folder
/// and a file of `checkout`.
fn with_cart(place: &Place) -> (String, PathBuf, &'static str) {
    let (ada, folder) = sluice(place);
    std::fs::create_dir_all(folder.join("src/checkout")).unwrap();
    accepted(
        place,
        &ada,
        &[
            "propose",
            "context",
            "checkout",
            "Checkout takes a cart to a placed order.",
            "--path",
            "sluice:src/checkout/**",
        ],
    );
    accepted(
        place,
        &ada,
        &[
            "propose",
            "term",
            "cart",
            CART,
            "--context",
            "checkout",
            "--replaces",
            "basket",
        ],
    );
    (ada, folder, "src/checkout/cart.rs")
}

/// The reason of the hook's stop of an edit of `file` that writes `text`.
fn stopped_edit(place: &Place, folder: &std::path::Path, file: &str, text: &str) -> String {
    reason(&answer(&hook(
        place,
        "pre-tool-use",
        &edit("s-1", folder, file, text),
    )))
}

#[test]
fn terms_of_a_context_with_an_invariant_and_a_term() {
    let place = Place::new();
    let (ada, folder, file) = with_cart(&place);
    accepted(
        &place,
        &ada,
        &[
            "propose",
            "invariant",
            "an-order-has-one-total",
            "Each order has one total.",
            "--context",
            "checkout",
        ],
    );
    let reason = stopped_edit(&place, &folder, file, "x");
    let rule = reason.find("Each order has one total.").unwrap();
    let term = reason.find(CART).unwrap();
    assert!(rule < term, "{reason}");
    assert!(reason.contains("Make the edit again"), "{reason}");
}

#[test]
fn terms_of_a_context_with_a_term_alone() {
    let place = Place::new();
    let (_, folder, file) = with_cart(&place);
    let reason = stopped_edit(&place, &folder, file, "x");
    assert!(reason.contains("cart"), "{reason}");
    assert!(reason.contains(CART), "{reason}");
    assert!(!reason.contains("basket"), "{reason}");
    let held: Vec<String> = std::fs::read_dir(record(&place, "s-1"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(held.iter().any(|name| name == "checkout"), "{held:?}");
}

#[test]
fn terms_of_a_context_and_an_old_word_of_one() {
    let place = Place::new();
    let (_, folder, file) = with_cart(&place);
    let event = json!({
        "session_id": "s-1",
        "transcript_path": "/dev/null",
        "cwd": path_arg(&folder),
        "hook_event_name": "PreToolUse",
        "tool_name": "Write",
        "tool_input": {
            "file_path": path_arg(&folder.join(file)),
            "content": "the basket\n",
        },
    });
    let reason = reason(&answer(&hook(&place, "pre-tool-use", &event)));
    let old = reason
        .find("\"basket\" is replaced by cart in the context checkout")
        .unwrap_or_else(|| panic!("{reason}"));
    let rules = reason.find("This is the first edit").unwrap();
    assert!(old < rules, "{reason}");
    assert!(reason[rules..].contains(CART), "{reason}");
}
