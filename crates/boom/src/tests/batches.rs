//! A person accepts a batch with one touch of the key: a narrative with
//! the proposed versions it includes, a revision with its cause, and each
//! batch that waits, listed by `boom accept --waiting`; and each batch
//! that a person's accept or reject closed, as the judge gives it.

use super::support;

use serde_json::Value;
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const OTHER: &str = "change-records";
const STATUS: &str = "status-read-from-events";
const MONEY: &str = "money-has-currency";
const CAUSE: &str = "names-no-plan";
const AMOUNTS: &str = "amounts-in-cents";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The versions the log's last entry accepts, each `<name>@<version>`:
/// an accept of one names it, an accept of several each in `versions`.
fn last_accepted(place: &Place) -> Vec<String> {
    let signed = place.last_signed();
    match signed["versions"].as_array() {
        Some(versions) => versions
            .iter()
            .map(|named| {
                format!(
                    "{}@{}",
                    named["name"].as_str().unwrap(),
                    named["version"].as_str().unwrap()
                )
            })
            .collect(),
        None => vec![format!(
            "{}@{}",
            signed["name"].as_str().unwrap(),
            signed["version"].as_str().unwrap()
        )],
    }
}

/// The versions an answer lists under `accepted`, each
/// `<name>@<version>`.
fn listed(answer: &Value) -> Vec<String> {
    answer["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|named| {
            format!(
                "{}@{}",
                named["claim"].as_str().unwrap(),
                named["version"].as_str().unwrap()
            )
        })
        .collect()
}

/// A store with ada, `status-read-from-events` proposed and
/// `money-has-currency` accepted, giving ada's key and the two versions.
fn status_and_money(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let status = place.proposed(STATUS, "A record never holds its status.");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    (ada, status, money)
}

/// The narrative `name`, including each of `includes`, giving its
/// version.
fn narrative(place: &Place, name: &str, includes: &[&str]) -> String {
    let mut extra = Vec::new();
    for include in includes {
        extra.extend(["--includes", include]);
    }
    version(&place.narrative(name, "Boom, end to end", NARRATIVE, &extra))
}

/// A new version of the invariant `name` that amends `base` and names the
/// cause `cause`, giving its version.
fn revised(place: &Place, name: &str, words: &str, base: &str, cause: &str) -> String {
    version(&place.json(&[
        "propose",
        "invariant",
        name,
        words,
        "--amends",
        base,
        "--cause",
        cause,
        "--provenance",
        "run-2",
    ]))
}

// The accept of a narrative takes the claims that it includes.

#[test]
fn a_narrative_and_its_proposed_claim() {
    let place = Place::new();
    let (ada, status, money) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS, MONEY]);
    let before = place.keys.signatures();
    let answer = place.json(&["accept", &format!("{NAME}@{story}"), "--key", &ada]);
    assert_eq!(
        place.keys.signatures(),
        before + 1,
        "the key signs one time"
    );
    let both = vec![format!("{NAME}@{story}"), format!("{STATUS}@{status}")];
    assert_eq!(last_accepted(&place), both);
    assert_eq!(listed(&answer), both);
    assert_eq!(place.status(STATUS, &status), "accepted");
    assert_eq!(place.status(NAME, &story), "accepted");
    assert_eq!(place.status(MONEY, &money), "accepted");
}

#[test]
fn a_narrative_that_includes_a_rejected_version() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS, MONEY]);
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Too narrow.",
        "--key",
        &ada,
    ]);
    let before = place.keys.signatures();
    place.refused(
        &["accept", &format!("{NAME}@{story}"), "--key", &ada],
        &format!("{STATUS}@{status} is rejected"),
    );
    assert_eq!(place.keys.signatures(), before, "the key signs nothing");
}

#[test]
fn a_narrative_that_includes_a_superseded_draft() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS]);
    place.amended(STATUS, "No record holds its status.", &status);
    place.refused(
        &["accept", &format!("{NAME}@{story}"), "--key", &ada],
        &format!("{STATUS}@{status} is superseded"),
    );
}

