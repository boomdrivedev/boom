//! An intent of a drive: a record of boom's own, apart from the claims,
//! with its words in versions, and each act of a person or an agent on it
//! (boom-keeps-each-intent; an-intent-is-a-record-of-booms-own;
//! an-intent-is-proposed-in-progress-done-or-canceled).
//!
//! An intent's state is `proposed`, `in_progress`, `done` or `canceled`,
//! or `rejected` or `split` where a person's answer ends it. A version's
//! status is `proposed`, while it waits on a person's answer, `accepted`,
//! a person's own version or an accept, `rejected`, by a reject or a
//! split, or `superseded`, where a newer version amended it while it
//! waited (a-person-accepts-rejects-or-splits-an-intents-version). Only a
//! person's act moves an intent; an agent proposes a version, which
//! waits.

use serde::Serialize;

use crate::claim;
use crate::db::Db;
use crate::entry::{Act, Actor, Entry, IntentAnswer, IntentVersion, Named};
use crate::judge::{State, Status, Verdict};
use crate::Failure;

/// The state of an intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentState {
    /// Its first version waits on a person's answer.
    Proposed,
    /// A person's own version or accept made it the drive's work.
    InProgress,
    /// A person marked it done.
    Done,
    /// A person canceled it.
    Canceled,
    /// A person rejected its only versions.
    Rejected,
    /// A person split it into two intents (a-split-intent-reads-split).
    Split,
}

impl IntentState {
    /// Every state, in the order of an intent's life.
    pub const ALL: [IntentState; 6] = [
        IntentState::Proposed,
        IntentState::InProgress,
        IntentState::Done,
        IntentState::Canceled,
        IntentState::Rejected,
        IntentState::Split,
    ];

    /// The state as an answer and a table name it.
    pub fn as_str(self) -> &'static str {
        match self {
            IntentState::Proposed => "proposed",
            IntentState::InProgress => "in_progress",
            IntentState::Done => "done",
            IntentState::Canceled => "canceled",
            IntentState::Rejected => "rejected",
            IntentState::Split => "split",
        }
    }

    /// The state that `name` names, where it names one.
    pub fn from_name(name: &str) -> Option<IntentState> {
        IntentState::ALL
            .into_iter()
            .find(|state| state.as_str() == name)
    }

    /// The state in the words of a command's text: `in progress` for
    /// `in_progress`.
    pub fn words(self) -> &'static str {
        match self {
            IntentState::InProgress => "in progress",
            other => other.as_str(),
        }
    }
}

/// A version of an intent and what the log says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The version as proposed.
    pub intent: IntentVersion,
    /// Who proposed it: for a split's intent, the person who split.
    pub proposer: Actor,
    /// The entry that proposed it.
    pub proposed_in: u64,
    /// Its status: `proposed`, `accepted`, `rejected` or `superseded`.
    pub status: Status,
    /// The answer that a person gave it, where one did.
    pub answer: Option<IntentAnswer>,
    /// The person who answered it.
    pub answered_by: Option<String>,
    /// The entry of the answer.
    pub answered_in: Option<u64>,
}

/// A person's mark done, reopen or cancel that last moved an intent: its
/// act, the person, the version it named and its entry, which a repeat of
/// it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// `intent_marked_done`, `intent_reopened` or `intent_canceled`.
    pub act: String,
    /// The person whose act it is.
    pub person: String,
    /// The version it named.
    pub version: String,
    /// Its entry.
    pub seq: u64,
}

/// An intent: its name, its state, its words, the entries of its first
/// version and of its last change of state, and its versions in the
/// order proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    /// Its name, its own for life.
    pub name: String,
    /// Its state.
    pub state: IntentState,
    /// Its words: its newest version that is accepted, where one is.
    pub words: Option<String>,
    /// The entry of its first version.
    pub first_in: u64,
    /// The entry of its last change of state.
    pub changed_in: u64,
    /// Its versions, in the order proposed.
    pub versions: Vec<Held>,
    /// The mark done, reopen or cancel that last moved it, where one did.
    pub last: Option<Moved>,
}

impl Intent {
    /// Its version `version`, where it holds one.
    pub fn version(&self, version: &str) -> Option<&Held> {
        self.versions
            .iter()
            .find(|held| held.intent.version == version)
    }

    fn version_mut(&mut self, version: &str) -> Option<&mut Held> {
        self.versions
            .iter_mut()
            .find(|held| held.intent.version == version)
    }

    /// Its head: its newest version, by entry, that is accepted or
    /// proposed, which a new version amends.
    pub fn head(&self) -> Option<&Held> {
        self.versions
            .iter()
            .filter(|held| matches!(held.status, Status::Accepted | Status::Proposed))
            .max_by_key(|held| held.proposed_in)
    }

    /// The person whose act last changed its state: a mark done, a reopen
    /// or a cancel, an answer, or a version of their own; none where an
    /// agent's first version did.
    pub fn changed_by(&self) -> Option<&str> {
        if let Some(last) = &self.last {
            if last.seq == self.changed_in {
                return Some(&last.person);
            }
        }
        self.versions.iter().find_map(|held| {
            if held.answered_in == Some(self.changed_in) {
                held.answered_by.as_deref()
            } else if held.proposed_in == self.changed_in {
                person_of(&held.proposer)
            } else {
                None
            }
        })
    }

    /// The version that waits on a person's answer, where one does: at
    /// most one, since a new version supersedes the one it amends.
    pub fn waiting(&self) -> Option<&Held> {
        self.versions
            .iter()
            .find(|held| held.status == Status::Proposed)
    }
}

/// What a version of an intent is the fingerprint of, in this order:
/// its name, its base, its subject, its body and, where present, the
/// version it was split from.
#[derive(Serialize)]
struct Content<'a> {
    name: &'a str,
    base: Option<&'a str>,
    subject: &'a str,
    body: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    split_from: Option<&'a Named>,
}

/// The version that a version of an intent's content gives: the first
/// 12 hexadecimal characters of the SHA-256 of the JSON of its name, base,
/// subject, body's fingerprint and, where present, the version it was
/// split from.
pub fn fingerprint(intent: &IntentVersion) -> String {
    let content = serde_json::to_string(&Content {
        name: &intent.name,
        base: intent.base.as_deref(),
        subject: &intent.subject,
        body: intent.body.as_deref(),
        split_from: intent.split_from.as_ref(),
    })
    .expect("an intent's content is JSON");
    crate::sha256_hex(content.as_bytes())[..12].to_owned()
}

/// A version of the intent `name`, with its version computed from its
/// content.
pub fn version(
    name: &str,
    base: Option<String>,
    subject: &str,
    body: Option<String>,
    split_from: Option<Named>,
) -> IntentVersion {
    let mut intent = IntentVersion {
        name: name.to_owned(),
        version: String::new(),
        base,
        subject: subject.to_owned(),
        body,
        split_from,
    };
    intent.version = fingerprint(&intent);
    intent
}

/// An intent's name: kebab case, as a claim's name is.
pub fn check_name(name: &str) -> Result<(), String> {
    claim::check_name(name).map_err(|_| {
        format!(
            "an intent's name is kebab case, lowercase letters and digits in words joined by single hyphens: {name:?} is not"
        )
    })
}

/// The most words of a subject that a name made from it takes.
const NAME_WORDS: usize = 8;

/// The most characters of a name made from a subject, but for the number
/// that tells it from another intent's.
const NAME_LENGTH: usize = 60;

/// The name that `subject` gives an intent: its first words, eight at most
/// and 60 characters at most, in kebab case. An apostrophe goes, and each
/// other character that a name does not hold ends a word. `intent` where
/// the subject has no word that a name holds.
fn name_from(subject: &str) -> String {
    let words = subject.to_lowercase().replace(['\'', '\u{2019}'], "");
    let words = words
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty());
    let mut name = String::new();
    for word in words.take(NAME_WORDS) {
        if name.is_empty() {
            name.extend(word.chars().take(NAME_LENGTH));
        } else if name.len() + 1 + word.len() > NAME_LENGTH {
            break;
        } else {
            name.push('-');
            name.push_str(word);
        }
    }
    if name.is_empty() {
        "intent".to_owned()
    } else {
        name
    }
}

/// A name for a new intent of `subject` that no intent of the tables on
/// `db` holds, whatever its state: the one that [`name_from`] gives, else
/// the same with the first number from 2 that is free, `<name>-2`.
pub fn free_name(db: &dyn Db, subject: &str) -> Result<String, Failure> {
    let made = name_from(subject);
    let mut name = made.clone();
    let mut number = 1_u64;
    while db
        .row(
            "SELECT name FROM intents WHERE name = ?",
            &crate::binds![&name],
        )?
        .is_some()
    {
        number += 1;
        name = format!("{made}-{number}");
    }
    Ok(name)
}