#[test]
fn two_narratives_that_include_one_claim() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS]);
    let other = narrative(&place, OTHER, &[STATUS]);
    place.json(&[
        "accept",
        &format!("{NAME}@{story}"),
        &format!("{OTHER}@{other}"),
        "--key",
        &ada,
    ]);
    assert_eq!(
        last_accepted(&place),
        [
            format!("{NAME}@{story}"),
            format!("{STATUS}@{status}"),
            format!("{OTHER}@{other}"),
        ]
    );
}

#[test]
fn a_narrative_accepted_again() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS, MONEY]);
    let target = format!("{NAME}@{story}");
    place.json(&["accept", &target, "--key", &ada]);
    let log = place.log();
    let before = place.keys.signatures();
    let answer = place.json(&["accept", &target, "--key", &ada]);
    assert_eq!(
        listed(&answer),
        [target.clone(), format!("{STATUS}@{status}")]
    );
    assert_eq!(place.keys.signatures(), before, "the key signs nothing");
    assert_eq!(place.log(), log);
}

// The accept of a cause takes its revision.

/// A store with `money-has-currency` and `status-read-from-events`
/// accepted, the cause `names-no-plan` proposed, and a new version of each
/// of the two that names it: ada's key, the cause, and the two new
/// versions.
fn a_revision(place: &Place) -> (String, String, String, String) {
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let status = place.proposed(STATUS, "A record never holds its status.");
    place.json(&[
        "accept",
        &format!("{MONEY}@{money}"),
        &format!("{STATUS}@{status}"),
        "--key",
        &ada,
    ]);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    let money = revised(
        place,
        MONEY,
        "Each amount names its currency.",
        &money,
        CAUSE,
    );
    let status = revised(place, STATUS, "No record holds its status.", &status, CAUSE);
    (ada, cause, money, status)
}

#[test]
fn a_cause_and_its_two_versions() {
    let place = Place::new();
    let (ada, cause, money, status) = a_revision(&place);
    let before = place.keys.signatures();
    let answer = place.json(&[
        "accept",
        "--cause",
        &format!("{CAUSE}@{cause}"),
        "--key",
        &ada,
    ]);
    assert_eq!(
        place.keys.signatures(),
        before + 1,
        "the key signs one time"
    );
    let all = vec![
        format!("{CAUSE}@{cause}"),
        format!("{MONEY}@{money}"),
        format!("{STATUS}@{status}"),
    ];
    assert_eq!(last_accepted(&place), all);
    assert_eq!(listed(&answer), all);
    assert_eq!(place.status(MONEY, &money), "accepted");
    assert_eq!(place.status(STATUS, &status), "accepted");
    assert_eq!(place.status(CAUSE, &cause), "accepted");
}

#[test]
fn a_superseded_draft_is_left_out() {
    let place = Place::new();
    let (ada, cause, money, status) = a_revision(&place);
    let newer = revised(
        &place,
        MONEY,
        "Each amount names one currency.",
        &money,
        CAUSE,
    );
    place.json(&[
        "accept",
        "--cause",
        &format!("{CAUSE}@{cause}"),
        "--key",
        &ada,
    ]);
    assert_eq!(
        last_accepted(&place),
        [
            format!("{CAUSE}@{cause}"),
            format!("{STATUS}@{status}"),
            format!("{MONEY}@{newer}"),
        ]
    );
    assert_eq!(place.status(MONEY, &money), "superseded");
}

#[test]
fn a_cause_that_no_version_names() {
    let place = Place::new();
    let (ada, _, money) = status_and_money(&place);
    place.refused(
        &[
            "accept",
            "--cause",
            &format!("{MONEY}@{money}"),
            "--key",
            &ada,
        ],
        &format!("no version names {MONEY}@{money} as its cause"),
    );
}

// An accept lists what it takes.

#[test]
fn the_list_before_the_key() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS]);
    place.json(&["accept", &format!("{NAME}@{story}"), "--key", &ada]);
    let told = place.keys.told();
    assert!(
        told.ends_with(&format!(
            "This accept takes 2 versions in one entry:\n  narrative {NAME}@{story}\n  invariant {STATUS}@{status}\n"
        )),
        "{told}"
    );
}

// boom accept --waiting.

/// A narrative with one proposed claim, a cause with one version that
/// names it, and one other proposed claim: ada's key, and each of the
/// five versions, `<name>@<version>`, in the order of their batches.
fn three_batches(place: &Place) -> (String, [String; 5]) {
    let ada = place.made();
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = narrative(place, NAME, &[STATUS]);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &ada);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    let money = revised(
        place,
        MONEY,
        "Each amount names its currency.",
        &money,
        CAUSE,
    );
    let amounts = place.proposed(AMOUNTS, "Amounts are kept in cents.");
    (
        ada,
        [
            format!("{NAME}@{story}"),
            format!("{STATUS}@{status}"),
            format!("{CAUSE}@{cause}"),
            format!("{MONEY}@{money}"),
            format!("{AMOUNTS}@{amounts}"),
        ],
    )
}

/// The batches `boom accept --waiting --json` gives, each as its shape,
/// its head and the versions it takes.
fn batches(place: &Place) -> Vec<(String, String, Vec<String>)> {
    place.json(&["accept", "--waiting"])["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| {
            (
                batch["shape"].as_str().unwrap().to_owned(),
                format!(
                    "{}@{}",
                    batch["claim"].as_str().unwrap(),
                    batch["version"].as_str().unwrap()
                ),
                batch["versions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|named| {
                        format!(
                            "{}@{}",
                            named["claim"].as_str().unwrap(),
                            named["version"].as_str().unwrap()
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn the_three_shapes() {
    let place = Place::new();
    let (_, [story, status, cause, money, amounts]) = three_batches(&place);
    assert_eq!(
        batches(&place),
        [
            ("narrative".to_owned(), story.clone(), vec![story, status]),
            ("revision".to_owned(), cause.clone(), vec![cause, money]),
            ("ruling".to_owned(), amounts.clone(), vec![amounts]),
        ]
    );
}

#[test]
fn a_version_that_a_narrative_includes_is_no_ruling() {
    let place = Place::new();
    place.made();
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = narrative(&place, NAME, &[STATUS]);
    let shapes = batches(&place);
    assert_eq!(shapes.len(), 1, "{shapes:?}");
    assert_eq!(shapes[0].1, format!("{NAME}@{story}"));
    assert_eq!(shapes[0].2[1], format!("{STATUS}@{status}"));
}

#[test]
fn the_batches_listed() {
    let place = Place::new();
    let (_, [story, _, cause, _, amounts]) = three_batches(&place);
    let log = place.log();
    let answer = place.json(&["accept", "--waiting"]);
    let commands: Vec<&str> = answer["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| batch["command"].as_str().unwrap())
        .collect();
    assert_eq!(
        commands,
        [
            format!("boom accept {story} --key <key>"),
            format!("boom accept --cause {cause} --key <key>"),
            format!("boom accept {amounts} --key <key>"),
        ]
    );
    assert_eq!(answer["versions"], 5);
    // Every batch in one command: the heads, then each cause.
    let every = format!("boom accept {story} {amounts} --cause {cause} --key <key>");
    assert_eq!(answer["command"], every.as_str());
    assert_eq!(place.log(), log);
    let words = place.run(&["accept", "--waiting"]);
    assert_eq!(words.code, 0, "{words:?}");
    assert!(
        words.stdout.starts_with(&format!(
            "3 batches wait on a person, 5 versions.\nEach one that Boom does not refuse, in one sign: {every}\n"
        )),
        "{}",
        words.stdout
    );
}

/// A batch's JSON is the one form that `boom accept --waiting --json`
/// gives: the command adds its `command` to [`boom::batch::Batch::json`],
/// and nothing else.
#[test]
fn a_batchs_json_is_its_form_and_its_command() {
    let place = Place::new();
    let (ada, _) = three_batches(&place);
    place.settings_key(&ada);
    let answer = place.json(&["accept", "--waiting"]);
    let listed = answer["batches"].as_array().unwrap();
    let waiting = place
        .opened()
        .read(|conn| boom::batch::waiting(conn, Some("ada")))
        .unwrap();
    assert_eq!(waiting.batches.len(), listed.len());
    for (batch, given) in waiting.batches.iter().zip(listed) {
        let mut json = batch.json();
        assert!(json.get("command").is_none(), "{json}");
        json["command"] = given["command"].clone();
        assert_eq!(&json, given);
    }
}

#[test]
fn the_open_notes_of_a_batch_listed() {
    let place = Place::new();
    place.made_by("chuck");
    let story = narrative(&place, NAME, &[]);
    let name = place.noted(&format!("{NAME}@{story}"), 2, "Say which claims.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let log = place.log();
    let answer = place.json(&["accept", "--waiting"]);
    assert_eq!(answer["format"], "boom-waiting/1");
    let batch = &answer["batches"][0];
    assert_eq!(batch["shape"], "narrative", "{answer}");
    let state = place.opened().state().unwrap();
    let judged = boom::notes::Shown::of(&state, &state.notes[&name]).json();
    assert_eq!(batch["notes"], serde_json::json!([judged]));
    assert_eq!(place.log(), log);
}

#[test]
fn nothing_waits() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["accept", "--waiting"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout, "Nothing waits on a person.\n");
    assert_eq!(
        place.json(&["accept", "--waiting"])["batches"],
        serde_json::json!([])
    );
}

#[test]
fn each_batch_in_one_sign() {
    let place = Place::new();
    let (ada, five) = three_batches(&place);
    let before = place.keys.signatures();
    let answer = place.json(&["accept", "--waiting", "--key", &ada]);
    assert_eq!(
        place.keys.signatures(),
        before + 1,
        "the key signs one time"
    );
    let mut accepted = last_accepted(&place);
    accepted.sort();
    let mut all = five.to_vec();
    all.sort();
    assert_eq!(accepted, all);
    assert_eq!(listed(&answer).len(), 5);
    assert!(batches(&place).is_empty());
}

#[test]
fn a_refused_batch_is_left_out() {
    let place = Place::new();
    let (ada, status, _) = status_and_money(&place);
    let story = narrative(&place, NAME, &[STATUS]);
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Too narrow.",
        "--key",
        &ada,
    ]);
    let amounts = place.proposed(AMOUNTS, "Amounts are kept in cents.");
    let answer = place.json(&["accept", "--waiting", "--key", &ada]);
    assert_eq!(last_accepted(&place), [format!("{AMOUNTS}@{amounts}")]);
    assert_eq!(place.status(NAME, &story), "proposed");
    let left = &answer["left_out"][0];
    assert_eq!(left["claim"], NAME);
    assert_eq!(left["closed"][0]["claim"], STATUS);
    assert_eq!(left["closed"][0]["status"], "rejected");
}

/// Runs `command`, a command that `boom accept --waiting` gives, with
/// `key` for `<key>`, asserting it answers, and gives its answer.
fn run_given(place: &Place, command: &str, key: &str) -> Value {
    let args: Vec<&str> = command
        .strip_prefix("boom ")
        .unwrap()
        .split(' ')
        .map(|arg| if arg == "<key>" { key } else { arg })
        .collect();
    place.json(&args)
}

/// A store with `money-has-currency` accepted at its first version, and
/// two new versions that each amend it: ada's key, and the three
/// versions in the order proposed.
fn two_drafts(place: &Place) -> (String, String, String, String) {
    let ada = place.made();
    let first = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &first, &ada);
    let one = place.amended(MONEY, "Each amount names its currency.", &first);
    let two = place.amended(MONEY, "Each amount names one currency.", &first);
    (ada, first, one, two)
}

#[test]
fn a_batch_the_judge_refuses_gets_no_command() {
    let place = Place::new();
    let (ada, first, one, two) = two_drafts(&place);
    place.accepted(MONEY, &two, &ada);
    let amounts = format!(
        "{AMOUNTS}@{}",
        place.proposed(AMOUNTS, "Amounts are kept in cents.")
    );
    let why = format!(
        "{MONEY}@{two} is accepted, and {MONEY}@{one} builds on {MONEY}@{first}: propose its words again amending {two}"
    );
    let answer = place.json(&["accept", "--waiting"]);
    let refused = &answer["batches"][0];
    assert_eq!(refused["version"], one.as_str());
    assert_eq!(refused["command"], Value::Null);
    assert_eq!(refused["refused"], why.as_str());
    assert_eq!(answer["batches"][1]["refused"], Value::Null);
    assert_eq!(
        answer["command"],
        format!("boom accept {amounts} --key <key>").as_str()
    );
    assert_eq!(answer["versions"], 1);
    let words = place.run(&["accept", "--waiting"]);
    assert!(
        words.stdout.contains(&format!("  refused: {why}\n")),
        "{}",
        words.stdout
    );
    // The accept of every batch takes each one that Boom does not refuse.
    let accepted = place.json(&["accept", "--waiting", "--key", &ada]);
    assert_eq!(last_accepted(&place), [amounts]);
    assert_eq!(accepted["left_out"][0]["version"], one.as_str());
    assert_eq!(accepted["left_out"][0]["refused"], why.as_str());
    assert_eq!(place.status(MONEY, &one), "proposed");
}

#[test]
fn the_command_for_every_batch_takes_one_version_of_a_claim() {
    let place = Place::new();
    let (ada, _, one, two) = two_drafts(&place);
    let answer = place.json(&["accept", "--waiting"]);
    let every = answer["command"].as_str().unwrap();
    assert_eq!(every, format!("boom accept {MONEY}@{one} --key <key>"));
    // Each draft alone is one that Boom takes.
    assert_eq!(
        answer["batches"][1]["command"],
        format!("boom accept {MONEY}@{two} --key <key>").as_str()
    );
    let left = &answer["left_out"][0];
    assert_eq!(left["version"], two.as_str());
    assert_eq!(
        left["refused"],
        format!("an accept names each claim one time: it names two versions of {MONEY}").as_str()
    );
    run_given(&place, every, &ada);
    assert_eq!(last_accepted(&place), [format!("{MONEY}@{one}")]);
}

#[test]
fn an_accept_that_names_a_cause_accepted_already() {
    let place = Place::new();
    let (ada, cause, money, status) = a_revision(&place);
    place.accepted(CAUSE, &cause, &ada);
    let answer = place.json(&[
        "accept",
        "--cause",
        &format!("{CAUSE}@{cause}"),
        "--key",
        &ada,
    ]);
    assert_eq!(
        last_accepted(&place),
        [format!("{MONEY}@{money}"), format!("{STATUS}@{status}")]
    );
    assert_eq!(
        listed(&answer),
        [
            format!("{MONEY}@{money}"),
            format!("{STATUS}@{status}"),
            format!("{CAUSE}@{cause}"),
        ]
    );
    assert!(answer["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .all(|named| named["status"] == "accepted"));
}

/// The accept of a cause takes only the proposed versions that name it,
/// so a claim whose accepted version and new draft both name the cause
/// is named once, and its accepted version stays as it was. It takes
/// what `boom accept --waiting` gives as the cause's batch.
#[test]
fn an_accepted_version_that_names_the_cause_is_left_as_it_is() {
    let place = Place::new();
    let ada = place.made();
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    let first = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--cause",
        CAUSE,
        "--provenance",
        "run-1",
    ]));
    let target = format!("{CAUSE}@{cause}");
    place.json(&["accept", "--cause", &target, "--key", &ada]);
    assert_eq!(place.status(MONEY, &first), "accepted");
    let draft = revised(
        &place,
        MONEY,
        "Each amount names its currency.",
        &first,
        CAUSE,
    );
    let drafted = format!("{MONEY}@{draft}");
    assert_eq!(
        batches(&place),
        [("revision".to_owned(), target.clone(), vec![drafted.clone()])]
    );
    let log = place.log();
    let answer = place.json(&["accept", "--cause", &target, "--key", &ada]);
    assert_eq!(last_accepted(&place), std::slice::from_ref(&drafted));
    assert_eq!(place.log().len(), log.len() + 1, "one entry");
    assert_eq!(listed(&answer), [drafted, target]);
    assert_eq!(place.status(MONEY, &draft), "accepted");
    assert!(batches(&place).is_empty());
}

#[test]
fn a_revision_names_each_accepted_version_of_its_cause() {
    let place = Place::new();
    let (ada, cause, money, status) = a_revision(&place);
    place.accepted(CAUSE, &cause, &ada);
    place.accepted(MONEY, &money, &ada);
    // The accepted version is of a claim with no version that waits.
    let waiting = place.json(&["accept", "--waiting"]);
    let batch = &waiting["batches"][0];
    assert_eq!(
        batch["counts"],
        "1 new version names its cause · 1 already accepted"
    );
    let targets = |list: &str| -> Vec<String> {
        batch[list]
            .as_array()
            .unwrap()
            .iter()
            .map(|named| {
                format!(
                    "{}@{}",
                    named["claim"].as_str().unwrap(),
                    named["version"].as_str().unwrap()
                )
            })
            .collect()
    };
    assert_eq!(targets("versions"), [format!("{STATUS}@{status}")]);
    assert_eq!(
        targets("accepted"),
        [format!("{CAUSE}@{cause}"), format!("{MONEY}@{money}")]
    );
    // Neither the command nor what the key signs names an accepted
    // version but the cause.
    assert_eq!(batch["refused"], Value::Null);
    let command = batch["command"].as_str().unwrap();
    assert_eq!(
        command,
        format!("boom accept --cause {CAUSE}@{cause} --key <key>")
    );
    run_given(&place, command, &ada);
    assert_eq!(last_accepted(&place), [format!("{STATUS}@{status}")]);
}

#[test]
fn a_version_that_two_batches_take_is_accepted_once() {
    let place = Place::new();
    let ada = place.made();
    let first = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &first, &ada);
    let cause = format!(
        "{CAUSE}@{}",
        place.proposed(CAUSE, "A claim names no plan.")
    );
    let money = format!(
        "{MONEY}@{}",
        revised(
            &place,
            MONEY,
            "Each amount names its currency.",
            &first,
            CAUSE
        )
    );
    let story = format!("{NAME}@{}", narrative(&place, NAME, &[&money]));
    let answer = place.json(&["accept", "--waiting"]);
    assert_eq!(answer["versions"], 3);
    let every = answer["command"].as_str().unwrap();
    assert_eq!(
        every,
        format!("boom accept {story} --cause {cause} --key <key>")
    );
    run_given(&place, every, &ada);
    assert_eq!(last_accepted(&place), [story, money, cause]);
}

// A person's key in Boom's settings, and one accept of several batches.

/// Writes Boom's settings of the place, `<config>/boom/config.toml`.
fn settings(place: &Place, text: &str) {
    let folder = place.env.xdg_config_home.as_ref().unwrap().join("boom");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), text).unwrap();
}