/// `subject` with one space between its words and no capitals, by which two
/// subjects are the same words.
fn same_words(subject: &str) -> String {
    subject
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// An intent that is proposed or in progress and stands with a subject that
/// a person writes down again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// Its name.
    pub name: String,
    /// The version with that subject: its words, or the one that waits.
    pub version: String,
    /// Its state, `proposed` or `in_progress`.
    pub state: IntentState,
}

/// The first intent of the tables on `db` that is proposed or in progress
/// and whose words, or whose version that waits, have the subject
/// `subject`, spaces and case apart. The body is not read: a version of the
/// log is the same only by its name and its body too ([`fingerprint`]),
/// which tells nothing of two intents.
pub fn standing(db: &dyn Db, subject: &str) -> Result<Option<Standing>, Failure> {
    let words = same_words(subject);
    for row in db.rows(
        "SELECT intents.name, intent_versions.version, intents.state, intent_versions.subject \
         FROM intents JOIN intent_versions ON intent_versions.name = intents.name \
         WHERE intents.state IN ('proposed', 'in_progress') \
         AND (intent_versions.status = 'proposed' OR intent_versions.version = intents.words) \
         ORDER BY intents.first_in, intents.name, intent_versions.proposed_in",
        &[],
    )? {
        if same_words(&row.get::<String>(3)?) != words {
            continue;
        }
        let state: String = row.get(2)?;
        return Ok(Some(Standing {
            name: row.get(0)?,
            version: row.get(1)?,
            state: IntentState::from_name(&state).ok_or_else(|| {
                Failure::not_run(format!(
                    "a view could not be read: no intent's state {state}"
                ))
            })?,
        }));
    }
    Ok(None)
}

/// An intent's subject: one line of words, as a claim's statement is.
pub fn check_subject(subject: &str) -> Result<(), String> {
    if subject.contains(['\n', '\r']) {
        Err("an intent's subject is one line: this one holds a line break".to_owned())
    } else if subject.trim().is_empty() {
        Err("an intent's subject is one line of words: this one is empty".to_owned())
    } else {
        Ok(())
    }
}

/// Whether `text` is `length` lowercase hexadecimal characters.
fn hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// A version of an intent named by an act: its name kebab case and its
/// version 12 hexadecimal characters.
fn check_named(name: &str, version: &str) -> Result<(), String> {
    check_name(name)?;
    if !hexadecimal(version, 12) {
        return Err(format!(
            "an intent's version is 12 hexadecimal characters: {version} is not"
        ));
    }
    Ok(())
}

/// The form of a version of an intent: its name, its subject, its base,
/// its body and the version it was split from in their forms, and its
/// version the fingerprint of its content.
fn check_version(intent: &IntentVersion) -> Result<(), String> {
    check_name(&intent.name)?;
    check_subject(&intent.subject)?;
    if let Some(base) = &intent.base {
        if !hexadecimal(base, 12) {
            return Err(format!(
                "an intent's version amends a version, 12 hexadecimal characters: {base} is not"
            ));
        }
    }
    if let Some(body) = &intent.body {
        if !hexadecimal(body, 64) {
            return Err(format!(
                "an intent's body is named by its fingerprint, 64 hexadecimal characters: {body} is not"
            ));
        }
    }
    if let Some(from) = &intent.split_from {
        check_named(&from.name, &from.version)?;
    }
    let content = fingerprint(intent);
    if intent.version != content {
        return Err(format!(
            "the version {} of {} is not the fingerprint of its content, {content}",
            intent.version, intent.name
        ));
    }
    Ok(())
}

/// The form of an act on an intent, whatever the store holds: a version
/// in its form, a split of two first versions of two names, each split
/// from the version it answers, and `into` only with a split
/// (a-split-intent-reads-split).
pub fn check_form(act: &Act) -> Result<(), String> {
    match act {
        Act::IntentProposed { intent } => {
            check_version(intent)?;
            if let Some(from) = &intent.split_from {
                return Err(format!(
                    "only a split's intent names the version it was split from: {} names {}@{}",
                    intent.name, from.name, from.version
                ));
            }
            Ok(())
        }
        Act::IntentAnswered {
            name,
            version,
            answer,
            into,
            // What an accept starts changes no judgment ([`check_new`]).
            starts: _,
        } => {
            check_named(name, version)?;
            if *answer != IntentAnswer::Split {
                if !into.is_empty() {
                    return Err(format!(
                        "only a split names the intents it makes: this answer says {}",
                        answer.as_str()
                    ));
                }
                return Ok(());
            }
            if into.len() != 2 {
                return Err(format!(
                    "a split makes two intents: this one makes {}",
                    into.len()
                ));
            }
            let answered = Named {
                name: name.clone(),
                version: version.clone(),
            };
            for (at, made) in into.iter().enumerate() {
                check_version(made)?;
                if into[..at].iter().any(|before| before.name == made.name) {
                    return Err(format!(
                        "a split makes two intents of two names: it names {} twice",
                        made.name
                    ));
                }
                if let Some(base) = &made.base {
                    return Err(format!(
                        "a split's intent is a first version: {} amends {base}",
                        made.name
                    ));
                }
                if made.split_from.as_ref() != Some(&answered) {
                    return Err(format!(
                        "a split's intent names the version it was split from, {name}@{version}: {} does not",
                        made.name
                    ));
                }
            }
            Ok(())
        }
        Act::IntentMarkedDone { name, version }
        | Act::IntentReopened { name, version }
        | Act::IntentCanceled { name, version } => check_named(name, version),
        _ => Ok(()),
    }
}

/// The form of what an accept starts: a SHA-256, 64 lowercase hexadecimal
/// characters. The refusal gives no part of `starts`.
pub fn check_starts(starts: &str) -> Result<(), String> {
    if hexadecimal(starts, 64) {
        Ok(())
    } else {
        Err(
            "an accept names what it starts by its digest, 64 lowercase hexadecimal characters: starts is not"
                .to_owned(),
        )
    }
}

/// Holds `signed`, the signed part of a new entry, to the form of `starts`:
/// only an accept of an intent's version holds it, as a digest
/// ([`check_starts`]). It holds an entry where it is written, and is no
/// rule of the judge: a boom that does not know the field counts an entry of
/// the log whatever its `starts` holds, so a refusal by the judge would take
/// a new rule set (an-entry-is-judged-by-the-rules-it-was-written-under).
pub fn check_new(signed: &str) -> Result<(), String> {
    let Ok(entry) = serde_json::from_str::<serde_json::Value>(signed) else {
        return Ok(());
    };
    if entry["act"] != "intent_answered" {
        return Ok(());
    }
    let Some(starts) = entry.get("starts") else {
        return Ok(());
    };
    if entry["answer"] != IntentAnswer::Accept.as_str() {
        return Err("only an accept names what it starts: this answer is no accept".to_owned());
    }
    check_starts(starts.as_str().unwrap_or_default())
}

/// The form of the intents that a version of a claim names: each
/// `<name>@<version>` of an intent, and each intent one time
/// (everything-done-for-an-intent-names-it-by-version).
pub fn check_claim_form(intents: &[String]) -> Result<(), String> {
    let mut names: Vec<&str> = Vec::with_capacity(intents.len());
    for stored in intents {
        let named = stored
            .split_once('@')
            .filter(|(name, version)| check_named(name, version).is_ok());
        let Some((name, _)) = named else {
            return Err(format!(
                "a version names each intent by its version, <name>@<version>: {stored} is not one"
            ));
        };
        if names.contains(&name) {
            return Err(format!(
                "a version names each intent one time: it names {name} twice"
            ));
        }
        names.push(name);
    }
    Ok(())
}

/// The intents that a version of a claim names, against the log: each an
/// intent version that the log holds. The judge does not read the
/// intent's state: planning reads it
/// (an-intents-state-steers-what-planning-plans).
pub fn check_claim_intents(state: &State, intents: &[String]) -> Result<(), String> {
    for stored in intents {
        let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
        if state
            .intents
            .get(name)
            .and_then(|intent| intent.version(version))
            .is_none()
        {
            return Err(format!(
                "no intent of the log holds the version {name}@{version}"
            ));
        }
    }
    Ok(())
}

/// The words of the refusal of an act on an intent by an agent: only a
/// person answers an intent, marks it done, reopens it or cancels it.
pub fn agents_act(act: &Act) -> Option<&'static str> {
    match act {
        Act::IntentAnswered { .. } => {
            Some("only a person answers an intent: a person's act needs their signature")
        }
        Act::IntentMarkedDone { .. } | Act::IntentReopened { .. } | Act::IntentCanceled { .. } => {
            Some(
                "only a person marks an intent done, reopens it or cancels it: a person's act needs their signature",
            )
        }
        _ => None,
    }
}