#[test]
fn an_accept_signs_with_the_key_of_the_settings() {
    let place = Place::new();
    let (ada, [story, status, cause, _, amounts]) = three_batches(&place);
    settings(
        &place,
        &format!("key = {{ path = \"{ada}\", askpass = \"/opt/askpass-of-the-test\" }}\n"),
    );
    // The batches give their commands with no --key.
    let answer = place.json(&["accept", "--waiting"]);
    assert_eq!(
        answer["command"],
        format!("boom accept {story} {amounts} --cause {cause}").as_str()
    );
    assert_eq!(
        answer["batches"][0]["command"],
        format!("boom accept {story}").as_str()
    );
    let before = place.keys.signatures();
    let accepted = place.json(&["accept", &story]);
    assert_eq!(place.keys.signatures(), before + 1);
    assert_eq!(last_accepted(&place), [story.clone(), status]);
    assert_eq!(accepted["accepted"].as_array().unwrap().len(), 2);
    let asked = place.keys.asked();
    assert_eq!(
        asked.last().unwrap(),
        &boom::sign::Key {
            path: ada.clone().into(),
            askpass: Some("/opt/askpass-of-the-test".into()),
        }
    );
}

#[test]
fn a_key_named_by_key_takes_the_passphrase_program_of_its_own_settings() {
    let place = Place::new();
    let (ada, [_, _, _, _, amounts]) = three_batches(&place);
    let bo = place.registered(&ada, "bo", 2);
    settings(
        &place,
        &format!("key = {{ path = \"{ada}\", askpass = \"/opt/askpass-of-the-test\" }}\n"),
    );
    place.json(&["accept", &amounts, "--key", &bo]);
    assert_eq!(
        place.keys.asked().last().unwrap(),
        &boom::sign::Key {
            path: bo.into(),
            askpass: None
        }
    );
}

#[test]
fn an_accept_with_no_key_and_no_settings_is_refused() {
    let place = Place::new();
    let (_, [story, ..]) = three_batches(&place);
    place.refused(&["accept", &story], "or the key in Boom's settings");
}

#[test]
fn settings_that_boom_does_not_read_refuse_the_accept() {
    let place = Place::new();
    let (_, [story, ..]) = three_batches(&place);
    let log = place.log();
    settings(&place, "key = { path = \"keys/ada\" }\n");
    place.refused(
        &["accept", &story],
        "key.path is a path that is absolute or starts with ~/",
    );
    settings(
        &place,
        "key = { path = \"/keys/ada\", passphrase = \"x\" }\n",
    );
    place.refused(&["accept", &story], "are not read");
    assert_eq!(place.log(), log);
}

#[test]
fn a_path_of_the_settings_under_the_home() {
    let place = Place::new();
    settings(
        &place,
        "key = { path = \"~/.ssh/id_ecdsa_sk\", askpass = \"~/bin/askpass\" }\n",
    );
    let home = place.env.home.clone().unwrap();
    assert_eq!(
        boom::settings::key(&place.env).unwrap(),
        Some(boom::sign::Key {
            path: home.join(".ssh/id_ecdsa_sk"),
            askpass: Some(home.join("bin/askpass")),
        })
    );
    settings(&place, "# no key yet\n");
    assert_eq!(boom::settings::key(&place.env).unwrap(), None);
}