/// The person whose act an entry is, or none for an agent's.
fn person_of(actor: &Actor) -> Option<&str> {
    match actor {
        Actor::Person(name) => Some(name),
        Actor::Agent { .. } => None,
    }
}

/// An act on an intent against the intents of `state`, by the rules of
/// its state: its verdict, or why it counts for nothing.
pub fn check(state: &State, entry: &Entry) -> Result<Verdict, String> {
    let person = person_of(&entry.actor).unwrap_or_default();
    match &entry.act {
        Act::IntentProposed { intent } => check_proposed(state, intent),
        Act::IntentAnswered {
            name,
            version,
            answer,
            into,
            starts: _,
        } => check_answered(state, name, version, *answer, into, person),
        Act::IntentMarkedDone { name, version }
        | Act::IntentReopened { name, version }
        | Act::IntentCanceled { name, version } => {
            check_moved(state, entry.act.name(), name, version, person)
        }
        _ => Ok(Verdict::Counts),
    }
}

/// A version of an intent: a first version of a name that no intent
/// holds, or a version that amends the intent's head, of an intent that
/// is not rejected or split. The same version again repeats it, and one
/// that the log holds with other words is refused: a version is 48 bits of
/// its content's hash, so two texts can have one.
fn check_proposed(state: &State, proposed: &IntentVersion) -> Result<Verdict, String> {
    let name = &proposed.name;
    let Some(intent) = state.intents.get(name) else {
        return match &proposed.base {
            None => Ok(Verdict::Counts),
            Some(base) => Err(format!(
                "no intent holds the name {name}: its version amends {base}, which the log does not hold"
            )),
        };
    };
    if let Some(held) = intent.version(&proposed.version) {
        if held.intent != *proposed {
            return Err(format!(
                "the log holds {name}@{} with other words, by entry {}: this proposal does not repeat it",
                proposed.version, held.proposed_in
            ));
        }
        return Ok(Verdict::Repeats(held.proposed_in));
    }
    if matches!(intent.state, IntentState::Rejected | IntentState::Split) {
        return Err(format!(
            "the intent {name} is {}: no new version of it is proposed",
            intent.state.words()
        ));
    }
    let head = intent
        .head()
        .map_or_else(String::new, |head| head.intent.version.clone());
    match &proposed.base {
        None => Err(format!(
            "an intent holds the name {name}: a new version of it amends its newest version, {head}"
        )),
        Some(base) if *base != head => Err(format!(
            "a new version of {name} amends its newest version, {head}: this one amends {base}"
        )),
        Some(_) => Ok(Verdict::Counts),
    }
}

/// A person's answer to a version that waits: an accept, a reject, or a split
/// of a proposed intent into two new names. The same answer of the same
/// person on the same version repeats it, and a split only where the log
/// holds each intent that it makes, at that version with those words.
fn check_answered(
    state: &State,
    name: &str,
    version: &str,
    answer: IntentAnswer,
    into: &[IntentVersion],
    person: &str,
) -> Result<Verdict, String> {
    let intent = state
        .intents
        .get(name)
        .ok_or_else(|| format!("no intent holds the name {name}"))?;
    let held = intent
        .version(version)
        .ok_or_else(|| format!("the intent {name} holds no version {version}"))?;
    if held.status != Status::Proposed {
        let made = into.iter().all(|made| {
            state
                .intents
                .get(&made.name)
                .and_then(|intent| intent.version(&made.version))
                .is_some_and(|held| held.intent == *made)
        });
        if held.answer == Some(answer) && held.answered_by.as_deref() == Some(person) && made {
            return Ok(Verdict::Repeats(held.answered_in.unwrap_or_default()));
        }
        return Err(format!(
            "the version {name}@{version} is {} and waits on no answer",
            held.status.as_str()
        ));
    }
    if answer == IntentAnswer::Split {
        if intent.state != IntentState::Proposed {
            return Err(format!(
                "only a proposed intent is split: {name} is {}",
                intent.state.words()
            ));
        }
        for made in into {
            if made.name == name || state.intents.contains_key(&made.name) {
                return Err(format!(
                    "an intent holds {}: a split makes two new intents",
                    made.name
                ));
            }
        }
    }
    Ok(Verdict::Counts)
}

/// A person's mark done, reopen or cancel: of an intent in the state the
/// act moves it from, naming its words. The same act of the same person
/// on the same words, where it last moved the intent, repeats it.
fn check_moved(
    state: &State,
    act: &str,
    name: &str,
    version: &str,
    person: &str,
) -> Result<Verdict, String> {
    let intent = state
        .intents
        .get(name)
        .ok_or_else(|| format!("no intent holds the name {name}"))?;
    let (from, to, only) = moves(act);
    if intent.state == to {
        if let Some(last) = &intent.last {
            if last.act == act && last.person == person && last.version == version {
                return Ok(Verdict::Repeats(last.seq));
            }
        }
    }
    if intent.state != from {
        return Err(format!(
            "the intent {name} is {}: {only}",
            intent.state.words()
        ));
    }
    match &intent.words {
        Some(words) if words == version => Ok(Verdict::Counts),
        Some(words) => Err(format!(
            "the words of {name} are {words}: an act on it names its words, and this one names {version}"
        )),
        None => Err(format!(
            "{name} has no words: an act on it names its words, and this one names {version}"
        )),
    }
}

/// The state that the act `act` moves an intent from, the state it moves
/// it to, and the words of its refusal in another state.
fn moves(act: &str) -> (IntentState, IntentState, &'static str) {
    match act {
        "intent_marked_done" => (
            IntentState::InProgress,
            IntentState::Done,
            "only an intent in progress is marked done",
        ),
        "intent_reopened" => (
            IntentState::Done,
            IntentState::InProgress,
            "only a done intent is reopened",
        ),
        _ => (
            IntentState::InProgress,
            IntentState::Canceled,
            "only an intent in progress is canceled",
        ),
    }
}

/// Applies a counted act on an intent, the entry numbered `seq`, to
/// `state`, by the table of the intent's states.
pub fn apply(state: &mut State, seq: u64, entry: &Entry) {
    let person = person_of(&entry.actor).map(str::to_owned);
    match &entry.act {
        Act::IntentProposed { intent: proposed } => {
            let intent = state
                .intents
                .entry(proposed.name.clone())
                .or_insert_with(|| Intent {
                    name: proposed.name.clone(),
                    state: IntentState::Proposed,
                    words: None,
                    first_in: seq,
                    changed_in: seq,
                    versions: Vec::new(),
                    last: None,
                });
            // A new version replaces the version that waits, which it
            // amends (a-new-draft-replaces-the-one-before).
            for held in &mut intent.versions {
                if held.status == Status::Proposed {
                    held.status = Status::Superseded;
                }
            }
            let status = if person.is_some() {
                Status::Accepted
            } else {
                Status::Proposed
            };
            intent.versions.push(Held {
                intent: (**proposed).clone(),
                proposer: entry.actor.clone(),
                proposed_in: seq,
                status,
                answer: None,
                answered_by: None,
                answered_in: None,
            });
            // A person's own version is their accept
            // (what-a-member-makes-is-approved-by-their-act).
            if person.is_some() {
                intent.words = Some(proposed.version.clone());
                if intent.state == IntentState::Proposed {
                    intent.state = IntentState::InProgress;
                    intent.changed_in = seq;
                }
            }
        }
        Act::IntentAnswered {
            name,
            version,
            answer,
            into,
            starts: _,
        } => {
            let Some(intent) = state.intents.get_mut(name) else {
                return;
            };
            if let Some(held) = intent.version_mut(version) {
                held.answer = Some(*answer);
                held.answered_by.clone_from(&person);
                held.answered_in = Some(seq);
                held.status = match answer {
                    IntentAnswer::Accept => Status::Accepted,
                    IntentAnswer::Reject | IntentAnswer::Split => Status::Rejected,
                };
            }
            match answer {
                IntentAnswer::Accept => {
                    intent.words = Some(version.clone());
                    if intent.state == IntentState::Proposed {
                        intent.state = IntentState::InProgress;
                        intent.changed_in = seq;
                    }
                }
                IntentAnswer::Reject => {
                    let accepted = intent
                        .versions
                        .iter()
                        .any(|held| held.status == Status::Accepted);
                    if !accepted {
                        intent.state = IntentState::Rejected;
                        intent.changed_in = seq;
                    }
                }
                IntentAnswer::Split => {
                    intent.state = IntentState::Split;
                    intent.changed_in = seq;
                    let splitter = Actor::Person(person.clone().unwrap_or_default());
                    for made in into {
                        state.intents.insert(
                            made.name.clone(),
                            Intent {
                                name: made.name.clone(),
                                state: IntentState::Proposed,
                                words: None,
                                first_in: seq,
                                changed_in: seq,
                                versions: vec![Held {
                                    intent: made.clone(),
                                    proposer: splitter.clone(),
                                    proposed_in: seq,
                                    status: Status::Proposed,
                                    answer: None,
                                    answered_by: None,
                                    answered_in: None,
                                }],
                                last: None,
                            },
                        );
                    }
                }
            }
        }
        Act::IntentMarkedDone { name, version }
        | Act::IntentReopened { name, version }
        | Act::IntentCanceled { name, version } => {
            let (_, to, _) = moves(entry.act.name());
            if let Some(intent) = state.intents.get_mut(name) {
                intent.state = to;
                intent.changed_in = seq;
                intent.last = Some(Moved {
                    act: entry.act.name().to_owned(),
                    person: person.unwrap_or_default(),
                    version: version.clone(),
                    seq,
                });
            }
        }
        _ => {}
    }
}