#[test]
fn one_accept_takes_two_causes_with_their_revisions() {
    let place = Place::new();
    let (ada, [_, _, cause, money, _]) = three_batches(&place);
    let words = place.proposed(OTHER, "A change record names its approval.");
    place.accepted(OTHER, &words, &ada);
    let second = place.proposed("names-no-wave", "A claim names no wave.");
    let revision = revised(
        &place,
        OTHER,
        "Each change record names its approval.",
        &words,
        "names-no-wave",
    );
    let second = format!("names-no-wave@{second}");
    let before = place.keys.signatures();
    place.json(&[
        "accept", "--cause", &cause, "--cause", &second, "--key", &ada,
    ]);
    assert_eq!(place.keys.signatures(), before + 1);
    assert_eq!(
        last_accepted(&place),
        [cause, money, second, format!("{OTHER}@{revision}")]
    );
}

// The batches that each accept or reject closed.

/// The batches that each accept or reject of the place's store closed, as
/// the judge gives them through its host, the oldest first.
fn closed(place: &Place) -> Vec<Value> {
    let text = place
        .opened()
        .read(|conn| boom_judge::host::closed(conn))
        .unwrap();
    serde_json::from_str::<Value>(&text)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

/// Each closed batch as its shape, its head and the number of its act.
fn closed_shapes(place: &Place) -> Vec<(String, String, u64)> {
    closed(place)
        .iter()
        .map(|batch| {
            (
                batch["shape"].as_str().unwrap().to_owned(),
                format!(
                    "{}@{}",
                    batch["claim"].as_str().unwrap(),
                    batch["version"].as_str().unwrap()
                ),
                batch["number"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// The number of the log's last entry.
fn last_number(place: &Place) -> u64 {
    place.log().pop().unwrap()["number"].as_u64().unwrap()
}

#[test]
fn a_narrative_accepted_with_its_claims() {
    let place = Place::new();
    let ada = place.made();
    place.proposed(STATUS, "A record never holds its status.");
    place.proposed(AMOUNTS, "Amounts are kept in cents.");
    let story = format!("{NAME}@{}", narrative(&place, NAME, &[STATUS, AMOUNTS]));
    place.json(&["accept", &story, "--key", &ada]);
    assert_eq!(last_accepted(&place).len(), 3, "the accept takes three");
    assert_eq!(
        closed_shapes(&place),
        [("narrative".to_owned(), story, last_number(&place))]
    );
}

#[test]
fn a_revision_accepted_with_its_cause() {
    let place = Place::new();
    let (ada, cause, _, _) = a_revision(&place);
    let rulings = last_number(&place) - 3;
    let before = closed_shapes(&place);
    assert_eq!(
        before
            .iter()
            .map(|(shape, _, number)| (shape.as_str(), *number))
            .collect::<Vec<_>>(),
        [("ruling", rulings), ("ruling", rulings)],
        "the accept of the two first versions closes two rulings"
    );
    let cause = format!("{CAUSE}@{cause}");
    place.json(&["accept", "--cause", &cause, "--key", &ada]);
    assert_eq!(last_accepted(&place).len(), 3, "the accept takes three");
    let after = closed_shapes(&place);
    assert_eq!(after[..2], before[..]);
    assert_eq!(
        after[2..],
        [("revision".to_owned(), cause, last_number(&place))]
    );
}

#[test]
fn two_rulings_rejected_in_one_entry() {
    let place = Place::new();
    let ada = place.made();
    let status = format!(
        "{STATUS}@{}",
        place.proposed(STATUS, "A record never holds its status.")
    );
    let amounts = format!(
        "{AMOUNTS}@{}",
        place.proposed(AMOUNTS, "Amounts are kept in cents.")
    );
    // Named in the other order: the batches come in the order proposed.
    place.json(&[
        "reject",
        &amounts,
        &status,
        "--reason",
        "Too narrow.",
        "--key",
        &ada,
    ]);
    let number = last_number(&place);
    assert_eq!(
        closed_shapes(&place),
        [
            ("ruling".to_owned(), status, number),
            ("ruling".to_owned(), amounts, number),
        ]
    );
}

#[test]
fn acts_that_close_no_batch() {
    let place = Place::new();
    place.made();
    // An author's withdrawal.
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.json(&[
        "withdraw",
        &format!("{MONEY}@{money}"),
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(place.status(MONEY, &money), "withdrawn");
    // A newer draft that supersedes a draft.
    let status = place.proposed(STATUS, "A record never holds its status.");
    let newer = place.amended(STATUS, "No record holds its status.", &status);
    assert_eq!(place.status(STATUS, &status), "superseded");
    // An accept by bo, whose key the store does not register, appended by
    // hand as the example `refused` appends it.
    let bo = place.key("bo", 2);
    place.append_by_hand(
        &support::accept_entry("bo", STATUS, &newer),
        Some(std::path::Path::new(&bo)),
    );
    assert_eq!(
        place.status(STATUS, &newer),
        "proposed",
        "bo's accept counts for nothing"
    );
    assert_eq!(closed(&place), Vec::<Value>::new());
}

#[test]
fn a_rejected_ruling_as_json() {
    let place = Place::new();
    let ada = place.made();
    let amounts = place.proposed(AMOUNTS, "Amounts are kept in cents.");
    place.json(&[
        "reject",
        &format!("{AMOUNTS}@{amounts}"),
        "--reason",
        "Too narrow.",
        "--key",
        &ada,
    ]);
    let signed = place.last_signed();
    assert_eq!(
        closed(&place),
        [serde_json::json!({
            "shape": "ruling",
            "claim": AMOUNTS,
            "version": amounts,
            "kind": "invariant",
            "correlation": null,
            "title": "Amounts are kept in cents.",
            "act": "rejected",
            "number": last_number(&place),
            "person": "ada",
            "at": signed["at"],
            "reason": "Too narrow.",
        })]
    );
}

#[test]
fn an_accepted_ruling_as_json() {
    let place = Place::new();
    let ada = place.made();
    let amounts = place.proposed(AMOUNTS, "Amounts are kept in cents.");
    place.accepted(AMOUNTS, &amounts, &ada);
    let signed = place.last_signed();
    let batch = &closed(&place)[0];
    assert_eq!(batch["act"], "accepted");
    assert_eq!(batch["number"], last_number(&place));
    assert_eq!(batch["person"], "ada");
    assert_eq!(batch["at"], signed["at"]);
    assert_eq!(batch["reason"], Value::Null);
    assert_eq!(batch["shape"], "ruling");
    assert_eq!(batch["claim"], AMOUNTS);
}