/// The names of the intents that an entry's act names: an act on an
/// intent's, with the two a split makes, and the intents that a version
/// of a claim names. The judge reads these from the tables.
pub fn names_of(act: &Act) -> Vec<String> {
    match act {
        Act::IntentProposed { intent } => vec![intent.name.clone()],
        Act::IntentAnswered { name, into, .. } => std::iter::once(name.clone())
            .chain(into.iter().map(|made| made.name.clone()))
            .collect(),
        Act::IntentMarkedDone { name, .. }
        | Act::IntentReopened { name, .. }
        | Act::IntentCanceled { name, .. } => vec![name.clone()],
        Act::Proposed { claim, .. } => claim
            .intents
            .iter()
            .filter_map(|stored| stored.split_once('@'))
            .map(|(name, _)| name.to_owned())
            .collect(),
        _ => Vec::new(),
    }
}

/// The acts on an intent, by their names as an entry writes them.
pub const ACTS: [&str; 5] = [
    "intent_proposed",
    "intent_answered",
    "intent_marked_done",
    "intent_reopened",
    "intent_canceled",
];

/// A version of an intent as a view names it: its version and its
/// subject.
fn named_json(held: &Held) -> serde_json::Value {
    serde_json::json!({
        "version": held.intent.version,
        "subject": held.intent.subject,
    })
}

/// The claim versions that name a version of the intent `name`, each
/// `{claim, kind, version, status, intent_version}`, in the order of the
/// entries that proposed them, read from the store's tables.
fn claims_of(db: &dyn Db, name: &str) -> Result<Vec<serde_json::Value>, Failure> {
    db.rows(
        "SELECT claim_intents.name, claims.kind, claim_intents.version, versions.status, \
         claim_intents.intent_version FROM claim_intents \
         JOIN versions ON versions.name = claim_intents.name \
         AND versions.term = claim_intents.term AND versions.version = claim_intents.version \
         JOIN claims ON claims.name = claim_intents.name AND claims.term = claim_intents.term \
         WHERE claim_intents.intent = ? \
         ORDER BY versions.proposed_in, claim_intents.position",
        &crate::binds![name],
    )?
    .into_iter()
    .map(|row| {
        Ok(serde_json::json!({
            "claim": row.get::<String>(0)?,
            "kind": row.get::<String>(1)?,
            "version": row.get::<String>(2)?,
            "status": row.get::<String>(3)?,
            "intent_version": row.get::<String>(4)?,
        }))
    })
    .collect()
}

/// `intent` as a list of the intents gives it: `{name, state, words,
/// waiting, split_from, claims}`, `words` and `waiting` each `{version,
/// subject}` or null.
fn listed_json(db: &dyn Db, intent: &Intent) -> Result<serde_json::Value, Failure> {
    let words = intent
        .words
        .as_deref()
        .and_then(|words| intent.version(words))
        .map(named_json);
    let split_from = intent
        .versions
        .first()
        .and_then(|held| held.intent.split_from.as_ref())
        .map(|from| format!("{}@{}", from.name, from.version));
    Ok(serde_json::json!({
        "name": intent.name,
        "state": intent.state.as_str(),
        "words": words,
        "waiting": intent.waiting().map(named_json),
        "split_from": split_from,
        "claims": claims_of(db, &intent.name)?,
    }))
}

/// The intents that the store's tables hold, apart from the claims, in
/// the order of their first versions, those in `states` alone where it
/// names some, each as [`listed_json`] gives it
/// (an-intents-state-steers-what-planning-plans).
pub fn intents(db: &dyn Db, states: &[IntentState]) -> Result<Vec<serde_json::Value>, Failure> {
    let mut state = State::default();
    crate::tables::load_intents(db, &mut state, "", &[])?;
    let mut held: Vec<&Intent> = state
        .intents
        .values()
        .filter(|intent| states.is_empty() || states.contains(&intent.state))
        .collect();
    held.sort_by(|a, b| (a.first_in, &a.name).cmp(&(b.first_in, &b.name)));
    held.into_iter()
        .map(|intent| listed_json(db, intent))
        .collect()
}

/// The intent `name` as the store's tables hold it, where one does: as
/// [`intents`] gives it, with `versions`, each with its body's text, and
/// `acts`, each act on it as [`acts_after`] gives it.
pub fn intent(db: &dyn Db, name: &str) -> Result<Option<serde_json::Value>, Failure> {
    let mut state = State::default();
    crate::tables::load_intents(db, &mut state, "WHERE name = ?", &crate::binds![name])?;
    let Some(intent) = state.intents.get(name) else {
        return Ok(None);
    };
    let mut shown = listed_json(db, intent)?;
    let mut versions = Vec::with_capacity(intent.versions.len());
    for held in &intent.versions {
        let body = held
            .intent
            .body
            .as_deref()
            .map(|fingerprint| {
                crate::tables::blob(db, fingerprint)
                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            })
            .transpose()?;
        versions.push(serde_json::json!({
            "version": held.intent.version,
            "base": held.intent.base,
            "subject": held.intent.subject,
            "body": body,
            "split_from": held
                .intent
                .split_from
                .as_ref()
                .map(|from| format!("{}@{}", from.name, from.version)),
            "proposer": held.proposer,
            "proposed_in": held.proposed_in,
            "status": held.status.as_str(),
            "answer": held.answer.map(IntentAnswer::as_str),
            "answered_by": held.answered_by,
            "answered_in": held.answered_in,
        }));
    }
    let acts: Vec<serde_json::Value> = acts_after(db, 0)?
        .acts
        .into_iter()
        .filter(|act| act.names(name))
        .map(|act| act.json())
        .collect();
    shown["versions"] = serde_json::Value::Array(versions);
    shown["acts"] = serde_json::Value::Array(acts);
    Ok(Some(shown))
}

/// A counted act on an intent: its entry, its act, its person or its
/// agent's provenance, its time, the intent version it names, its answer
/// and the versions a split makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentAct {
    /// The number of its entry.
    pub entry: u64,
    /// Its act, one of [`ACTS`].
    pub act: String,
    /// The person whose act it is, or none for an agent's.
    pub person: Option<String>,
    /// The agent's provenance, or none for a person's act.
    pub provenance: Option<String>,
    /// When, in Unix seconds, as its maker's clock read.
    pub at: u64,
    /// The intent it names.
    pub intent: String,
    /// The version it names.
    pub version: String,
    /// An answer's answer; none for any other act.
    pub answer: Option<IntentAnswer>,
    /// The versions a split makes, each `<name>@<version>`; none for any
    /// other act.
    pub into: Vec<String>,
}

impl IntentAct {
    /// Whether it is an act on the intent `name`: it names it, or makes
    /// it by a split.
    pub fn names(&self, name: &str) -> bool {
        self.intent == name
            || self
                .into
                .iter()
                .any(|made| made.split_once('@').is_some_and(|(made, _)| made == name))
    }

    /// The act as JSON: `entry`, `act`, `person`, `provenance`, `at`,
    /// `intent`, `version`, `answer` and `into`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "entry": self.entry,
            "act": self.act,
            "person": self.person,
            "provenance": self.provenance,
            "at": self.at,
            "intent": self.intent,
            "version": self.version,
            "answer": self.answer.map(IntentAnswer::as_str),
            "into": self.into,
        })
    }
}

/// The acts on the intents after a reader's position, and the log's last
/// entry that the tables hold, which the reader saves as its next
/// position (a-reader-keeps-its-own-position).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentActs {
    /// Each counted act on an intent after the position, the oldest
    /// first.
    pub acts: Vec<IntentAct>,
    /// The greatest number of an entry that the tables hold; 0 for an
    /// empty store.
    pub head: u64,
}

/// Each counted act on an intent after the entry `after`, the oldest
/// first, with the greatest number of an entry that the tables of `db`
/// hold, read from the table `acts` alone.
pub fn acts_after(db: &dyn Db, after: u64) -> Result<IntentActs, Failure> {
    let unread = |why: String| Failure::not_run(format!("a view could not be read: {why}"));
    let head: Option<u64> = db
        .row("SELECT MAX(seq) FROM acts", &[])?
        .map(|row| row.get(0))
        .transpose()?
        .flatten();
    let rows = db.rows(
        &format!(
            "SELECT seq, signed FROM acts WHERE counted = 1 AND act IN ({}) AND seq > ? ORDER BY seq",
            ACTS.iter()
                .map(|act| format!("'{act}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        &crate::binds![after],
    )?;
    let mut acts = Vec::with_capacity(rows.len());
    for row in rows {
        let seq: u64 = row.get(0)?;
        let signed: String = row.get(1)?;
        let entry = Entry::parse(&signed).map_err(|why| unread(format!("entry {seq}: {why}")))?;
        let Some((intent, version)) = entry.act.intent_target() else {
            return Err(unread(format!("entry {seq} is no act on an intent")));
        };
        let (answer, into) = match &entry.act {
            Act::IntentAnswered { answer, into, .. } => (
                Some(*answer),
                into.iter()
                    .map(|made| format!("{}@{}", made.name, made.version))
                    .collect(),
            ),
            _ => (None, Vec::new()),
        };
        let (person, provenance) = match &entry.actor {
            Actor::Person(name) => (Some(name.clone()), None),
            Actor::Agent { provenance } => (None, Some(provenance.clone())),
        };
        acts.push(IntentAct {
            entry: seq,
            act: entry.act.name().to_owned(),
            person,
            provenance,
            at: entry.at,
            intent: intent.to_owned(),
            version: version.to_owned(),
            answer,
            into,
        });
    }
    Ok(IntentActs {
        acts,
        head: head.unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::{Kind, Proposal};
    use crate::entry::{Read, ReadUpTo};
    use crate::judge::{judge, HeldKey, Person, Proof};

    const CHECKOUT: &str = "checkout-in-under-a-minute";
    const ORDERS: &str = "orders-ship-in-a-day";

    fn key() -> ssh_key::PublicKey {
        ssh_key::PublicKey::new(
            ssh_key::public::KeyData::Ed25519(ssh_key::public::Ed25519PublicKey([7; 32])),
            "",
        )
    }

    /// A log of rule set 10 with ada and bo registered, which judges and
    /// applies each act in turn.
    struct Log {
        state: State,
        seq: u64,
        rules: u32,
    }

    impl Log {
        fn new() -> Log {
            let mut state = State::default();
            for name in ["ada", "bo"] {
                state.persons.insert(
                    name.to_owned(),
                    Person {
                        name: name.to_owned(),
                        keys: vec![HeldKey {
                            key: key(),
                            added_in: 1,
                            removed_in: None,
                        }],
                        owner: true,
                        registered_in: 1,
                    },
                );
            }
            state.heads.insert(0, crate::tree::EMPTY.to_owned());
            Log {
                state,
                seq: 3,
                rules: crate::judge::INTENTS,
            }
        }

        fn entry(&self, person: Option<&str>, act: Act) -> Entry {
            Entry {
                at: 1_763_424_600,
                rules: self.rules,
                read: person.map(|_| Read {
                    read_up_to: ReadUpTo {
                        number: 0,
                        head: crate::tree::EMPTY.to_owned(),
                    },
                    signers_last_act: None,
                }),
                actor: match person {
                    Some(name) => Actor::Person(name.to_owned()),
                    None => Actor::Agent {
                        provenance: "run-1".to_owned(),
                    },
                },
                act,
            }
        }

        /// The verdict on `act` by `person`, signed by their key, or by an
        /// agent where none, applied where it counts.
        fn act(&mut self, person: Option<&str>, act: Act) -> Result<Verdict, String> {
            let entry = self.entry(person, act);
            let signed = entry.signed_part();
            let key = key();
            let proof = match person {
                Some(_) => Proof::ToBeSigned(&key),
                None => Proof::Unsigned,
            };
            self.state.next = self.seq;
            match judge(&self.state, &entry, &signed, proof) {
                Verdict::Counts => {
                    crate::judge::apply(&mut self.state, self.seq, &signed, &entry);
                    self.seq += 1;
                    Ok(Verdict::Counts)
                }
                Verdict::Refused(why) => Err(why),
                repeats => Ok(repeats),
            }
        }

        /// A version of `name` amending `base`, proposed by `person` or an
        /// agent: the version, and the verdict on it.
        fn propose(
            &mut self,
            person: Option<&str>,
            name: &str,
            base: Option<&str>,
            subject: &str,
        ) -> (String, Result<Verdict, String>) {
            let intent = version(name, base.map(str::to_owned), subject, None, None);
            let made = intent.version.clone();
            let verdict = self.act(
                person,
                Act::IntentProposed {
                    intent: Box::new(intent),
                },
            );
            (made, verdict)
        }

        /// A version of `name` that counts.
        fn proposed(
            &mut self,
            person: Option<&str>,
            name: &str,
            base: Option<&str>,
            subject: &str,
        ) -> String {
            let (version, verdict) = self.propose(person, name, base, subject);
            assert_eq!(verdict, Ok(Verdict::Counts));
            version
        }

        fn answer(
            &mut self,
            person: Option<&str>,
            name: &str,
            version: &str,
            answer: IntentAnswer,
        ) -> Result<Verdict, String> {
            self.act(
                person,
                Act::IntentAnswered {
                    name: name.to_owned(),
                    version: version.to_owned(),
                    answer,
                    starts: None,
                    into: Vec::new(),
                },
            )
        }

        fn split(
            &mut self,
            name: &str,
            version: &str,
            into: &[(&str, &str)],
        ) -> Result<Verdict, String> {
            let from = Named {
                name: name.to_owned(),
                version: version.to_owned(),
            };
            let into = into
                .iter()
                .map(|(made, subject)| {
                    super::version(made, None, subject, None, Some(from.clone()))
                })
                .collect();
            self.act(
                Some("ada"),
                Act::IntentAnswered {
                    name: name.to_owned(),
                    version: version.to_owned(),
                    answer: IntentAnswer::Split,
                    starts: None,
                    into,
                },
            )
        }

        fn moved(&mut self, act: &str, name: &str, version: &str) -> Result<Verdict, String> {
            self.moved_by("ada", act, name, version)
        }

        fn moved_by(
            &mut self,
            person: &str,
            act: &str,
            name: &str,
            version: &str,
        ) -> Result<Verdict, String> {
            self.act(Some(person), move_of(act, name, version))
        }

        /// Whether `person` had read what `act` is on, read up to the entry
        /// `read`.
        fn had_read(&self, person: &str, act: Act, read: u64) -> Result<(), String> {
            let mut entry = self.entry(Some(person), act);
            entry.read.as_mut().unwrap().read_up_to.number = read;
            crate::act::had_read(&self.state, &entry)
        }

        fn intent(&self, name: &str) -> &Intent {
            &self.state.intents[name]
        }

        fn status(&self, name: &str, version: &str) -> Status {
            self.intent(name).version(version).unwrap().status
        }

        /// An intent in progress, opened by ada's own version.
        fn opened(&mut self, name: &str) -> String {
            self.proposed(Some("ada"), name, None, "Each order ships within a day.")
        }
    }

    /// The mark done, reopen or cancel of `name` by its words `version`.
    fn move_of(act: &str, name: &str, version: &str) -> Act {
        let (name, version) = (name.to_owned(), version.to_owned());
        match act {
            "done" => Act::IntentMarkedDone { name, version },
            "reopen" => Act::IntentReopened { name, version },
            _ => Act::IntentCanceled { name, version },
        }
    }

    fn refused(verdict: Result<Verdict, String>) -> String {
        verdict.expect_err("the act is refused")
    }

    // Each row of the table of an intent's states

    /// A name made from a subject is its first words in kebab case, and is
    /// in the form that a name has, whatever the subject holds.
    #[test]
    fn a_name_made_from_a_subject() {
        let long = "a".repeat(NAME_LENGTH + 1);
        let cases = [
            (
                "Each order ships within a day.",
                "each-order-ships-within-a-day",
            ),
            (
                "One two three four five six seven eight nine",
                "one-two-three-four-five-six-seven-eight",
            ),
            (
                "  A buyer\u{2019}s 2nd order --  isn't lost ",
                "a-buyers-2nd-order-isnt-lost",
            ),
            (
                "Reconciliation notwithstanding misunderstandings everywhere simultaneously",
                "reconciliation-notwithstanding-misunderstandings-everywhere",
            ),
            (long.as_str(), &long[1..]),
            ("\u{6ce8}\u{6587}", "intent"),
        ];
        for (subject, name) in cases {
            assert_eq!(name_from(subject), name, "{subject}");
            assert_eq!(check_name(name), Ok(()));
        }
    }

    #[test]
    fn an_agents_first_version_waits() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let intent = log.intent(CHECKOUT);
        assert_eq!(intent.state, IntentState::Proposed);
        assert_eq!(intent.words, None);
        assert_eq!(intent.waiting().unwrap().intent.version, v);
        assert_eq!(log.status(CHECKOUT, &v), Status::Proposed);
        assert_eq!(intent.first_in, 3);
    }

    #[test]
    fn a_persons_first_version_is_in_progress_at_once() {
        let mut log = Log::new();
        let v = log.opened(ORDERS);
        let intent = log.intent(ORDERS);
        assert_eq!(intent.state, IntentState::InProgress);
        assert_eq!(intent.words.as_deref(), Some(v.as_str()));
        assert_eq!(log.status(ORDERS, &v), Status::Accepted);
        assert_eq!(intent.versions[0].proposer, Actor::Person("ada".to_owned()));
    }

    #[test]
    fn an_agents_later_version_supersedes_the_one_that_waits_and_leaves_the_state() {
        let mut log = Log::new();
        let v1 = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let v2 = log.proposed(
            None,
            CHECKOUT,
            Some(&v1),
            "Users complete checkout in 50 seconds.",
        );
        assert_eq!(log.status(CHECKOUT, &v1), Status::Superseded);
        assert_eq!(log.status(CHECKOUT, &v2), Status::Proposed);
        assert_eq!(log.intent(CHECKOUT).state, IntentState::Proposed);
        let words = log.opened(ORDERS);
        log.moved("done", ORDERS, &words).unwrap();
        let later = log.proposed(
            None,
            ORDERS,
            Some(&words),
            "Each order ships within a day, weekends too.",
        );
        let intent = log.intent(ORDERS);
        assert_eq!(intent.state, IntentState::Done);
        assert_eq!(intent.words.as_deref(), Some(words.as_str()));
        assert_eq!(log.status(ORDERS, &later), Status::Proposed);
    }

    #[test]
    fn a_persons_later_version_is_the_words_and_moves_a_proposed_intent() {
        let mut log = Log::new();
        let v1 = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let v2 = log.proposed(
            Some("ada"),
            CHECKOUT,
            Some(&v1),
            "Users complete checkout in 50 seconds.",
        );
        assert_eq!(log.status(CHECKOUT, &v1), Status::Superseded);
        assert_eq!(log.status(CHECKOUT, &v2), Status::Accepted);
        let intent = log.intent(CHECKOUT);
        assert_eq!(intent.state, IntentState::InProgress);
        assert_eq!(intent.words.as_deref(), Some(v2.as_str()));
        let v3 = log.proposed(
            Some("bo"),
            CHECKOUT,
            Some(&v2),
            "Users complete checkout in 40 seconds.",
        );
        assert_eq!(log.status(CHECKOUT, &v2), Status::Accepted);
        assert_eq!(log.intent(CHECKOUT).words.as_deref(), Some(v3.as_str()));
        assert_eq!(log.intent(CHECKOUT).state, IntentState::InProgress);
    }

    #[test]
    fn an_accept_makes_the_version_the_words() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        assert_eq!(
            log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Accept),
            Ok(Verdict::Counts)
        );
        let held = log.intent(CHECKOUT).version(&v).unwrap().clone();
        assert_eq!(held.status, Status::Accepted);
        assert_eq!(held.answer, Some(IntentAnswer::Accept));
        assert_eq!(held.answered_by.as_deref(), Some("ada"));
        assert_eq!(held.answered_in, Some(4));
        let intent = log.intent(CHECKOUT);
        assert_eq!(intent.state, IntentState::InProgress);
        assert_eq!(intent.words.as_deref(), Some(v.as_str()));
        assert_eq!(intent.changed_in, 4);
    }

    #[test]
    fn a_reject_of_a_proposed_intent_rejects_it() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Reject)
            .unwrap();
        assert_eq!(log.status(CHECKOUT, &v), Status::Rejected);
        assert_eq!(log.intent(CHECKOUT).state, IntentState::Rejected);
    }

    #[test]
    fn a_reject_of_new_words_leaves_the_intent_and_its_words() {
        let mut log = Log::new();
        let v1 = log.opened(ORDERS);
        let v2 = log.proposed(
            None,
            ORDERS,
            Some(&v1),
            "Each order ships within a day, weekends too.",
        );
        log.answer(Some("ada"), ORDERS, &v2, IntentAnswer::Reject)
            .unwrap();
        assert_eq!(log.status(ORDERS, &v2), Status::Rejected);
        let intent = log.intent(ORDERS);
        assert_eq!(intent.state, IntentState::InProgress);
        assert_eq!(intent.words.as_deref(), Some(v1.as_str()));
    }

    #[test]
    fn a_split_replaces_a_proposed_intent_with_two() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let into = [
            (
                "card-checkout-in-under-a-minute",
                "A card payment completes checkout in under a minute.",
            ),
            (
                "wallet-checkout-in-under-a-minute",
                "A wallet payment completes checkout in under a minute.",
            ),
        ];
        assert_eq!(log.split(CHECKOUT, &v, &into), Ok(Verdict::Counts));
        assert_eq!(log.status(CHECKOUT, &v), Status::Rejected);
        assert_eq!(log.intent(CHECKOUT).state, IntentState::Split);
        for (made, _) in into {
            let intent = log.intent(made);
            assert_eq!(intent.state, IntentState::Proposed);
            let held = intent.waiting().unwrap();
            assert_eq!(
                held.intent.split_from,
                Some(Named {
                    name: CHECKOUT.to_owned(),
                    version: v.clone(),
                })
            );
            assert_eq!(held.intent.body, None);
            assert_eq!(held.proposer, Actor::Person("ada".to_owned()));
        }
        // The person who split answers each of the two.
        let card = log
            .intent(into[0].0)
            .waiting()
            .unwrap()
            .intent
            .version
            .clone();
        log.answer(Some("ada"), into[0].0, &card, IntentAnswer::Accept)
            .unwrap();
        assert_eq!(log.intent(into[0].0).state, IntentState::InProgress);
    }

    #[test]
    fn a_mark_done_a_reopen_and_a_cancel_move_an_intent() {
        let mut log = Log::new();
        let words = log.opened(ORDERS);
        log.moved("done", ORDERS, &words).unwrap();
        assert_eq!(log.intent(ORDERS).state, IntentState::Done);
        log.moved("reopen", ORDERS, &words).unwrap();
        assert_eq!(log.intent(ORDERS).state, IntentState::InProgress);
        log.moved("cancel", ORDERS, &words).unwrap();
        let intent = log.intent(ORDERS);
        assert_eq!(intent.state, IntentState::Canceled);
        assert_eq!(intent.changed_in, log.seq - 1);
    }

    // Each act repeated adds nothing

    #[test]
    fn an_act_repeated_repeats() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        assert_eq!(
            log.propose(
                None,
                CHECKOUT,
                None,
                "Users complete checkout in under a minute."
            )
            .1,
            Ok(Verdict::Repeats(3))
        );
        log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Accept)
            .unwrap();
        assert_eq!(
            log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Accept),
            Ok(Verdict::Repeats(4))
        );
        log.moved("done", CHECKOUT, &v).unwrap();
        assert_eq!(log.moved("done", CHECKOUT, &v), Ok(Verdict::Repeats(5)));
    }

    /// A split repeats an earlier one only where the log holds each intent
    /// that it makes with its words.
    #[test]
    fn a_split_repeats_only_the_split_that_the_log_holds() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let card = ("card-checkout", "A card payment is quick.");
        let wallet = ("wallet-checkout", "A wallet payment is quick.");
        assert_eq!(
            log.split(CHECKOUT, &v, &[card, wallet]),
            Ok(Verdict::Counts)
        );
        assert_eq!(
            log.split(CHECKOUT, &v, &[card, wallet]),
            Ok(Verdict::Repeats(4))
        );
        for other in [
            [card, ("phone-checkout", "A phone payment is quick.")],
            [card, ("wallet-checkout", "A wallet payment is slow.")],
        ] {
            assert_eq!(
                refused(log.split(CHECKOUT, &v, &other)),
                format!("the version {CHECKOUT}@{v} is rejected and waits on no answer")
            );
        }
    }

    // What a person had read

    /// ada's reopen of the done that she read, kept while bo reopened the
    /// intent and marked it done again, is an act on an earlier life of it;
    /// so are a mark done and a cancel. Her own later act is no such move.
    #[test]
    fn a_move_of_an_earlier_life_of_the_intent() {
        let mut log = Log::new();
        let v = log.opened(ORDERS);
        log.moved("done", ORDERS, &v).unwrap();
        assert_eq!(
            log.had_read("ada", move_of("reopen", ORDERS, &v), 4),
            Ok(())
        );
        log.moved_by("bo", "reopen", ORDERS, &v).unwrap();
        for act in ["done", "cancel"] {
            let why = log
                .had_read("ada", move_of(act, ORDERS, &v), 4)
                .unwrap_err();
            assert_eq!(
                why,
                format!(
                    "the intent {ORDERS} {}: bo moved it by entry 5, and ada had read up to entry 4",
                    crate::act::UNREAD_MOVE
                )
            );
            assert_eq!(log.had_read("ada", move_of(act, ORDERS, &v), 5), Ok(()));
            assert_eq!(log.had_read("bo", move_of(act, ORDERS, &v), 4), Ok(()));
        }
        log.moved_by("bo", "done", ORDERS, &v).unwrap();
        let why = log
            .had_read("ada", move_of("reopen", ORDERS, &v), 4)
            .unwrap_err();
        assert!(why.contains("bo moved it by entry 6"), "{why}");
        assert_eq!(
            log.had_read("ada", move_of("reopen", ORDERS, &v), 6),
            Ok(())
        );
    }

    /// The person whose act last changed an intent's state, for each act
    /// that changes one.
    #[test]
    fn the_person_whose_act_last_changed_the_state() {
        let mut log = Log::new();
        let waits = log.proposed(None, CHECKOUT, None, "Checkout is quick.");
        assert_eq!(log.intent(CHECKOUT).changed_by(), None);
        log.answer(Some("bo"), CHECKOUT, &waits, IntentAnswer::Accept)
            .unwrap();
        assert_eq!(log.intent(CHECKOUT).changed_by(), Some("bo"));
        let own = log.opened(ORDERS);
        assert_eq!(log.intent(ORDERS).changed_by(), Some("ada"));
        log.moved_by("bo", "cancel", ORDERS, &own).unwrap();
        assert_eq!(log.intent(ORDERS).changed_by(), Some("bo"));
    }

    /// An act names a version that stood in the log where its person had
    /// read it: an answer and a move by an entry before the version's are
    /// refused, and by the version's own entry held.
    #[test]
    fn an_act_on_a_version_that_its_person_had_not_read() {
        let mut log = Log::new();
        let waits = log.proposed(None, CHECKOUT, None, "Checkout is quick.");
        let own = log.opened(ORDERS);
        let accept = Act::IntentAnswered {
            name: CHECKOUT.to_owned(),
            version: waits.clone(),
            answer: IntentAnswer::Accept,
            starts: None,
            into: Vec::new(),
        };
        assert_eq!(
            log.had_read("ada", accept.clone(), 2).unwrap_err(),
            format!(
                "{CHECKOUT}@{waits} {}: entry 3 proposed it, and ada had read up to entry 2",
                crate::act::UNREAD_VERSION
            )
        );
        assert_eq!(log.had_read("ada", accept, 3), Ok(()));
        let done = move_of("done", ORDERS, &own);
        assert!(log.had_read("ada", done.clone(), 3).is_err());
        assert_eq!(log.had_read("ada", done, 4), Ok(()));
    }

    // Each refusal

    /// Two subjects of one version, which is 48 bits of its content's hash:
    /// the second is refused by its name, and never repeats the first.
    #[test]
    fn a_proposal_whose_version_the_log_holds_with_other_words() {
        let mut log = Log::new();
        let first = "Users complete checkout in under a minute, case 8612997.";
        let other = "Users complete checkout in under a minute, case 31092353.";
        let v = log.proposed(None, CHECKOUT, None, first);
        let (same, verdict) = log.propose(None, CHECKOUT, None, other);
        assert_eq!(same, v);
        assert_eq!(
            refused(verdict),
            format!("the log holds {CHECKOUT}@{v} with other words, by entry 3: this proposal does not repeat it")
        );
        assert_eq!(
            log.propose(None, CHECKOUT, None, first).1,
            Ok(Verdict::Repeats(3))
        );
    }

    #[test]
    fn a_first_version_of_a_name_that_an_intent_holds() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let why = refused(log.propose(None, CHECKOUT, None, "Checkout is fast.").1);
        assert_eq!(
            why,
            format!("an intent holds the name {CHECKOUT}: a new version of it amends its newest version, {v}")
        );
    }

    #[test]
    fn an_amendment_of_an_older_version() {
        let mut log = Log::new();
        let v1 = log.opened(ORDERS);
        let v2 = log.proposed(
            Some("ada"),
            ORDERS,
            Some(&v1),
            "Each order ships within a day, weekends too.",
        );
        let why = refused(
            log.propose(None, ORDERS, Some(&v1), "Each order ships the same day.")
                .1,
        );
        assert_eq!(
            why,
            format!(
                "a new version of {ORDERS} amends its newest version, {v2}: this one amends {v1}"
            )
        );
    }

    #[test]
    fn a_new_version_of_a_rejected_or_split_intent() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Reject)
            .unwrap();
        let why = refused(log.propose(None, CHECKOUT, Some(&v), "Checkout is fast.").1);
        assert_eq!(
            why,
            format!("the intent {CHECKOUT} is rejected: no new version of it is proposed")
        );
        let s = log.proposed(None, "checkout-is-fast", None, "Checkout is fast.");
        log.split(
            "checkout-is-fast",
            &s,
            &[
                ("card-is-fast", "Cards are fast."),
                ("wallet-is-fast", "Wallets are fast."),
            ],
        )
        .unwrap();
        let why = refused(
            log.propose(None, "checkout-is-fast", Some(&s), "Checkout is quick.")
                .1,
        );
        assert_eq!(
            why,
            "the intent checkout-is-fast is split: no new version of it is proposed"
        );
    }

    #[test]
    fn a_version_that_amends_an_intent_the_log_does_not_hold() {
        let mut log = Log::new();
        let why = refused(
            log.propose(None, CHECKOUT, Some("0123456789ab"), "Checkout is fast.")
                .1,
        );
        assert_eq!(
            why,
            format!("no intent holds the name {CHECKOUT}: its version amends 0123456789ab, which the log does not hold")
        );
    }

    /// An accept that names what it starts counts as one that names nothing,
    /// and the person's accept again repeats it, whatever that one starts.
    #[test]
    fn an_accept_that_names_what_it_starts() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        let accept = |starts| Act::IntentAnswered {
            name: CHECKOUT.to_owned(),
            version: v.clone(),
            answer: IntentAnswer::Accept,
            starts,
            into: Vec::new(),
        };
        assert_eq!(
            log.act(Some("ada"), accept(Some("9a".repeat(32)))),
            Ok(Verdict::Counts)
        );
        let intent = log.intent(CHECKOUT);
        assert_eq!(intent.state, IntentState::InProgress);
        assert_eq!(intent.words.as_ref(), Some(&v));
        let entry = intent.changed_in;
        for starts in [None, Some("9a".repeat(32)), Some("37".repeat(32))] {
            assert_eq!(
                log.act(Some("ada"), accept(starts)),
                Ok(Verdict::Repeats(entry))
            );
        }
    }

    #[test]
    fn an_answer_to_a_version_that_does_not_wait() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Accept)
            .unwrap();
        let why = refused(log.answer(Some("bo"), CHECKOUT, &v, IntentAnswer::Accept));
        assert_eq!(
            why,
            format!("the version {CHECKOUT}@{v} is accepted and waits on no answer")
        );
        let why = refused(log.answer(Some("ada"), CHECKOUT, &v, IntentAnswer::Reject));
        assert_eq!(
            why,
            format!("the version {CHECKOUT}@{v} is accepted and waits on no answer")
        );
        assert_eq!(
            refused(log.answer(Some("ada"), "no-such-intent", &v, IntentAnswer::Accept)),
            "no intent holds the name no-such-intent"
        );
        assert_eq!(
            refused(log.answer(Some("ada"), CHECKOUT, "0123456789ab", IntentAnswer::Accept)),
            format!("the intent {CHECKOUT} holds no version 0123456789ab")
        );
    }

    #[test]
    fn a_split_it_cannot_make() {
        let mut log = Log::new();
        let words = log.opened(ORDERS);
        let waiting = log.proposed(None, ORDERS, Some(&words), "Each order ships the same day.");
        assert_eq!(
            refused(log.split(ORDERS, &waiting, &[("a-one", "One."), ("a-two", "Two.")])),
            format!("only a proposed intent is split: {ORDERS} is in progress")
        );
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        assert_eq!(
            refused(log.split(CHECKOUT, &v, &[("a-one", "One.")])),
            "a split makes two intents: this one makes 1"
        );
        assert_eq!(
            refused(log.split(CHECKOUT, &v, &[("a-one", "One."), ("a-one", "Two.")])),
            "a split makes two intents of two names: it names a-one twice"
        );
        assert_eq!(
            refused(log.split(CHECKOUT, &v, &[(ORDERS, "One."), ("a-two", "Two.")])),
            format!("an intent holds {ORDERS}: a split makes two new intents")
        );
        assert_eq!(
            refused(log.split(CHECKOUT, &v, &[("a-one", "One.\nTwo."), ("a-two", "Two.")])),
            "an intent's subject is one line: this one holds a line break"
        );
        let from = Named {
            name: ORDERS.to_owned(),
            version: words.clone(),
        };
        let astray = log.act(
            Some("ada"),
            Act::IntentAnswered {
                name: CHECKOUT.to_owned(),
                version: v.clone(),
                answer: IntentAnswer::Split,
                starts: None,
                into: vec![
                    version("a-one", None, "One.", None, Some(from.clone())),
                    version("a-two", None, "Two.", None, Some(from)),
                ],
            },
        );
        assert_eq!(
            refused(astray),
            format!("a split's intent names the version it was split from, {CHECKOUT}@{v}: a-one does not")
        );
        let accept_into = log.act(
            Some("ada"),
            Act::IntentAnswered {
                name: CHECKOUT.to_owned(),
                version: v.clone(),
                answer: IntentAnswer::Accept,
                starts: None,
                into: vec![version("a-one", None, "One.", None, None)],
            },
        );
        assert_eq!(
            refused(accept_into),
            "only a split names the intents it makes: this answer says accept"
        );
        assert_eq!(log.intent(CHECKOUT).state, IntentState::Proposed);
    }

    #[test]
    fn a_move_of_an_intent_in_another_state_or_on_other_words() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        assert_eq!(
            refused(log.moved("done", CHECKOUT, &v)),
            format!("the intent {CHECKOUT} is proposed: only an intent in progress is marked done")
        );
        let v1 = log.opened(ORDERS);
        assert_eq!(
            refused(log.moved("reopen", ORDERS, &v1)),
            format!("the intent {ORDERS} is in progress: only a done intent is reopened")
        );
        log.moved("cancel", ORDERS, &v1).unwrap();
        assert_eq!(
            refused(log.moved("reopen", ORDERS, &v1)),
            format!("the intent {ORDERS} is canceled: only a done intent is reopened")
        );
        // ada's cancel again repeats hers; bo's is refused.
        assert_eq!(log.moved("cancel", ORDERS, &v1), Ok(Verdict::Repeats(5)));
        assert_eq!(
            refused(log.act(
                Some("bo"),
                Act::IntentCanceled {
                    name: ORDERS.to_owned(),
                    version: v1.clone(),
                }
            )),
            format!("the intent {ORDERS} is canceled: only an intent in progress is canceled")
        );
        let o1 = log.opened("each-box-is-labeled");
        let o2 = log.proposed(
            Some("ada"),
            "each-box-is-labeled",
            Some(&o1),
            "Each box is labeled twice.",
        );
        assert_eq!(
            refused(log.moved("done", "each-box-is-labeled", &o1)),
            format!("the words of each-box-is-labeled are {o2}: an act on it names its words, and this one names {o1}")
        );
    }

    #[test]
    fn only_a_persons_act_moves_an_intent() {
        let mut log = Log::new();
        let v = log.proposed(
            None,
            CHECKOUT,
            None,
            "Users complete checkout in under a minute.",
        );
        assert_eq!(
            refused(log.answer(None, CHECKOUT, &v, IntentAnswer::Accept)),
            "only a person answers an intent: a person's act needs their signature"
        );
        assert_eq!(
            refused(log.act(
                None,
                Act::IntentMarkedDone {
                    name: CHECKOUT.to_owned(),
                    version: v.clone(),
                }
            )),
            "only a person marks an intent done, reopens it or cancels it: a person's act needs their signature"
        );
        let entry = log.entry(
            Some("ada"),
            Act::IntentAnswered {
                name: CHECKOUT.to_owned(),
                version: v.clone(),
                answer: IntentAnswer::Accept,
                starts: None,
                into: Vec::new(),
            },
        );
        assert_eq!(
            judge(&log.state, &entry, &entry.signed_part(), Proof::Unsigned),
            Verdict::Refused("a person's act needs their signature".to_owned())
        );
        assert_eq!(log.intent(CHECKOUT).state, IntentState::Proposed);
    }

    #[test]
    fn a_version_out_of_its_form() {
        let mut log = Log::new();
        assert_eq!(
            refused(log.propose(None, "Checkout_Fast", None, "Checkout is fast.").1),
            "an intent's name is kebab case, lowercase letters and digits in words joined by single hyphens: \"Checkout_Fast\" is not"
        );
        assert_eq!(
            refused(
                log.propose(None, CHECKOUT, None, "Checkout is fast.\nAnd cheap.")
                    .1
            ),
            "an intent's subject is one line: this one holds a line break"
        );
        let mut astray = version(CHECKOUT, None, "Checkout is fast.", None, None);
        astray.version = "0123456789ab".to_owned();
        assert_eq!(
            refused(log.act(
                None,
                Act::IntentProposed {
                    intent: Box::new(astray.clone())
                }
            )),
            format!(
                "the version 0123456789ab of {CHECKOUT} is not the fingerprint of its content, {}",
                fingerprint(&astray)
            )
        );
        let split = version(
            CHECKOUT,
            None,
            "Checkout is fast.",
            None,
            Some(Named {
                name: ORDERS.to_owned(),
                version: "0123456789ab".to_owned(),
            }),
        );
        assert_eq!(
            refused(log.act(None, Act::IntentProposed { intent: Box::new(split) })),
            format!("only a split's intent names the version it was split from: {CHECKOUT} names {ORDERS}@0123456789ab")
        );
        assert!(log.state.intents.is_empty());
    }

    #[test]
    fn an_entry_of_an_intent_before_rule_set_10() {
        let mut log = Log::new();
        log.rules = crate::judge::INTENTS - 1;
        assert_eq!(
            refused(log.propose(None, CHECKOUT, None, "Checkout is fast.").1),
            "an entry of an intent comes with rule set 10: this one is of rule set 9"
        );
        assert!(log.state.intents.is_empty());
    }

    /// A claim's version that names an intent version that the log holds
    /// counts; one that names an intent version the log does not hold, or
    /// two versions of one intent, or that names intents before rule set
    /// 10, counts for nothing.
    #[test]
    fn the_intents_that_a_claims_version_names() {
        let mut log = Log::new();
        let v1 = log.opened(ORDERS);
        let v2 = log.proposed(
            Some("ada"),
            ORDERS,
            Some(&v1),
            "Each order ships within a day, weekends too.",
        );
        let claim = |intents: &[String]| {
            let mut proposal = Proposal::new(
                Kind::Invariant,
                "each-order-ships-in-a-day",
                "Each order ships within a day.",
                Vec::new(),
                None,
                None,
                None,
            );
            proposal.intents = intents.to_vec();
            proposal.version = proposal.fingerprint(None);
            Act::Proposed {
                claim: Box::new(proposal),
                imported: None,
                attach: None,
                correlation: None,
            }
        };
        assert_eq!(
            refused(log.act(None, claim(&["no-such-intent@0123456789ab".to_owned()]))),
            "no intent of the log holds the version no-such-intent@0123456789ab"
        );
        assert_eq!(
            refused(log.act(
                None,
                claim(&[format!("{ORDERS}@{v1}"), format!("{ORDERS}@{v2}")])
            )),
            format!("a version names each intent one time: it names {ORDERS} twice")
        );
        assert_eq!(
            refused(log.act(None, claim(&[ORDERS.to_owned()]))),
            format!(
                "a version names each intent by its version, <name>@<version>: {ORDERS} is not one"
            )
        );
        log.rules = crate::judge::INTENTS - 1;
        assert_eq!(
            refused(log.act(None, claim(&[format!("{ORDERS}@{v1}")]))),
            "a version names its intents from rule set 10: this one is of rule set 9"
        );
        log.rules = crate::judge::INTENTS;
        assert_eq!(
            log.act(None, claim(&[format!("{ORDERS}@{v1}")])),
            Ok(Verdict::Counts)
        );
    }
}
