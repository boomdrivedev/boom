//! The rules that decide whether an entry counts, and the state a
//! replay of the log builds
//! (boom-keeps-its-records-in-a-database-on-each-machine-and-the-drive-orders-them-when-attached).
//!
//! One judge, asked before a write signs, again inside the write's
//! transaction, and for every entry whenever the views are rebuilt, so
//! an entry no write would have made counts for nothing. Its rules, in
//! order: the entry's form; for a person's entry, a signature that
//! verifies by the key registered to that person before it, with
//! presence (for the store's first entry, the key it registers); for an
//! agent's, an act that is `proposed` or `withdrawn`, and a provenance;
//! then the act's own rules. A person's withdrawal and send alone carry
//! the person's name and no signature, and a note of rule set 0 or 1; from
//! rule set 2 a note is signed.
//!
//! An entry is judged by the rules it was written under, never by a rule
//! that came into force after it: each entry names its rule set, and a
//! rule that came in with a later set does not hold for it
//! (an-entry-is-judged-by-the-rules-it-was-written-under).

use std::collections::BTreeMap;

use ssh_key::PublicKey;

use crate::claim::{self, Kind, Proposal};
use crate::entry::{Act, Actor, Attach, Entry, Form, Imported, Named, Round, Selected};
use crate::{repository, sign};

/// The rule set this boom writes each new entry under, and the newest
/// rule set it judges by. An entry that names no rule set was written
/// under rule set 0: the rules that each boom held before entries named
/// their rule set (an-entry-is-judged-by-the-rules-it-was-written-under).
pub const RULES: u32 = 10;

/// The rule set from which a narrative binds one level: the whole
/// system, one repository or one context.
const ONE_LEVEL: u32 = 1;

/// The rule set from which a signed act names how far its signer had
/// read and its signer's last signed act
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed), and a note
/// is signed.
pub const READS: u32 = 2;

/// The rule set from which a narrative's version names images, and only
/// a narrative's (a-narratives-version-names-its-images). No version
/// named images under an earlier rule set.
pub const IMAGES: u32 = 3;

/// The rule set from which a reject says how it ends the person's round,
/// a send back with the notes it leaves open or a drop, and a send back
/// that names a note, or a drop, may give no reason
/// (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
pub const ROUNDS: u32 = 4;

/// The rule set from which a note is on a version of any claim, its
/// statement as paragraph 0 or a paragraph of its body, and may hold the
/// words selected in that paragraph, and a version of any claim answers
/// the open notes of its claim
/// (a-note-is-on-a-paragraph-of-any-claims-version). Before it, a note is
/// on a paragraph of a narrative's body alone, and only a narrative
/// answers notes.
pub const ANY_CLAIM: u32 = 5;

/// The rule set from which a person sends, in one act with their name and
/// no signature, each of their notes not yet sent: open, named by no send
/// or send back before, and on a version that no round waits on
/// (the-person-sends-the-notes-written-outside-a-round-in-one-act). Before
/// it, no entry sends a note.
pub const SENDS: u32 = 6;

/// The rule set from which a person's act is signed by a passkey too, in
/// OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, by the
/// key the store registered to them
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key). A
/// signature of either form is the field `signature` that every entry
/// has, so the rule for it is a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, an
/// entry that a passkey signs counts for nothing.
pub const PASSKEYS: u32 = 7;

/// The rule set from which an owner adds a key to a person, or removes
/// one, by a signed act, `key_added` or `key_removed`, so a person holds
/// several keys, a security key and a passkey among them
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key,
/// an-owner-adds-or-removes-a-persons-key-by-a-signed-act). They are new
/// acts, so their rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, each
/// counts for nothing.
pub const KEYS: u32 = 8;

/// The rule set from which an owner adds a name to the drive's private
/// list of clients, their machines and private people, or removes one,
/// by a signed act, `private_name_added` or `private_name_removed`
/// (boom-refuses-a-version-that-names-a-private-name). They are new acts,
/// so their rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, each
/// counts for nothing.
pub const PRIVATE_NAMES: u32 = 9;

/// The rule set from which an entry is about an intent of the drive, a
/// version of it proposed, a person's answer to one, or their mark done,
/// reopen or cancel, and from which a version of a claim names the intent
/// versions it came from (boom-keeps-each-intent). They are new acts and
/// a new field of a version, so their rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, each
/// counts for nothing.
pub const INTENTS: u32 = 10;

/// The most characters that a private name holds.
const LONGEST_PRIVATE_NAME: usize = 200;

/// The form in which boom compares the private name `given`: lowercase,
/// each run of white space one space, and none at either end. Refused
/// where `given` is empty or longer than 200 characters, holds no letter
/// or digit, or holds a control character, a line break among them
/// (boom-refuses-a-version-that-names-a-private-name). No word of the
/// refusal names the name.
pub fn private_name(given: &str) -> Result<String, String> {
    let length = given.chars().count();
    if length == 0
        || length > LONGEST_PRIVATE_NAME
        || !given.chars().any(char::is_alphanumeric)
        || given.chars().any(char::is_control)
    {
        return Err(
            "a private name holds a letter or a digit and no control character, in 200 characters or less"
                .to_owned(),
        );
    }
    Ok(given
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" "))
}

/// The rule set from which a draft that a newer draft superseded is not
/// accepted, rejected or amended again (a-new-draft-replaces-the-one-before).
/// Under an earlier rule set, no draft supersedes another, so that draft
/// still waits.
const ONE_DRAFT_LINE: u32 = 1;

/// A person the store registers.
#[derive(Debug, Clone)]
pub struct Person {
    /// Their name, kebab case.
    pub name: String,
    /// Each key that they hold or held, in the order that the log added
    /// them: the key of their registration first.
    pub keys: Vec<HeldKey>,
    /// Whether they are an owner, who registers persons.
    pub owner: bool,
    /// The entry that registered them.
    pub registered_in: u64,
}

/// A key that a person holds or held: the entry that registered or added
/// it, and the entry that removed it, where one did.
#[derive(Debug, Clone)]
pub struct HeldKey {
    /// The key's public half.
    pub key: PublicKey,
    /// The entry that registered or added it.
    pub added_in: u64,
    /// The entry that removed it, or none while the person holds it.
    pub removed_in: Option<u64>,
}

impl HeldKey {
    /// Whether it is the key `key`, by its key data.
    pub fn is(&self, key: &PublicKey) -> bool {
        self.key.key_data() == key.key_data()
    }
}

impl Person {
    /// Whether they hold `key` now: one of their keys, which no entry
    /// removed.
    pub fn holds(&self, key: &PublicKey) -> bool {
        self.keys
            .iter()
            .any(|held| held.is(key) && held.removed_in.is_none())
    }

    /// Their key `key`, held or removed.
    pub fn key_of(&self, key: &PublicKey) -> Option<&HeldKey> {
        self.keys.iter().find(|held| held.is(key))
    }

    /// The keys that they hold now, in the order added.
    pub fn held(&self) -> impl Iterator<Item = &HeldKey> {
        self.keys.iter().filter(|held| held.removed_in.is_none())
    }

    /// The key of their registration.
    pub fn registration_key(&self) -> &HeldKey {
        self.keys
            .iter()
            .find(|held| held.added_in == self.registered_in)
            .unwrap_or(&self.keys[0])
    }
}

/// A name of the drive's private list: the entry that added it, and the
/// entry that removed it, where one did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateName {
    /// The entry that added it.
    pub added_in: u64,
    /// The entry that removed it, or none while the list holds it.
    pub removed_in: Option<u64>,
}

/// A repository a store registers, with its settings, as the newest
/// counted `repository` entry for it gives them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// Its name, kebab case.
    pub name: String,
    /// Its remote, in one form.
    pub remote: String,
    /// Whether a session in it gets its context at session start.
    pub session: bool,
    /// The owner who set it.
    pub set_by: String,
    /// The entry that set it.
    pub set_in: u64,
}

/// A version's status, read from the log (status-read-from-events).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Waiting on a person.
    Proposed,
    /// Accepted, and no later version of its claim is: it is in force.
    Accepted,
    /// Accepted, and a later version of its claim is, or a version of
    /// another claim that supersedes it is, since the accept of a version
    /// that supersedes takes the claim it names out of force
    /// (boom-supersede-retires-an-accepted-claim); or, for a record that
    /// came in as history, superseded as its file says.
    Superseded,
    /// Rejected by a person; or, for a record that came in as history,
    /// rejected as its file says.
    Rejected,
    /// Retired with nothing in its place. Only a record that came in as
    /// history, deprecated as its file says, has it; no act makes it yet.
    Deprecated,
    /// Withdrawn by its author, with a reason and no signature
    /// (the-author-of-a-proposal-withdraws-it).
    Withdrawn,
}

impl Status {
    /// The status an answer names `name`, where there is one.
    pub fn from_name(name: &str) -> Option<Status> {
        [
            Status::Proposed,
            Status::Accepted,
            Status::Superseded,
            Status::Rejected,
            Status::Deprecated,
            Status::Withdrawn,
        ]
        .into_iter()
        .find(|status| status.as_str() == name)
    }

    /// The status as an answer names it.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Proposed => "proposed",
            Status::Accepted => "accepted",
            Status::Superseded => "superseded",
            Status::Rejected => "rejected",
            Status::Deprecated => "deprecated",
            Status::Withdrawn => "withdrawn",
        }
    }
}

/// A version of a claim and what the log says of it.
#[derive(Debug, Clone)]
pub struct Version {
    /// The version as proposed.
    pub proposal: Proposal,
    /// The repositories its proposal binds.
    pub repositories: Vec<String>,
    /// The contexts its proposal binds, each `<name>@<version>` of the
    /// version that the binding meant. With no
    /// repository and no context, a version binds the whole system.
    pub contexts: Vec<String>,
    /// Who proposed it.
    pub proposer: Actor,
    /// The entry that proposed it.
    pub proposed_in: u64,
    /// Its status.
    pub status: Status,
    /// The person who accepted, rejected or withdrew it; none for a
    /// version that an agent withdrew.
    pub decided_by: Option<String>,
    /// The entry that accepted, rejected or withdrew it.
    pub decided_in: Option<u64>,
    /// Why it was rejected or withdrawn.
    pub reason: Option<String>,
    /// Where it came in from, for a version an import proposed.
    pub imported: Option<Imported>,
}

/// A claim: its kind, its standing version, and its versions in the
/// order proposed.
#[derive(Debug, Clone)]
pub struct Claim {
    /// Its name.
    pub name: String,
    /// Its kind.
    pub kind: Kind,
    /// The repository of a term, where one word can have a term in each
    /// repository; none for the other kinds.
    pub repository: Option<String>,
    /// The version that stands, where one does.
    pub standing: Option<String>,
    /// Its versions, in the order proposed.
    pub versions: Vec<Version>,
    /// Whether its versions were read whole, each with its proposer and
    /// its proposal, or made from an entry's act. A claim read short holds
    /// of each version only what the other columns of `versions` hold: no
    /// proposer, and no part of its proposal but its name, its kind, its
    /// version, its base, its statement, its scenarios and its body
    /// (booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals).
    pub whole: bool,
}

impl Version {
    /// Whether it binds the whole system: no repository and no context.
    pub fn binds_the_whole_system(&self) -> bool {
        self.repositories.is_empty() && self.contexts.is_empty()
    }

    /// Whether it binds `repository`, or a context named in `contexts`,
    /// or the whole system.
    pub fn binds(&self, repository: &str, contexts: &[String]) -> bool {
        self.binds_the_whole_system()
            || self.repositories.iter().any(|name| name == repository)
            || crate::context::names(&self.contexts)
                .iter()
                .any(|name| contexts.iter().any(|context| context == name))
    }

    /// The act that decided it, in words: `withdrawn`, `rejected` or
    /// `accepted`, a record that came in as history among the accepted.
    pub fn decided_word(&self) -> &'static str {
        if self.status == Status::Withdrawn {
            "withdrawn"
        } else if self.reason.is_some() {
            "rejected"
        } else {
            "accepted"
        }
    }

    /// Whether a person accepted it to stand: it is accepted, or a later
    /// accept superseded it. A draft that a newer draft superseded, a
    /// rejected version and a version from history never stood.
    pub fn stood(&self) -> bool {
        self.proposal.history.is_none()
            && self.decided_in.is_some()
            && matches!(self.status, Status::Accepted | Status::Superseded)
    }
}

impl Claim {
    /// The version named `version`.
    pub fn version(&self, version: &str) -> Option<&Version> {
        self.versions
            .iter()
            .find(|candidate| candidate.proposal.version == version)
    }

    /// The status of `found`, a version of this claim, under the rule set
    /// `rules`: before rule set [`ONE_DRAFT_LINE`], a draft that a newer
    /// draft superseded still waits, and is proposed.
    fn status_under(&self, found: &Version, rules: u32) -> Status {
        if rules < ONE_DRAFT_LINE && self.newer_draft(&found.proposal.version).is_some() {
            Status::Proposed
        } else {
            found.status
        }
    }

    /// The newer draft that superseded the draft `version`: the version
    /// that amends it, where no person accepted or rejected it
    /// (a-new-draft-replaces-the-one-before). None for any other version.
    pub fn newer_draft(&self, version: &str) -> Option<&Version> {
        let found = self.version(version)?;
        if found.status != Status::Superseded || found.decided_in.is_some() {
            return None;
        }
        self.versions
            .iter()
            .find(|newer| newer.proposal.base.as_deref() == Some(version))
    }

    /// The base that an accept of `version` checks: the nearest version
    /// in its line of bases that a person accepted to stand, or none. An
    /// accept stands only on that base.
    pub fn accepted_base<'a>(&'a self, version: &'a Version) -> Option<&'a str> {
        let mut base = version.proposal.base.as_deref();
        while let Some(at) = base {
            let found = self.version(at)?;
            if found.stood() {
                return Some(at);
            }
            base = found.proposal.base.as_deref();
        }
        None
    }

    fn version_mut(&mut self, version: &str) -> Option<&mut Version> {
        self.versions
            .iter_mut()
            .find(|candidate| candidate.proposal.version == version)
    }
}

/// A person's note on one paragraph of a version of a claim
/// (a-note-is-on-a-paragraph-of-any-claims-version).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Its name: [`crate::narrative::note_name`] of what it names.
    pub name: String,
    /// The claim whose version it is on.
    pub claim: String,
    /// The version it is on.
    pub version: String,
    /// The paragraph's number.
    pub paragraph: u64,
    /// The paragraph's fingerprint.
    pub fingerprint: String,
    /// Its words.
    pub words: String,
    /// The person who wrote it.
    pub person: String,
    /// When, in Unix seconds, as the maker's clock read.
    pub at: u64,
    /// The entry that holds it.
    pub noted_in: u64,
    /// The words selected in the paragraph; none where the note is on the
    /// whole paragraph.
    pub selected: Option<crate::entry::Selected>,
    /// The entry of the first counted send or send back that named it;
    /// none while it is not yet sent.
    pub sent_in: Option<u64>,
}

/// A counted entry, as a link finds it by its act hash: a link names
/// only an entry that the log holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acted {
    /// Its number.
    pub seq: u64,
    /// Its act, `proposed` or another tool's `<tool>.<type>`.
    pub act: String,
}

/// A counted approval of a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    /// The entry that holds it.
    pub seq: u64,
    /// The SHA-256 of the plan's document.
    pub plan: String,
    /// The claims it covers, each `<name>@<version>`.
    pub covers: Vec<String>,
}

/// A change record: its versions in the order recorded, and the version
/// a landing links, where one does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRecord {
    /// Its repository.
    pub repository: String,
    /// Its name.
    pub name: String,
    /// Its versions, in the order recorded.
    pub versions: Vec<ChangeVersion>,
    /// The version that a counted `sluice.landed` entry links first.
    pub landed: Option<String>,
}

/// A version of a change record, as the log holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeVersion {
    /// The version.
    pub version: String,
    /// The version it amends.
    pub base: Option<String>,
    /// The entry that recorded it.
    pub seq: u64,
    /// That entry's act hash.
    pub act_hash: String,
}

impl ChangeRecord {
    /// Its newest version.
    pub fn newest(&self) -> Option<&ChangeVersion> {
        self.versions.last()
    }
}

/// The type of the entry by which sluice records a landing, which links
/// the versions of the change records it lands, which then read as
/// landed.
pub const LANDED: &str = "sluice.landed";

/// The key of a claim among a state's claims: its name, and the
/// repository of a term or nothing for the other kinds.
pub type Key = (String, String);

/// What a term binds, in words: its repository, or the whole system.
pub fn binding_words(repository: Option<&str>) -> String {
    repository.map_or_else(|| "the whole system".to_owned(), str::to_owned)
}

/// The key of the claim `name`, a term of `repository` where one is
/// given.
pub fn key(name: &str, repository: Option<&str>) -> Key {
    (name.to_owned(), repository.unwrap_or_default().to_owned())
}

impl Claim {
    /// Its key among a state's claims.
    pub fn key(&self) -> Key {
        key(&self.name, self.repository.as_deref())
    }
}

/// What the counted entries of a log, replayed in order, build.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// The persons registered, by name.
    pub persons: BTreeMap<String, Person>,
    /// The claims, by name and, for a term, its repository.
    pub claims: BTreeMap<Key, Claim>,
    /// The store's first owner, the person its first counted entry
    /// registers.
    pub first_owner: Option<String>,
    /// The repositories the store registers, by name.
    pub repositories: BTreeMap<String, Repository>,
    /// The notes on the claims' versions, by name.
    pub notes: BTreeMap<String, Note>,
    /// The fingerprint and the words of each paragraph of each body of a
    /// claim, by the fingerprint of the body: what the store read from
    /// its blobs, for the judge to check a note against.
    pub paragraphs: BTreeMap<String, Vec<crate::narrative::Held>>,
    /// The counted entries, by their act hash: the first counted entry
    /// of each act hash.
    pub acts: BTreeMap<String, Acted>,
    /// The counted approvals of plans, by their act hash.
    pub approvals: BTreeMap<String, Approval>,
    /// The change records, by their repository and name.
    pub changes: BTreeMap<(String, String), ChangeRecord>,
    /// The change record and version of each counted `recorded` entry,
    /// by its act hash.
    pub recorded: BTreeMap<String, (String, String, String)>,
    /// The number the entry being judged takes in the log.
    pub next: u64,
    /// The tree's head at each entry that an entry judged names in its
    /// `read_up_to`, by the entry's number.
    pub heads: BTreeMap<u64, String>,
    /// The act hash of each person's last signed act, by the person's
    /// name: the newest entry their key signed, counted or not.
    pub signed_last: BTreeMap<String, String>,
    /// Each name that a counted entry added to the drive's private list,
    /// by the form in which boom compares names
    /// (boom-refuses-a-version-that-names-a-private-name).
    pub private_names: BTreeMap<String, PrivateName>,
    /// The intents of the drive, by name, apart from the claims
    /// (an-intent-is-a-record-of-booms-own).
    pub intents: BTreeMap<String, crate::intent::Intent>,
}

impl State {
    /// The names that the drive's private list holds: each that a counted
    /// entry added and no entry removed, in their form.
    pub fn private_list(&self) -> Vec<&str> {
        self.private_names
            .iter()
            .filter(|(_, held)| held.removed_in.is_none())
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// The notes on the versions of the claim `name`, in the order
    /// written.
    pub fn notes_of(&self, name: &str) -> Vec<&Note> {
        let mut notes: Vec<&Note> = self
            .notes
            .values()
            .filter(|note| note.claim == name)
            .collect();
        notes.sort_by_key(|note| note.noted_in);
        notes
    }

    /// The version of its claim that answers `note`, with the answer:
    /// the first, in the order proposed, that a person did not reject and
    /// its author did not withdraw. None where the note is open.
    pub fn answer_of(&self, note: &Note) -> Option<(&Version, &str)> {
        self.answer_besides(note, &[])
    }

    /// The version that answers `note` as [`State::answer_of`] gives it,
    /// where each version of `rejected` counts as rejected too.
    pub fn answer_besides(&self, note: &Note, rejected: &[Named]) -> Option<(&Version, &str)> {
        let claim = self.holding(&note.claim, &note.version)?;
        claim
            .versions
            .iter()
            .filter(|version| !matches!(version.status, Status::Rejected | Status::Withdrawn))
            .filter(|version| {
                !rejected.iter().any(|named| {
                    named.name == note.claim && named.version == version.proposal.version
                })
            })
            .find_map(|version| {
                version
                    .proposal
                    .answers
                    .iter()
                    .find(|answer| answer.note == note.name)
                    .map(|answer| (version, answer.words.as_str()))
            })
    }

    /// The elaboration that the version `note` is on came from, which
    /// that version's origin names; None where it names none.
    pub fn elaboration_of(&self, note: &Note) -> Option<&crate::claim::Origin> {
        self.holding(&note.claim, &note.version)
            .and_then(|claim| claim.version(&note.version))
            .and_then(|version| version.proposal.elaboration())
    }

    /// The notes on the versions of the claim `name` that no version
    /// answers.
    pub fn open_notes(&self, name: &str) -> Vec<&Note> {
        self.notes_of(name)
            .into_iter()
            .filter(|note| self.answer_of(note).is_none())
            .collect()
    }

    /// The notes on the claims of `rejected` that no version answers once
    /// each version of `rejected` counts as rejected, in the order
    /// written: the notes that a send back of `rejected` names
    /// (a-send-back-names-each-note-that-its-reject-leaves-open). A note
    /// whose answer it rejects is among them.
    pub fn left_open(&self, rejected: &[Named]) -> Vec<&Note> {
        let mut notes: Vec<&Note> = self
            .notes
            .values()
            .filter(|note| rejected.iter().any(|named| named.name == note.claim))
            .filter(|note| self.answer_besides(note, rejected).is_none())
            .collect();
        notes.sort_by_key(|note| note.noted_in);
        notes
    }

    /// Whether `person` may send `note`, and why not where they may not:
    /// it is their own, open, named by no counted send or send back, and on
    /// a version that is not proposed, so that no round waits on it
    /// (a-send-names-only-its-persons-notes-not-yet-sent).
    pub fn may_send(&self, note: &Note, person: &str) -> Result<(), String> {
        let name = &note.name;
        if note.person != person {
            return Err(format!(
                "a send names only its person's notes: {name} is {}'s, not {person}'s",
                note.person
            ));
        }
        if let Some(seq) = note.sent_in {
            return Err(format!(
                "a send names only the notes not yet sent: {name} was sent in entry {seq}"
            ));
        }
        if let Some((answer, _)) = self.answer_of(note) {
            return Err(format!(
                "a send names only the open notes: {name} is answered by {}@{}",
                note.claim, answer.proposal.version
            ));
        }
        let waits = self
            .holding(&note.claim, &note.version)
            .and_then(|claim| claim.version(&note.version))
            .is_some_and(|version| version.status == Status::Proposed);
        if waits {
            return Err(format!(
                "a round waits on {}@{}: a send names only the notes on versions that no round waits on, and {name} is on it",
                note.claim, note.version
            ));
        }
        Ok(())
    }

    /// The notes of `person` that a send may name, in the order written:
    /// their notes not yet sent.
    pub fn unsent(&self, person: &str) -> Vec<&Note> {
        let mut notes: Vec<&Note> = self
            .notes
            .values()
            .filter(|note| note.person == person)
            .filter(|note| self.may_send(note, person).is_ok())
            .collect();
        notes.sort_by_key(|note| note.noted_in);
        notes
    }

    /// The person who holds `key` now: none for a key that an entry
    /// removed.
    pub fn person_by_key(&self, key: &PublicKey) -> Option<&Person> {
        self.persons.values().find(|person| person.holds(key))
    }

    /// The person whom the store registered or added `key` to, with the
    /// key, held or removed.
    pub fn key_holder(&self, key: &PublicKey) -> Option<(&Person, &HeldKey)> {
        self.persons
            .values()
            .find_map(|person| person.key_of(key).map(|held| (person, held)))
    }

    /// The claims named `name`: one, or for a term one in each
    /// repository, in the order of their repositories.
    pub fn named(&self, name: &str) -> Vec<&Claim> {
        self.claims
            .range(key(name, None)..)
            .take_while(|((named, _), _)| named == name)
            .map(|(_, claim)| claim)
            .collect()
    }

    /// The claim named `name` that holds `version`.
    pub fn holding(&self, name: &str, version: &str) -> Option<&Claim> {
        self.named(name)
            .into_iter()
            .find(|claim| claim.version(version).is_some())
    }

    fn holding_mut(&mut self, name: &str, version: &str) -> Option<&mut Claim> {
        let key = self.holding(name, version)?.key();
        self.claims.get_mut(&key)
    }

    /// Whether a standing term of `repository` with the word of `claim`,
    /// a term of the whole system, stands over it there: a repository's
    /// own term of a word stands over the whole system's. For no
    /// repository, nothing stands over it.
    fn stands_over(&self, claim: &Claim, repository: Option<&str>) -> bool {
        let Some(repository) = repository else {
            return false;
        };
        claim.kind == Kind::Term
            && claim.repository.is_none()
            && self
                .claims
                .get(&key(&claim.name, Some(repository)))
                .is_some_and(|own| own.kind == Kind::Term && own.standing.is_some())
    }

    /// Each claim that stands with its standing version: for
    /// `Some(repository)`, those whose standing version binds that
    /// repository, a context named in `contexts`, or the whole system, less
    /// each term of the whole system that a term of the repository stands
    /// over; for `None`, every one. In the order invariants, decisions,
    /// assumptions, terms, contexts, narratives and outlines, each kind by
    /// name and a term then by its repository
    /// (an-agent-finds-claims-by-their-words-searched-in-memory-from-the-log).
    pub fn standing_for(
        &self,
        repository: Option<&str>,
        contexts: &[String],
    ) -> Vec<(&Claim, &Version)> {
        let mut standing = Vec::new();
        for kind in [
            Kind::Invariant,
            Kind::Decision,
            Kind::Assumption,
            Kind::Term,
            Kind::Context,
            Kind::Narrative,
            Kind::Outline,
        ] {
            for claim in self.claims.values().filter(|claim| claim.kind == kind) {
                let Some(version) = claim
                    .standing
                    .as_deref()
                    .and_then(|version| claim.version(version))
                else {
                    continue;
                };
                let bound = repository.is_none_or(|repository| version.binds(repository, contexts));
                if bound && !self.stands_over(claim, repository) {
                    standing.push((claim, version));
                }
            }
        }
        standing
    }
}

/// What an entry carries, or will carry, as its signature.
#[derive(Debug, Clone, Copy)]
pub enum Proof<'a> {
    /// No signature: an agent's entry.
    Unsigned,
    /// A signature this key is about to make: the judge asked before a
    /// person is asked to touch their key.
    ToBeSigned(&'a PublicKey),
    /// An armored SSH signature over the entry's signed part.
    Signed(&'a str),
}

impl<'a> Proof<'a> {
    /// The proof an entry's stored signature gives.
    pub fn of(signature: Option<&'a str>) -> Self {
        signature.map_or(Proof::Unsigned, Proof::Signed)
    }
}

/// The judge's answer for one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It counts.
    Counts,
    /// It does not count, and why.
    Refused(String),
    /// It repeats a counted entry, numbered here, and adds nothing.
    Repeats(u64),
}

/// Whether an entry of the log counts, and why not where it does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judgment {
    /// Whether it counts.
    pub counted: bool,
    /// Why it does not.
    pub reason: Option<String>,
}

impl Judgment {
    fn of(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Counts => Judgment {
                counted: true,
                reason: None,
            },
            Verdict::Refused(why) => Judgment {
                counted: false,
                reason: Some(why),
            },
            Verdict::Repeats(seq) => Judgment {
                counted: false,
                reason: Some(format!("repeats entry {seq}")),
            },
        }
    }

    /// The judgment of an entry that counts.
    pub fn counted() -> Self {
        Judgment::of(Verdict::Counts)
    }
}

/// Judges `entry`, whose signed part is `signed`, against the state
/// built so far.
pub fn judge(state: &State, entry: &Entry, signed: &str, proof: Proof<'_>) -> Verdict {
    match check(state, entry, signed, proof) {
        Ok(verdict) => verdict,
        Err(why) => Verdict::Refused(why),
    }
}

fn check(state: &State, entry: &Entry, signed: &str, proof: Proof<'_>) -> Result<Verdict, String> {
    if entry.rules > RULES {
        return Err(format!(
            "it was written under rule set {}, and this boom judges by rule set {RULES} at most: a newer boom judges it",
            entry.rules
        ));
    }
    check_intents_rule_set(entry)?;
    check_form(&entry.act)?;
    if let Act::Other { act, .. } = &entry.act {
        // Only a person's accept, reject, registration and setting carry
        // a signature; another tool's entry is judged by its form, its
        // actor and its links alone
        // (boom-takes-an-entry-of-another-tools-type-and-judges-only-its-form-and-links).
        if !matches!(proof, Proof::Unsigned) {
            return Err(format!(
                "the key signs no entry of another tool: {act} carries a signature"
            ));
        }
    }
    if let (Act::Recorded { .. }, Actor::Person(_)) = (&entry.act, &entry.actor) {
        return Err(
            "no person records or accepts a change record: an agent records it, with its provenance"
                .to_owned(),
        );
    }
    match &entry.actor {
        Actor::Person(name) => {
            check_person(state, entry, name, signed, proof)?;
            if !matches!(proof, Proof::Unsigned) {
                check_read(state, entry, name)?;
            }
        }
        Actor::Agent { provenance } => check_agent(&entry.act, provenance, proof)?,
    }
    check_links(state, entry.act.links())?;
    if let Act::Other { .. } = &entry.act {
        if let Some(acted) = state.acts.get(&crate::entry::act_hash(signed)) {
            return Ok(Verdict::Repeats(acted.seq));
        }
    }
    check_act(state, entry)
}

/// An entry of an intent, and a version of a claim that names its
/// intents, come with rule set [`INTENTS`]: one of an earlier rule set
/// counts for nothing.
fn check_intents_rule_set(entry: &Entry) -> Result<(), String> {
    if entry.rules >= INTENTS {
        return Ok(());
    }
    if entry.act.intent_target().is_some() {
        return Err(format!(
            "an entry of an intent comes with rule set {INTENTS}: this one is of rule set {}",
            entry.rules
        ));
    }
    if let Act::Proposed { claim, .. } = &entry.act {
        if !claim.intents.is_empty() {
            return Err(format!(
                "a version names its intents from rule set {INTENTS}: this one is of rule set {}",
                entry.rules
            ));
        }
    }
    Ok(())
}

/// What a signed act of rule set 2 links holds: its `read_up_to` names an
/// event before it and the tree's head there, and its `signers_last_act`
/// the act hash of the newest entry before it that the same person signed,
/// or null where they signed none
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed). An act of
/// an earlier rule set names neither.
fn check_read(state: &State, entry: &Entry, person: &str) -> Result<(), String> {
    if entry.rules < READS {
        return Ok(());
    }
    let Some(read) = &entry.read else {
        return Err(format!(
            "a signed act of rule set {READS} names read_up_to and signers_last_act"
        ));
    };
    let number = read.read_up_to.number;
    if number >= state.next {
        return Err(format!(
            "its read_up_to names entry {number}, which is not before it"
        ));
    }
    if state.heads.get(&number) != Some(&read.read_up_to.head) {
        return Err(format!(
            "its read_up_to names entry {number} with a head that the store's tree does not give there"
        ));
    }
    let last = state.signed_last.get(person);
    if read.signers_last_act.as_ref() != last {
        return Err(format!(
            "its signers_last_act is not {person}'s last signed act in the log, {}",
            last.map_or("none", String::as_str)
        ));
    }
    Ok(())
}

/// Each link names a counted entry before it, by its act hash
/// (boom-refuses-a-link-to-an-entry-its-log-does-not-hold).
fn check_links(state: &State, links: &[String]) -> Result<(), String> {
    for link in links {
        if !state.acts.contains_key(link) {
            return Err(format!(
                "a link names an entry that the log holds before it: no counted entry has the act hash {link}"
            ));
        }
    }
    Ok(())
}

/// The form of the links of an entry: each the 64 lowercase hexadecimal
/// characters of an act hash, and each once.
pub fn check_link_form(links: &[String]) -> Result<(), String> {
    for (at, link) in links.iter().enumerate() {
        let hash = link.len() == 64
            && link
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
        if !hash {
            return Err(format!(
                "a link is the 64 lowercase hexadecimal characters of an act hash: {link} is not"
            ));
        }
        if links[..at].contains(link) {
            return Err(format!(
                "an entry names each link once: it names {link} twice"
            ));
        }
    }
    Ok(())
}

/// The form of another tool's type: two kebab names joined by a dot, and
/// a tool other than boom.
pub fn check_other_type(act: &str) -> Result<(), String> {
    let Some((tool, kind)) = act.split_once('.') else {
        return Err(format!(
            "a type of another tool is <tool>.<type>: {act} names no tool"
        ));
    };
    if tool == "boom" {
        return Err(format!(
            "boom names no other tool: a type of boom has no dot, and {act} is not another tool's"
        ));
    }
    for name in [tool, kind] {
        claim::check_name(name).map_err(|_| {
            format!("a type of another tool is two kebab names joined by a dot: {act} is not")
        })?;
    }
    Ok(())
}

/// An act's form: what holds of it whatever the store holds.
fn check_form(act: &Act) -> Result<(), String> {
    match act {
        Act::Registered { person, key, .. } | Act::KeyAdded { person, key } => {
            claim::check_name(person)?;
            let key = registered_key(key)?;
            sign::check_key_type(&key)
        }
        Act::KeyRemoved { person, key } => {
            claim::check_name(person)?;
            registered_key(key).map(|_| ())
        }
        Act::PrivateNameAdded { name } | Act::PrivateNameRemoved { name } => {
            private_name(name).map(|_| ())
        }
        Act::Proposed { claim, attach, .. } => {
            check_attach(attach.as_ref())?;
            let bound = contexts(attach.as_ref());
            if !bound.is_empty() {
                match claim.kind {
                    Kind::Term => {
                        return Err(format!(
                            "a term binds one repository or the whole system, and never a context: {} binds {}",
                            claim.name,
                            crate::repository::words(bound)
                        ))
                    }
                    Kind::Context => {
                        return Err(format!(
                            "a context binds the repositories of its globs, and no context: {} binds {}",
                            claim.name,
                            crate::repository::words(bound)
                        ))
                    }
                    _ => {}
                }
            }
            crate::intent::check_claim_form(&claim.intents)?;
            claim.check(repositories(attach.as_ref()))
        }
        Act::IntentProposed { .. }
        | Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => crate::intent::check_form(act),
        Act::Accepted { versions } => {
            for (at, named) in versions.iter().enumerate() {
                claim::check_name(&named.name)?;
                if versions[..at].iter().any(|before| before == named) {
                    return Err(format!(
                        "an accept names each version one time: it names {}@{} twice",
                        named.name, named.version
                    ));
                }
            }
            if versions.is_empty() {
                return Err("an accept names a version".to_owned());
            }
            Ok(())
        }
        Act::Repository { name, remote, .. } => {
            crate::repository::check_name(name)?;
            // A remote kept in its one form reads back as itself.
            match crate::repository::remote_form(&format!("https://{remote}")) {
                Some(form) if &form == remote => Ok(()),
                _ => Err(format!(
                    "a repository's remote is kept in one form, its host and path: {remote} is not"
                )),
            }
        }
        Act::Rejected {
            versions,
            reason,
            round,
        } => {
            check_versions("reject", versions)?;
            check_round_form(reason, round.as_ref())
        }
        Act::Withdrawn { versions, reason } => {
            check_versions("withdrawal", versions)?;
            if reason.trim().is_empty() {
                return Err("a withdrawal gives its reason".to_owned());
            }
            Ok(())
        }
        Act::Noted {
            name,
            version,
            fingerprint,
            words,
            selected,
            ..
        } => {
            claim::edge(&format!("{name}@{version}")).map_err(|_| {
                format!("a note names a version, <name>@<version>: {name}@{version} is not one")
            })?;
            if let Some(selected) = selected {
                check_selected_form(selected)?;
            }
            if claim::edge(&format!("a@{fingerprint}")).is_err() {
                return Err(format!(
                    "a note names its paragraph's fingerprint, 12 hexadecimal characters: {fingerprint} is not"
                ));
            }
            if words.trim().is_empty() {
                return Err("a note holds words: this one is empty".to_owned());
            }
            Ok(())
        }
        Act::Sent { notes } => {
            for note in notes {
                if claim::edge(&format!("a@{note}")).is_err() {
                    return Err(format!(
                        "a send names each note by its name, 12 hexadecimal characters: {note} is not"
                    ));
                }
            }
            Ok(())
        }
        Act::Approved {
            plan,
            links,
            outputs,
            covers,
        } => {
            let fingerprint = plan.len() == 64
                && plan
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
            if !fingerprint {
                return Err(format!(
                    "an approval names its plan by the SHA-256 of its document, 64 lowercase hexadecimal characters: {plan} is not"
                ));
            }
            check_link_form(links)?;
            for output in outputs {
                claim::Origin::git(output)?;
            }
            for (at, covered) in covers.iter().enumerate() {
                let (name, _) = claim::edge(covered)?;
                if covers[..at]
                    .iter()
                    .any(|before| before.split_once('@').map(|(n, _)| n) == Some(name))
                {
                    return Err(format!(
                        "an approval covers each claim once: it covers {name} twice"
                    ));
                }
            }
            Ok(())
        }
        Act::Recorded { change, origin } => {
            check_change_form(change)?;
            if let Some(origin) = origin {
                claim::Origin::git(origin)?;
            }
            Ok(())
        }
        Act::Other {
            act,
            links,
            content,
        } => {
            check_other_type(act)?;
            check_link_form(links)?;
            match serde_json::from_str::<serde_json::Value>(content) {
                Ok(serde_json::Value::Object(_)) => Ok(()),
                _ => Err(format!(
                    "the content of {act} is one JSON object: it is not"
                )),
            }
        }
    }
}

/// The form of a reject or a withdrawal: one version at least, each
/// named one time.
fn check_versions(act: &str, versions: &[crate::entry::Named]) -> Result<(), String> {
    if versions.is_empty() {
        return Err(format!("a {act} names a version"));
    }
    for (at, named) in versions.iter().enumerate() {
        claim::check_name(&named.name)?;
        if versions[..at].contains(named) {
            return Err(format!(
                "a {act} names each version one time: it names {}@{} twice",
                named.name, named.version
            ));
        }
    }
    Ok(())
}

/// The form of a reject's round and reason: each note of a send back
/// named by its name, one time; and a reason, but for a send back that
/// names a note and a drop
/// (a-send-back-names-each-note-that-its-reject-leaves-open).
fn check_round_form(reason: &str, round: Option<&Round>) -> Result<(), String> {
    let notes = round.map_or(&[][..], Round::notes);
    for (at, note) in notes.iter().enumerate() {
        if claim::edge(&format!("a@{note}")).is_err() {
            return Err(format!(
                "a send back names each note by its name, 12 hexadecimal characters: {note} is not"
            ));
        }
        if notes[..at].contains(note) {
            return Err(format!(
                "a send back names each note one time: it names {note} twice"
            ));
        }
    }
    if !reason.trim().is_empty() {
        return Ok(());
    }
    match round {
        Some(Round::Drop) => Ok(()),
        Some(Round::SendBack { notes }) if !notes.is_empty() => Ok(()),
        Some(Round::SendBack { .. }) => {
            Err("a send back names an open note or gives its reason".to_owned())
        }
        None => Err("a reject gives its reason".to_owned()),
    }
}

/// An attachment's form: a repository or a context at least; each
/// repository kebab case, in ascending order and none twice; each
/// context `<name>@<version>`, in the order of their names and each
/// name once
/// (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds).
fn check_attach(attach: Option<&Attach>) -> Result<(), String> {
    let Some(attach) = attach else {
        return Ok(());
    };
    if attach.repositories.is_empty() && attach.contexts.is_empty() {
        return Err(
            "an attach names a repository or a context at least: one of the whole system holds no attach"
                .to_owned(),
        );
    }
    for stored in &attach.contexts {
        claim::edge(stored).map_err(|_| {
            format!("an attach names a context as <name>@<version>: {stored} does not")
        })?;
    }
    let names = crate::context::names(&attach.contexts);
    for pair in names.windows(2) {
        if pair[0] == pair[1] {
            return Err(format!(
                "an attach names each context once: {} is named twice",
                pair[0]
            ));
        }
        if pair[0] > pair[1] {
            return Err(format!(
                "an attach names its contexts in the order of their names: {} comes before {}",
                pair[1], pair[0]
            ));
        }
    }
    for name in &attach.repositories {
        repository::check_name(name)?;
    }
    for pair in attach.repositories.windows(2) {
        if pair[0] == pair[1] {
            return Err(format!(
                "an attach names each repository once: {} is named twice",
                pair[0]
            ));
        }
        if pair[0] > pair[1] {
            return Err(format!(
                "an attach names its repositories in order: {} comes before {}",
                pair[1], pair[0]
            ));
        }
    }
    Ok(())
}

/// The repositories an attachment names.
pub fn repositories(attach: Option<&Attach>) -> &[String] {
    attach.map_or(&[], |attach| attach.repositories.as_slice())
}

/// The contexts an attachment names, each `<name>@<version>`.
pub fn contexts(attach: Option<&Attach>) -> &[String] {
    attach.map_or(&[], |attach| attach.contexts.as_slice())
}

/// Whether two bindings are the same: the same repositories, and the
/// same contexts by name, whatever version of each they meant.
pub fn same_binding(repositories: &[String], contexts: &[String], attach: Option<&Attach>) -> bool {
    repositories == self::repositories(attach)
        && crate::context::names(contexts) == crate::context::names(self::contexts(attach))
}

fn registered_key(key: &str) -> Result<PublicKey, String> {
    PublicKey::from_openssh(key)
        .map_err(|error| format!("its key is not an OpenSSH public key: {error}"))
}

/// A person's entry: signed by a key that they hold at its place, one
/// that a counted entry before it registered or added to them and none
/// removed, or, for the store's first entry, by the key it registers
/// (a-persons-act-counts-only-by-a-key-they-held-at-its-place).
fn check_person(
    state: &State,
    entry: &Entry,
    name: &str,
    signed: &str,
    proof: Proof<'_>,
) -> Result<(), String> {
    let unsigned = match &entry.act {
        Act::Noted { .. } if entry.rules < READS => Some("a note"),
        Act::Noted { .. } if matches!(proof, Proof::Unsigned) => {
            return Err("a note is signed by the person's key".to_owned());
        }
        Act::Withdrawn { .. } => Some("a withdrawal"),
        Act::Sent { .. } if entry.rules < SENDS => {
            return Err(format!(
                "a send comes with rule set {SENDS}: this one is of rule set {}",
                entry.rules
            ));
        }
        Act::Sent { .. } => Some("a send"),
        Act::Other { .. } => Some("another tool's entry"),
        _ => None,
    };
    if let Some(act) = unsigned {
        // A withdrawal binds nothing: it is the person's name and no
        // signature, as a note of rule set 0 or 1 is. So is another
        // tool's entry of a person.
        if !state.persons.contains_key(name) {
            return Err(format!("no person {name} is registered"));
        }
        return match proof {
            Proof::Unsigned => Ok(()),
            _ => Err(format!("{act} carries the person's name and no signature")),
        };
    }
    let keys = if state.persons.is_empty() {
        match &entry.act {
            Act::Registered { person, key, owner } if person == name && *owner => {
                vec![registered_key(key)?]
            }
            _ => return Err(
                "a store's first entry registers its first owner, signed by the key it registers"
                    .to_owned(),
            ),
        }
    } else {
        match state.persons.get(name) {
            Some(person) => person.held().map(|held| held.key.clone()).collect(),
            None => return Err(format!("no person {name} is registered")),
        }
    };
    match proof {
        Proof::Unsigned => Err("a person's act needs their signature".to_owned()),
        Proof::ToBeSigned(signer) if keys.iter().any(|key| key.key_data() == signer.key_data()) => {
            Ok(())
        }
        Proof::ToBeSigned(_) => Err(format!("the key is not the one registered to {name}")),
        Proof::Signed(signature) => {
            passkey_in_its_rule_set(entry, signature)?;
            let signer = sign::signing_key(signature);
            let held = signer
                .as_ref()
                .and_then(|signer| keys.iter().find(|key| key.key_data() == signer.key_data()));
            match (held, signer) {
                (Some(key), _) => sign::verify(key, signed.as_bytes(), signature),
                (None, Some(signer)) => Err(not_held_words(state, name, &signer)),
                // No key reads from the signature: the words of its check.
                (None, None) => sign::verify(&keys[0], signed.as_bytes(), signature),
            }
        }
    }
}

/// Why `signer`'s signature of `name`'s act counts for nothing, where
/// `name` does not hold `signer` at the act's place: removed from them,
/// another person's, or registered to no one.
fn not_held_words(state: &State, name: &str, signer: &PublicKey) -> String {
    let removed = state
        .persons
        .get(name)
        .and_then(|person| person.key_of(signer))
        .and_then(|held| held.removed_in);
    if let Some(removed) = removed {
        return format!("it is signed by a key removed from {name} by entry {removed}");
    }
    match state.key_holder(signer) {
        Some((other, _)) => format!("it is signed by {}'s key, not {name}'s", other.name),
        None => "its key is not registered".to_owned(),
    }
}

/// The person whose key signed `entry`, where its actor is a person and
/// `signature` verifies over `signed` by a key that they hold before it,
/// or, for the store's first entry, by the key it registers: whether or
/// not the entry counts.
pub fn signed_by(
    state: &State,
    entry: &Entry,
    signed: &str,
    signature: Option<&str>,
) -> Option<String> {
    let (Actor::Person(name), Some(signature)) = (&entry.actor, signature) else {
        return None;
    };
    let key = match state.persons.get(name) {
        Some(person) => {
            let signer = sign::signing_key(signature)?;
            person.held().find(|held| held.is(&signer))?.key.clone()
        }
        None => match &entry.act {
            Act::Registered { person, key, owner }
                if state.persons.is_empty() && person == name && *owner =>
            {
                registered_key(key).ok()?
            }
            _ => return None,
        },
    };
    passkey_in_its_rule_set(entry, signature).ok()?;
    sign::verify(&key, signed.as_bytes(), signature)
        .ok()
        .map(|()| name.clone())
}

/// Refuses a passkey's signature on an entry of a rule set before
/// [`PASSKEYS`], read from the signature's form before it is verified.
fn passkey_in_its_rule_set(entry: &Entry, signature: &str) -> Result<(), String> {
    if entry.rules < PASSKEYS && sign::form(signature) == sign::Form::Passkey {
        return Err(format!(
            "a passkey's signature comes with rule set {PASSKEYS}"
        ));
    }
    Ok(())
}

/// An agent's entry: unsigned, a proposal, naming its provenance.
fn check_agent(act: &Act, provenance: &str, proof: Proof<'_>) -> Result<(), String> {
    if !matches!(proof, Proof::Unsigned) {
        return Err("an agent's entry carries no signature".to_owned());
    }
    if let Some(why) = crate::intent::agents_act(act) {
        return Err(why.to_owned());
    }
    let what = match act {
        Act::Proposed { .. } | Act::IntentProposed { .. } => "proposal",
        Act::Withdrawn { .. } => "withdrawal",
        Act::Other { .. } => "entry",
        Act::Recorded { .. } => "change record",
        Act::Accepted { .. } => {
            return Err("only a person accepts: a person's act needs their signature".to_owned())
        }
        Act::Rejected { .. } => {
            return Err("only a person rejects: a person's act needs their signature".to_owned())
        }
        Act::Registered { .. } => {
            return Err(
                "only an owner registers a person: a person's act needs their signature".to_owned(),
            )
        }
        Act::Repository { .. } => {
            return Err(
                "only an owner sets a repository: a person's act needs their signature".to_owned(),
            )
        }
        Act::KeyAdded { .. } => {
            return Err(
                "only an owner adds a key to a person: a person's act needs their signature"
                    .to_owned(),
            )
        }
        Act::KeyRemoved { .. } => {
            return Err(
                "only an owner removes a person's key: a person's act needs their signature"
                    .to_owned(),
            )
        }
        Act::PrivateNameAdded { .. } => {
            return Err(
                "only an owner adds a name to the drive's private list: a person's act needs their signature"
                    .to_owned(),
            )
        }
        Act::PrivateNameRemoved { .. } => {
            return Err(
                "only an owner removes a name from the drive's private list: a person's act needs their signature"
                    .to_owned(),
            )
        }
        Act::Noted { .. } => return Err("only a person writes a note".to_owned()),
        Act::Sent { .. } => return Err("only a person sends notes".to_owned()),
        Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => unreachable!("an agent's act on an intent is refused above"),
        Act::Approved { .. } => {
            return Err(
                "only a person approves a plan: a person's act needs their signature".to_owned(),
            )
        }
    };
    if provenance.trim().is_empty() {
        return Err(format!(
            "an agent's {what} names its provenance, with --provenance"
        ));
    }
    Ok(())
}

fn actor_name(actor: &Actor) -> Option<&str> {
    match actor {
        Actor::Person(name) => Some(name),
        Actor::Agent { .. } => None,
    }
}

/// The act's own rules, against the state built so far.
fn check_act(state: &State, entry: &Entry) -> Result<Verdict, String> {
    match &entry.act {
        Act::Registered { person, key, owner } => {
            check_registration(state, &entry.actor, person, key, *owner)
        }
        Act::KeyAdded { person, key } => check_key_added(state, entry, person, key),
        Act::KeyRemoved { person, key } => check_key_removed(state, entry, person, key),
        Act::PrivateNameAdded { name } => check_private_name_added(state, entry, name),
        Act::PrivateNameRemoved { name } => check_private_name_removed(state, entry, name),
        Act::Proposed {
            claim,
            imported,
            attach,
        } => {
            if let Some(imported) = imported {
                check_imported(state, claim, imported)?;
            }
            crate::intent::check_claim_intents(state, &claim.intents)?;
            check_proposal(state, claim, attach.as_ref(), entry.rules)
        }
        Act::Accepted { versions } => {
            let accepter = actor_name(&entry.actor).unwrap_or_default();
            check_accepts(state, accepter, versions, entry.rules)
        }
        Act::Rejected {
            versions, round, ..
        } => {
            if let Some(round) = round {
                if entry.rules < ROUNDS {
                    return Err(format!(
                        "a reject says its round, {}, from rule set {ROUNDS}: this one is of rule set {}",
                        round.as_str(),
                        entry.rules
                    ));
                }
            }
            let rejecter = actor_name(&entry.actor).unwrap_or_default();
            let mut verdicts = Vec::with_capacity(versions.len());
            for named in versions {
                verdicts.push(
                    check_reject(state, &named.name, &named.version, rejecter, entry.rules)
                        .map_err(|why| naming(&named.name, &named.version, why))?,
                );
            }
            check_sent_back(
                state,
                versions,
                round.as_ref().map_or(&[][..], Round::notes),
            )?;
            whole("reject", "rejected", versions, &verdicts)
        }
        Act::Withdrawn { versions, .. } => {
            let mut verdicts = Vec::with_capacity(versions.len());
            for named in versions {
                verdicts.push(
                    check_withdraw(state, &named.name, &named.version, &entry.actor)
                        .map_err(|why| naming(&named.name, &named.version, why))?,
                );
            }
            whole("withdrawal", "withdrawn", versions, &verdicts)
        }
        Act::Repository {
            name,
            remote,
            session,
        } => check_repository(state, &entry.actor, name, remote, *session),
        Act::Noted {
            name,
            version,
            paragraph,
            fingerprint,
            words,
            selected,
        } => {
            let person = actor_name(&entry.actor).unwrap_or_default();
            let meant = Meant {
                name,
                version,
                paragraph: *paragraph,
                fingerprint,
                selected: selected.as_ref(),
            };
            check_note(state, &meant, words, person, entry.rules)
        }
        Act::Sent { notes } => {
            let person = actor_name(&entry.actor).unwrap_or_default();
            check_sent(state, person, notes)
        }
        // Boom judges another tool's entry by its form, its actor and its
        // links alone, checked before.
        Act::Other { .. } => Ok(Verdict::Counts),
        Act::Approved {
            plan,
            links,
            covers,
            ..
        } => check_approval(state, plan, links, covers),
        Act::Recorded { change, .. } => check_recorded(state, change),
        Act::IntentProposed { .. }
        | Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => crate::intent::check(state, entry),
    }
}

/// One accept of `versions` by `accepter`, judged whole: each version
/// counts, or each is accepted already by this person and the act
/// repeats.
fn check_accepts(
    state: &State,
    accepter: &str,
    versions: &[crate::entry::Named],
    rules: u32,
) -> Result<Verdict, String> {
    check_supersessions_of(state, versions)?;
    let mut verdicts = Vec::with_capacity(versions.len());
    let mut claims: Vec<Key> = Vec::with_capacity(versions.len());
    for named in versions {
        if let Some(claim) = state.holding(&named.name, &named.version) {
            if claims.contains(&claim.key()) {
                return Err(format!(
                    "an accept names each claim one time: it names two versions of {}",
                    named.name
                ));
            }
            claims.push(claim.key());
        }
        verdicts.push(
            check_accept(state, &named.name, &named.version, accepter, rules)
                .map_err(|why| naming(&named.name, &named.version, why))?,
        );
    }
    whole("accept", "accepted", versions, &verdicts)
}

/// The judge's own check of an accept of `versions` by the person
/// `accepter`, under the rules this boom writes, before the key signs it:
/// its form and its act, the person's signature aside. A view asks it of
/// a batch before it gives the batch's command, so that it gives only a
/// command that the accept takes
/// (boom-gives-only-an-accept-command-that-the-judge-takes). Answers why
/// the judge refuses it.
pub fn check_accepted(
    state: &State,
    accepter: &str,
    versions: &[crate::entry::Named],
) -> Result<Verdict, String> {
    let act = Act::Accepted {
        versions: versions.to_vec(),
    };
    check_form(&act)?;
    check_accepts(state, accepter, versions, RULES)
}

/// The supersessions of one accept: no version it names supersedes a
/// claim of which it names a version too, and no two versions it names
/// supersede one claim, since the accept of a version that supersedes
/// takes the claim it names out of force. Each version is judged
/// against the state before the entry, so an accept of both would take
/// out of force a version that the person did not name.
fn check_supersessions_of(state: &State, versions: &[crate::entry::Named]) -> Result<(), String> {
    let mut superseding: Vec<(&crate::entry::Named, &str, &str)> = Vec::new();
    for named in versions {
        let Some(supersession) = state
            .holding(&named.name, &named.version)
            .and_then(|claim| claim.version(&named.version))
            .and_then(|version| version.proposal.supersedes.as_ref())
        else {
            continue;
        };
        let Ok((target, meant)) = claim::edge(&supersession.claim) else {
            continue;
        };
        if let Some((other, _, _)) = superseding.iter().find(|(_, named, _)| *named == target) {
            return Err(format!(
                "{}@{} and {}@{} each supersede {target}: an accept takes one version that supersedes a claim",
                other.name, other.version, named.name, named.version
            ));
        }
        superseding.push((named, target, meant));
    }
    for (named, target, meant) in &superseding {
        if let Some(also) = versions.iter().find(|also| also.name == *target) {
            return Err(format!(
                "{}@{} supersedes {target}@{meant}, and the accept names {}@{} too: an accept takes a claim, or the version that supersedes it, and not both",
                named.name, named.version, also.name, also.version
            ));
        }
    }
    Ok(())
}

/// The verdict of one act on several versions, judged whole: it counts
/// where each version counts, and repeats where each repeats; a mix of
/// the two is refused, naming the first version that repeats.
fn whole(
    act: &str,
    done: &str,
    versions: &[crate::entry::Named],
    verdicts: &[Verdict],
) -> Result<Verdict, String> {
    match verdicts {
        [Verdict::Repeats(seq), rest @ ..]
            if rest.iter().all(|v| matches!(v, Verdict::Repeats(_))) =>
        {
            Ok(Verdict::Repeats(*seq))
        }
        _ => match versions
            .iter()
            .zip(verdicts)
            .find(|(_, verdict)| matches!(verdict, Verdict::Repeats(_)))
        {
            Some((named, _)) => Err(format!(
                "{}@{} is {done} already: an {act} of several versions names only versions that wait",
                named.name, named.version
            )),
            None => Ok(Verdict::Counts),
        },
    }
}

/// What a note names: a version of a claim, one of its paragraphs by its
/// number and its fingerprint, and the words selected in it, where it
/// holds some.
struct Meant<'a> {
    name: &'a str,
    version: &'a str,
    paragraph: u64,
    fingerprint: &'a str,
    selected: Option<&'a Selected>,
}

/// A note: on a version of a claim, of a narrative alone before rule set
/// 5, on a paragraph it has with that paragraph's fingerprint, its
/// statement as paragraph 0 from rule set 5 and a paragraph of a body
/// that the store holds; with the words selected in it, from rule set 5,
/// where they are words that the paragraph holds with 32 characters or
/// fewer before and after them; the same note again, a repeat
/// (a-note-is-on-a-paragraph-of-any-claims-version).
fn check_note(
    state: &State,
    meant: &Meant<'_>,
    words: &str,
    person: &str,
    rules: u32,
) -> Result<Verdict, String> {
    let Meant {
        name,
        version,
        paragraph,
        fingerprint,
        selected,
    } = *meant;
    let (claim, found) = find(state, name, version)?;
    if rules < ANY_CLAIM {
        if claim.kind != Kind::Narrative {
            return Err(format!(
                "a note of rule set {rules} is on a paragraph of a narrative's body: {name} is {} {}",
                claim::article(claim.kind),
                claim.kind.as_str()
            ));
        }
        if paragraph == 0 {
            return Err(format!(
                "a note of rule set {rules} is on a paragraph of a narrative's body, from 1: paragraph 0 is the statement of {name}@{version}"
            ));
        }
        if selected.is_some() {
            return Err(format!(
                "a note holds selected words from rule set {ANY_CLAIM}: this one is of rule set {rules}"
            ));
        }
    }
    let (held_fingerprint, held_words) = if paragraph == 0 {
        let statement = &found.proposal.statement;
        (
            crate::narrative::statement_fingerprint(statement),
            crate::narrative::one_space(statement),
        )
    } else {
        let paragraphs: &[crate::narrative::Held] = match found.proposal.body.as_deref() {
            None => &[],
            Some(body) => state
                .paragraphs
                .get(body)
                .ok_or_else(|| format!("the store does not hold the body of {name}@{version}"))?,
        };
        let Some(held) = usize::try_from(paragraph - 1)
            .ok()
            .and_then(|at| paragraphs.get(at))
        else {
            return Err(format!(
                "{name}@{version} has {}: it has no paragraph {paragraph}",
                version_paragraphs_words(paragraphs.len())
            ));
        };
        (held.fingerprint.clone(), held.words.clone())
    };
    if held_fingerprint != fingerprint {
        return Err(format!(
            "paragraph {paragraph} of {name}@{version} has the fingerprint {held_fingerprint}, not {fingerprint}"
        ));
    }
    if let Some(selected) = selected {
        let place = format!("paragraph {paragraph} of {name}@{version}");
        check_selected(selected, &held_words, &place)?;
    }
    let note = crate::narrative::note_name(name, version, paragraph, words, person, selected);
    if let Some(written) = state.notes.get(&note) {
        return Ok(Verdict::Repeats(written.noted_in));
    }
    Ok(Verdict::Counts)
}

/// The form of words selected in a paragraph: words that are not empty,
/// with 32 characters or fewer before and after them.
fn check_selected_form(selected: &Selected) -> Result<(), String> {
    if selected.words.trim().is_empty() {
        return Err("selected words hold one word or more: these are empty".to_owned());
    }
    for (side, words) in [("before", &selected.before), ("after", &selected.after)] {
        let count = words.chars().count();
        if count > crate::narrative::AROUND {
            return Err(format!(
                "the words {side} selected words hold {} characters or fewer: these hold {count}",
                crate::narrative::AROUND
            ));
        }
    }
    Ok(())
}

/// Words selected in `place`, a paragraph whose words are `held`: words
/// that the paragraph holds with the words before and after them.
fn check_selected(selected: &Selected, held: &str, place: &str) -> Result<(), String> {
    if !crate::narrative::holds(held, selected) {
        return Err(format!(
            "{place} does not hold the selected words {:?}, with {:?} before them and {:?} after them",
            selected.words, selected.before, selected.after
        ));
    }
    Ok(())
}

/// `n paragraphs`, or `1 paragraph`.
pub fn paragraphs_words(count: usize) -> String {
    if count == 1 {
        "1 paragraph".to_owned()
    } else {
        format!("{count} paragraphs")
    }
}

/// `n notes`, or `1 note`.
pub fn notes_words(count: usize) -> String {
    if count == 1 {
        "1 note".to_owned()
    } else {
        format!("{count} notes")
    }
}

/// What paragraphs a version has: `its statement, paragraph 0, and n
/// paragraphs`, or `its statement, paragraph 0, alone` where it has no
/// body.
pub fn version_paragraphs_words(count: usize) -> String {
    if count == 0 {
        "its statement, paragraph 0, alone".to_owned()
    } else {
        format!(
            "its statement, paragraph 0, and {}",
            paragraphs_words(count)
        )
    }
}

/// A repository's settings: an owner's act; a remote no other repository
/// has; the settings it holds already, a repeat.
fn check_repository(
    state: &State,
    actor: &Actor,
    name: &str,
    remote: &str,
    session: bool,
) -> Result<Verdict, String> {
    let owner = actor_name(actor).and_then(|name| state.persons.get(name));
    if !owner.is_some_and(|owner| owner.owner) {
        return Err("only an owner sets a repository".to_owned());
    }
    if let Some(other) = state
        .repositories
        .values()
        .find(|other| other.remote == remote && other.name != name)
    {
        return Err(format!(
            "the remote {remote} is the remote of {}",
            other.name
        ));
    }
    if let Some(set) = state.repositories.get(name) {
        if set.remote == remote && set.session == session {
            return Ok(Verdict::Repeats(set.set_in));
        }
    }
    Ok(Verdict::Counts)
}

/// An owner's add of `key` to `person`, from rule set [`KEYS`]: a person
/// that the store registers, and a key that no one holds and no entry
/// removed; the key they hold already, a repeat
/// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
fn check_key_added(
    state: &State,
    entry: &Entry,
    person: &str,
    key: &str,
) -> Result<Verdict, String> {
    if entry.rules < KEYS {
        return Err(format!(
            "adding a key comes with rule set {KEYS}: this one is of rule set {}",
            entry.rules
        ));
    }
    let key = registered_key(key)?;
    let owner = actor_name(&entry.actor).and_then(|name| state.persons.get(name));
    if !owner.is_some_and(|owner| owner.owner) {
        return Err("only an owner adds a key to a person".to_owned());
    }
    let Some(registered) = state.persons.get(person) else {
        return Err(format!("no person {person} is registered"));
    };
    if let Some(held) = registered
        .key_of(&key)
        .filter(|held| held.removed_in.is_none())
    {
        return Ok(Verdict::Repeats(held.added_in));
    }
    check_key_free(state, &key)?;
    Ok(Verdict::Counts)
}

/// An owner's removal of `person`'s `key`, from rule set [`KEYS`]: a key
/// that the person holds, and another that they hold beside it; a key
/// removed from them already, a repeat
/// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
fn check_key_removed(
    state: &State,
    entry: &Entry,
    person: &str,
    key: &str,
) -> Result<Verdict, String> {
    if entry.rules < KEYS {
        return Err(format!(
            "removing a key comes with rule set {KEYS}: this one is of rule set {}",
            entry.rules
        ));
    }
    let key = registered_key(key)?;
    let owner = actor_name(&entry.actor).and_then(|name| state.persons.get(name));
    if !owner.is_some_and(|owner| owner.owner) {
        return Err("only an owner removes a person's key".to_owned());
    }
    let Some(registered) = state.persons.get(person) else {
        return Err(format!("no person {person} is registered"));
    };
    match registered.key_of(&key) {
        Some(HeldKey {
            removed_in: Some(removed),
            ..
        }) => return Ok(Verdict::Repeats(*removed)),
        Some(_) => {}
        None => return Err(format!("{person} holds no such key")),
    }
    if !registered.held().any(|held| !held.is(&key)) {
        return Err(format!(
            "{person} holds no other key, and a person holds one key at least"
        ));
    }
    Ok(Verdict::Counts)
}

/// An owner's add of `name` to the drive's private list, from rule set
/// [`PRIVATE_NAMES`]; a name that the list holds, a repeat of the entry
/// that added it (boom-refuses-a-version-that-names-a-private-name). No
/// word of a refusal names the name.
fn check_private_name_added(state: &State, entry: &Entry, name: &str) -> Result<Verdict, String> {
    if entry.rules < PRIVATE_NAMES {
        return Err(format!(
            "adding a private name comes with rule set {PRIVATE_NAMES}: this one is of rule set {}",
            entry.rules
        ));
    }
    let form = private_name(name)?;
    let owner = actor_name(&entry.actor).and_then(|name| state.persons.get(name));
    if !owner.is_some_and(|owner| owner.owner) {
        return Err("only an owner adds a name to the drive's private list".to_owned());
    }
    match state.private_names.get(&form) {
        Some(PrivateName {
            added_in,
            removed_in: None,
        }) => Ok(Verdict::Repeats(*added_in)),
        _ => Ok(Verdict::Counts),
    }
}

/// An owner's removal of `name` from the drive's private list, from rule
/// set [`PRIVATE_NAMES`]: a name that the list holds; a name that an entry
/// removed, and that none added again, a repeat of the entry that removed
/// it (boom-refuses-a-version-that-names-a-private-name). No word of a
/// refusal names the name.
fn check_private_name_removed(state: &State, entry: &Entry, name: &str) -> Result<Verdict, String> {
    if entry.rules < PRIVATE_NAMES {
        return Err(format!(
            "removing a private name comes with rule set {PRIVATE_NAMES}: this one is of rule set {}",
            entry.rules
        ));
    }
    let form = private_name(name)?;
    let owner = actor_name(&entry.actor).and_then(|name| state.persons.get(name));
    if !owner.is_some_and(|owner| owner.owner) {
        return Err("only an owner removes a name from the drive's private list".to_owned());
    }
    match state.private_names.get(&form) {
        Some(PrivateName {
            removed_in: Some(removed),
            ..
        }) => Ok(Verdict::Repeats(*removed)),
        Some(_) => Ok(Verdict::Counts),
        None => Err("the drive's private list holds no such name".to_owned()),
    }
}

fn check_registration(
    state: &State,
    actor: &Actor,
    person: &str,
    key: &str,
    owner: bool,
) -> Result<Verdict, String> {
    let key = registered_key(key)?;
    if state.persons.is_empty() {
        // The first owner registers themselves (check_person).
        return Ok(Verdict::Counts);
    }
    let registrar = actor_name(actor).and_then(|name| state.persons.get(name));
    if !registrar.is_some_and(|registrar| registrar.owner) {
        return Err("only an owner registers a person".to_owned());
    }
    if let Some(registered) = state.persons.get(person) {
        // A repeat registers them with the key of their registration,
        // which they still hold.
        let first = registered.registration_key();
        if first.is(&key) && first.removed_in.is_none() {
            if registered.owner == owner {
                return Ok(Verdict::Repeats(registered.registered_in));
            }
            return Err(format!(
                "{person} is registered already, by entry {}",
                registered.registered_in
            ));
        }
        return Err(format!(
            "{person} is registered already, by entry {}; boom key add adds a key to them",
            registered.registered_in
        ));
    }
    check_key_free(state, &key)?;
    Ok(Verdict::Counts)
}

/// A key that no person holds, and that no entry removed from a person: a
/// removed key is one that a person lost, or that someone else may hold
/// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
fn check_key_free(state: &State, key: &PublicKey) -> Result<(), String> {
    match state.key_holder(key) {
        Some((other, HeldKey {
            removed_in: Some(removed),
            ..
        })) => Err(format!(
            "that key was removed from {} by entry {removed}, and boom never registers a removed key again",
            other.name
        )),
        Some((other, _)) => Err(format!("that key is registered to {}", other.name)),
        None => Ok(()),
    }
}

fn check_proposal(
    state: &State,
    proposal: &Proposal,
    attach: Option<&Attach>,
    rules: u32,
) -> Result<Verdict, String> {
    let name = &proposal.name;
    check_images(proposal, rules)?;
    if let Some(held) = state.holding(name, &proposal.version) {
        // The same version under the same attachment is a repeat; under
        // another, a move, which no proposal makes
        // (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds).
        let version = held
            .version(&proposal.version)
            .expect("the claim holds the version");
        if same_binding(&version.repositories, &version.contexts, attach) {
            return Ok(Verdict::Repeats(version.proposed_in));
        }
        return Err(format!(
            "{name}@{} is attached to {}; a version's attachment does not move",
            proposal.version,
            crate::context::binds_words(&version.repositories, &version.contexts)
        ));
    }
    // Each context it binds is a version of a context of the store.
    for stored in contexts(attach) {
        let (target, version) = claim::edge(stored)?;
        let (context, _) =
            find(state, target, version).map_err(|why| format!("--context {stored}: {why}"))?;
        if context.kind != Kind::Context {
            return Err(format!(
                "{target} is not a context: it is {} {}",
                claim::article(context.kind),
                context.kind.as_str()
            ));
        }
    }
    // One name space, except that a word has a term in each repository.
    if let Some(other) = state
        .named(name)
        .into_iter()
        .find(|claim| claim.kind != proposal.kind)
    {
        return Err(format!(
            "the name {name} is taken by the {} {name}",
            other.kind.as_str()
        ));
    }
    let term = (proposal.kind == Kind::Term)
        .then(|| repositories(attach).first().map(String::as_str))
        .flatten();
    let claim = state.claims.get(&key(name, term));
    match (&proposal.base, claim) {
        (Some(base), Some(claim)) if claim.version(base).is_some() => {
            // A draft has one line: a draft that a newer draft
            // superseded is not amended again
            // (a-new-draft-replaces-the-one-before).
            if let Some(newer) = claim.newer_draft(base).filter(|_| rules >= ONE_DRAFT_LINE) {
                let newer = &newer.proposal.version;
                return Err(format!(
                    "{name}@{base} is superseded by the newer draft {name}@{newer}: amend that draft, with --amends {newer}"
                ));
            }
        }
        (Some(base), _) => {
            if let Some(other) = state
                .holding(name, base)
                .filter(|other| proposal.kind == Kind::Term && other.kind == Kind::Term)
            {
                return Err(format!(
                    "the term {name}@{base} binds {}, and a term amends a version of its own binding, not {}",
                    binding_words(other.repository.as_deref()),
                    binding_words(term)
                ));
            }
            return Err(format!("the claim {name} has no version {base}"));
        }
        (
            None,
            Some(Claim {
                standing: Some(standing),
                ..
            }),
        ) => {
            return Err(format!(
                "{name}@{standing} is accepted: amend it, with --amends {standing}"
            ))
        }
        (None, _) => {}
    }
    // Each edge to a claim names a version the store holds.
    let cause: Vec<String> = proposal.cause.iter().cloned().collect();
    for (flag, edges) in [
        ("source", &proposal.source),
        ("changes", &proposal.changes),
        ("includes", &proposal.includes),
        ("cause", &cause),
    ] {
        for stored in edges {
            let (target, version) = claim::edge(stored)?;
            let (found, _) =
                find(state, target, version).map_err(|why| format!("--{flag} {stored}: {why}"))?;
            if flag == "includes" && found.kind == Kind::Narrative {
                return Err(format!(
                    "a narrative includes claims of other kinds: --includes {stored} names a narrative"
                ));
            }
        }
    }
    if let Some(supersession) = &proposal.supersedes {
        check_superseded(state, &supersession.claim)?;
    }
    if proposal.kind == Kind::Narrative && rules >= ONE_LEVEL {
        check_level(proposal, attach)?;
    }
    if proposal.kind == Kind::Narrative || rules >= ANY_CLAIM {
        check_answers(state, proposal, claim.map(Claim::key))?;
    } else if !proposal.answers.is_empty() {
        return Err(format!(
            "only a narrative answers notes under rule set {rules}: {name} is {} {}",
            claim::article(proposal.kind),
            proposal.kind.as_str()
        ));
    }
    if proposal.kind == Kind::Outline {
        check_outline(state, proposal, attach)?;
    }
    Ok(Verdict::Counts)
}

/// Only a narrative's version names images, from rule set 3
/// (a-narratives-version-names-its-images).
fn check_images(proposal: &Proposal, rules: u32) -> Result<(), String> {
    if proposal.images.is_empty() {
        return Ok(());
    }
    if rules < IMAGES {
        return Err(format!(
            "a version names images from rule set {IMAGES}: {}@{} is of rule set {rules}",
            proposal.name, proposal.version
        ));
    }
    if proposal.kind != Kind::Narrative {
        return Err(format!(
            "only a narrative names images: {} is {} {}",
            proposal.name,
            claim::article(proposal.kind),
            proposal.kind.as_str()
        ));
    }
    Ok(())
}

/// The version that a version supersedes, `stored`: a version of an
/// invariant, a decision or an assumption that the store holds, and the
/// accepted version of its claim. No entry before this rule holds the
/// field it reads, so it holds under rule set 1.
fn check_superseded(state: &State, stored: &str) -> Result<(), String> {
    let (target, version) = claim::edge(stored)?;
    let (found, _) =
        find(state, target, version).map_err(|why| format!("it supersedes {stored}: {why}"))?;
    if !claim::supersedes_kind(found.kind) {
        return Err(format!(
            "{}: {target} is {} {}",
            claim::SUPERSEDED_KINDS,
            claim::article(found.kind),
            found.kind.as_str()
        ));
    }
    match found.standing.as_deref() {
        Some(standing) if standing == version => Ok(()),
        Some(standing) => Err(format!(
            "a version supersedes the accepted version of a claim: {target}@{standing} is accepted, not {stored}"
        )),
        None => Err(format!(
            "a version supersedes the accepted version of a claim: {target} has no accepted version"
        )),
    }
}

/// A narrative binds one level: the whole system, one repository or one
/// context.
fn check_level(proposal: &Proposal, attach: Option<&Attach>) -> Result<(), String> {
    let bound = repositories(attach).len() + contexts(attach).len();
    if bound > 1 {
        let attach = attach.expect("a narrative that binds two binds something");
        return Err(format!(
            "a narrative binds one level, the whole system, one repository or one context: {} binds {}",
            proposal.name,
            crate::context::binds_words(&attach.repositories, &attach.contexts)
        ));
    }
    Ok(())
}

/// An outline: it binds the whole system, each narrative it holds is a
/// narrative of the store, and a first version of a book's outline waits
/// until no other outline of the view `book` has a version that is not
/// rejected, so a store has one book.
fn check_outline(
    state: &State,
    proposal: &Proposal,
    attach: Option<&Attach>,
) -> Result<(), String> {
    if let Some(attach) = attach {
        return Err(format!(
            "an outline binds the whole system: {} binds {}",
            proposal.name,
            crate::context::binds_words(&attach.repositories, &attach.contexts)
        ));
    }
    for stored in &proposal.narratives {
        let (target, version) = claim::edge(stored)?;
        let (found, _) =
            find(state, target, version).map_err(|why| format!("--narrative {stored}: {why}"))?;
        if found.kind != Kind::Narrative {
            return Err(format!(
                "an outline holds narratives: --narrative {stored} names {} {}",
                claim::article(found.kind),
                found.kind.as_str()
            ));
        }
    }
    if proposal.base.is_none() && proposal.view.as_deref() == Some(claim::BOOK) {
        if let Some(other) = state.claims.values().find(|other| {
            other.kind == Kind::Outline
                && other.name != proposal.name
                && other.versions.iter().any(|version| {
                    !matches!(version.status, Status::Rejected | Status::Withdrawn)
                        && version.proposal.view.as_deref() == Some(claim::BOOK)
                })
        }) {
            return Err(format!(
                "a store has one design book, and the outline {} is its outline: amend it, or reject each of its versions first",
                other.name
            ));
        }
    }
    Ok(())
}

/// The answers of a new version of a claim: one to each open note of the
/// claim, and none to a note that does not exist, is of another claim or
/// is not open. A note stays open until a version answers it. `claim` is
/// the key of the claim that the version is of, where the store holds it:
/// a term's notes are those of its repository.
fn check_answers(state: &State, proposal: &Proposal, claim: Option<Key>) -> Result<(), String> {
    let name = &proposal.name;
    let of_claim = |note: &Note| {
        claim.is_some() && state.holding(&note.claim, &note.version).map(Claim::key) == claim
    };
    for answer in &proposal.answers {
        let Some(note) = state.notes.get(&answer.note) else {
            return Err(format!(
                "--answers {}: no note has the name {}",
                answer.note, answer.note
            ));
        };
        if !of_claim(note) {
            return Err(format!(
                "--answers {}: the note {} is on {}@{}, not on {name}",
                answer.note, answer.note, note.claim, note.version
            ));
        }
        if let Some((version, _)) = state.answer_of(note) {
            return Err(format!(
                "--answers {}: the note {} is not open: {name}@{} answers it",
                answer.note, answer.note, version.proposal.version
            ));
        }
    }
    let left: Vec<String> = state
        .open_notes(name)
        .into_iter()
        .filter(|note| of_claim(note))
        .filter(|note| {
            !proposal
                .answers
                .iter()
                .any(|answer| answer.note == note.name)
        })
        .map(|note| {
            format!(
                "note {} on paragraph {} of {name}@{} ({}): {:?}",
                note.name, note.paragraph, note.version, note.person, note.words
            )
        })
        .collect();
    if !left.is_empty() {
        return Err(format!(
            "a new version of {name} answers each open note, with --answers <note>=<words>; it leaves open {}",
            left.join("; ")
        ));
    }
    Ok(())
}

/// The rules an imported proposal is held to, after those every
/// proposal keeps
/// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts):
/// its record read once, its name held by no claim, and a decision's
/// number held by no other claim that came in with it. A record that
/// came in before as this version passes, for `check_proposal` to
/// answer as a repeat where its attachment is the same.
fn check_imported(state: &State, proposal: &Proposal, imported: &Imported) -> Result<(), String> {
    let name = &proposal.name;
    let versions = || {
        state.claims.values().flat_map(|claim| {
            claim
                .versions
                .iter()
                .filter_map(move |version| Some((claim, version, version.imported.as_ref()?)))
        })
    };
    if let Some((claim, version, _)) =
        versions().find(|(_, _, from)| from.source() == imported.source())
    {
        if &claim.name == name && version.proposal.version == proposal.version {
            return Ok(());
        }
        let held = &version.proposal.version;
        return Err(format!(
            "{} came in as {}@{held}: boom keeps the record now and never takes its file again as the record; amend that version, with boom propose --amends {held}",
            imported.named(),
            claim.name,
        ));
    }
    if let Some(claim) = state.named(name).first().copied() {
        return Err(format!(
            "the name {name} is held by the {} {name}: name {} otherwise in its draft",
            claim.kind.as_str(),
            imported.named(),
        ));
    }
    if let (Form::Madr, Some(number)) = (imported.form, &imported.legacy) {
        if let Some((claim, _, from)) = versions()
            .find(|(_, _, from)| from.form == Form::Madr && from.legacy.as_ref() == Some(number))
        {
            return Err(format!(
                "the number {number} of {} is held by the {} {}, which came in with it from {}",
                imported.named(),
                claim.kind.as_str(),
                claim.name,
                from.named(),
            ));
        }
    }
    Ok(())
}

fn find<'a>(
    state: &'a State,
    name: &str,
    version: &str,
) -> Result<(&'a Claim, &'a Version), String> {
    let claim = match state.holding(name, version) {
        Some(claim) => claim,
        None if state.named(name).is_empty() => {
            return Err(format!("no claim has the name {name}"))
        }
        None => return Err(format!("the claim {name} has no version {version}")),
    };
    let found = claim.version(version).expect("the claim holds the version");
    Ok((claim, found))
}

fn check_accept(
    state: &State,
    name: &str,
    version: &str,
    accepter: &str,
    rules: u32,
) -> Result<Verdict, String> {
    let (claim, found) = find(state, name, version)?;
    let by = found.decided_by.as_deref().unwrap_or_default();
    match claim.status_under(found, rules) {
        Status::Proposed => {}
        // A record that came in as history and was accepted keeps its
        // file's status.
        _ if found.proposal.history.is_some() && by == accepter => {
            return Ok(Verdict::Repeats(found.decided_in.unwrap_or_default()))
        }
        _ if found.proposal.history.is_some() => {
            return Err(format!(
                "{name}@{version} came in as history and is {} already, accepted by {by}",
                found.status.as_str()
            ))
        }
        Status::Accepted if by == accepter => {
            return Ok(Verdict::Repeats(found.decided_in.unwrap_or_default()))
        }
        Status::Accepted => return Err(format!("{name}@{version} is accepted already, by {by}")),
        Status::Superseded => {
            if let Some(newer) = claim.newer_draft(version) {
                return Err(format!(
                    "{name}@{version} is superseded by the newer draft {name}@{}: accept that draft",
                    newer.proposal.version
                ));
            }
            return Err(match claim.standing.as_deref() {
                Some(accepted) => {
                    format!("{name}@{version} is superseded: {name}@{accepted} is accepted")
                }
                None => {
                    format!("{name}@{version} is superseded, and {name} has no accepted version")
                }
            });
        }
        Status::Rejected => return Err(format!("{name}@{version} is rejected, by {by}")),
        Status::Deprecated => return Err(format!("{name}@{version} is deprecated")),
        Status::Withdrawn => return Err(withdrawn_words(name, version, found)),
    }
    if found.proposer == Actor::Person(accepter.to_owned()) {
        return Err(format!(
            "{name}@{version} waits on another person: no one accepts their own proposal"
        ));
    }
    // A version that comes in as history never stands, so it is accepted
    // whatever stands
    // (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
    // Any other is accepted on the nearest version in its line of bases
    // that a person accepted, past the drafts before it.
    let base = claim.accepted_base(found);
    if found.proposal.history.is_none() && base != claim.standing.as_deref() {
        let builds_on = base.map_or("no version".to_owned(), |base| format!("{name}@{base}"));
        return Err(match &claim.standing {
            Some(standing) => format!(
                "{name}@{standing} is accepted, and {name}@{version} builds on {builds_on}: propose its words again amending {standing}"
            ),
            None => format!("{name}@{version} builds on {builds_on}, which is not accepted"),
        });
    }
    // A version that supersedes is accepted while the version it names
    // is still the accepted version of its claim, and its accept takes
    // that claim out of force (boom-supersede-retires-an-accepted-claim).
    if let Some(supersession) = &found.proposal.supersedes {
        let (target, meant) = claim::edge(&supersession.claim)?;
        let (superseded, _) = find(state, target, meant)
            .map_err(|why| format!("it supersedes {}: {why}", supersession.claim))?;
        match superseded.standing.as_deref() {
            Some(standing) if standing == meant => {}
            Some(standing) => {
                return Err(format!(
                    "{name}@{version} supersedes {target}@{meant}, which is no longer accepted: {target}@{standing} is accepted"
                ))
            }
            None => {
                return Err(format!(
                    "{name}@{version} supersedes {target}@{meant}, which is no longer accepted: {target} has no accepted version"
                ))
            }
        }
    }
    Ok(Verdict::Counts)
}

fn check_reject(
    state: &State,
    name: &str,
    version: &str,
    rejecter: &str,
    rules: u32,
) -> Result<Verdict, String> {
    let (claim, found) = find(state, name, version)?;
    let by = found.decided_by.as_deref().unwrap_or_default();
    if let Some(newer) = claim
        .newer_draft(version)
        .filter(|_| rules >= ONE_DRAFT_LINE)
    {
        return Err(format!(
            "{name}@{version} is superseded by the newer draft {name}@{}: only a proposed version is rejected",
            newer.proposal.version
        ));
    }
    match claim.status_under(found, rules) {
        Status::Proposed => Ok(Verdict::Counts),
        // A person's reject carries its reason; a record that came in as
        // history, rejected as its file says, was accepted.
        Status::Rejected if found.reason.is_some() && by == rejecter => {
            Ok(Verdict::Repeats(found.decided_in.unwrap_or_default()))
        }
        Status::Rejected if found.reason.is_some() => {
            Err(format!("{name}@{version} is rejected already, by {by}"))
        }
        Status::Withdrawn => Err(withdrawn_words(name, version, found)),
        status => Err(format!(
            "only a proposed version is rejected: {name}@{version} is {}",
            status.as_str()
        )),
    }
}

/// The notes that a send back of `versions` names: each one a note that
/// the log holds, on a claim that it rejects, and open once its reject
/// counts (a-send-back-names-each-note-that-its-reject-leaves-open). A
/// send back need not name each note that it leaves open: a note written
/// after its signer read stays open.
fn check_sent_back(state: &State, versions: &[Named], notes: &[String]) -> Result<(), String> {
    for name in notes {
        let Some(note) = state.notes.get(name) else {
            return Err(format!(
                "a send back names the notes that the log holds: it holds no note {name}"
            ));
        };
        if !versions.iter().any(|named| named.name == note.claim) {
            return Err(format!(
                "a send back names the notes of the claims that it rejects: {name} is on {}@{}, which it does not reject",
                note.claim, note.version
            ));
        }
        if let Some((answer, _)) = state.answer_besides(note, versions) {
            return Err(format!(
                "a send back names the notes that its reject leaves open: {name} is answered by {}@{}",
                note.claim, answer.proposal.version
            ));
        }
    }
    Ok(())
}

/// A send of `notes` by `person`: one note at least, each one time, and
/// each a note that the log holds which `person` may send
/// (a-send-names-only-its-persons-notes-not-yet-sent). The judge does not
/// hold a send to name every note not yet sent: a note written after the
/// send was made stays not yet sent.
fn check_sent(state: &State, person: &str, notes: &[String]) -> Result<Verdict, String> {
    if notes.is_empty() {
        return Err("a send names a note at least: this one names none".to_owned());
    }
    for (at, name) in notes.iter().enumerate() {
        if notes[..at].contains(name) {
            return Err(format!(
                "a send names each note one time: it names {name} twice"
            ));
        }
        let Some(note) = state.notes.get(name) else {
            return Err(format!(
                "a send names the notes that the log holds: it holds no note {name}"
            ));
        };
        state.may_send(note, person)?;
    }
    Ok(Verdict::Counts)
}

/// `name@version is withdrawn`, with its reason.
fn withdrawn_words(name: &str, version: &str, found: &Version) -> String {
    format!(
        "{name}@{version} is withdrawn by its author: {}",
        found.reason.as_deref().unwrap_or_default()
    )
}

/// A withdrawal of `name@version` by `actor`: a proposed version, which
/// its author withdraws, an agent a version that an agent proposed and a
/// person a version that this person proposed; a version withdrawn
/// already, a repeat (the-author-of-a-proposal-withdraws-it).
fn check_withdraw(
    state: &State,
    name: &str,
    version: &str,
    actor: &Actor,
) -> Result<Verdict, String> {
    let (claim, found) = find(state, name, version)?;
    if let Some(newer) = claim.newer_draft(version) {
        return Err(format!(
            "{name}@{version} is superseded by the newer draft {name}@{}: only a proposed version is withdrawn",
            newer.proposal.version
        ));
    }
    let author = match (&found.proposer, actor) {
        (Actor::Agent { .. }, Actor::Agent { .. }) => true,
        (Actor::Person(proposer), Actor::Person(withdrawer)) => proposer == withdrawer,
        _ => false,
    };
    if !author {
        let by = match &found.proposer {
            Actor::Person(person) => person.clone(),
            Actor::Agent { .. } => "an agent".to_owned(),
        };
        return Err(format!(
            "only its author withdraws {name}@{version}: {by} proposed it"
        ));
    }
    match found.status {
        Status::Proposed => Ok(Verdict::Counts),
        Status::Withdrawn => Ok(Verdict::Repeats(found.decided_in.unwrap_or_default())),
        status => Err(format!(
            "only a proposed version is withdrawn: {name}@{version} is {}",
            status.as_str()
        )),
    }
}

/// A path in a change's folder: relative, its parts named, and no `..`.
fn check_change_path(path: &str) -> Result<(), String> {
    let parts_named = path
        .split('/')
        .all(|part| !part.is_empty() && part != "." && part != "..");
    if parts_named && !path.contains(['\\', '\n', '\r']) {
        Ok(())
    } else {
        Err(format!(
            "a change's file is named by its relative path in the change's folder: {path} is not"
        ))
    }
}

/// The form of a version of a change record.
fn check_change_form(change: &crate::entry::Change) -> Result<(), String> {
    repository::check_name(&change.repository)?;
    claim::check_name(&change.name)?;
    for (what, name) in [("unit", &change.unit), ("bolt", &change.bolt)] {
        claim::check_name(name).map_err(|_| {
            format!("a change record names its {what} by one kebab name: {name} is not")
        })?;
    }
    if change.version != change.fingerprint() {
        return Err(format!(
            "the version of {} is the fingerprint of its content, {}: it names {}",
            change.record(),
            change.fingerprint(),
            change.version
        ));
    }
    if let Some(base) = &change.base {
        claim::edge(&format!("a@{base}"))
            .map_err(|_| format!("a version of a change record amends a version, 12 hexadecimal characters: {base} is not"))?;
    }
    check_link_form(std::slice::from_ref(&change.approval))?;
    for (at, covered) in change.covers.iter().enumerate() {
        let (name, _) = claim::edge(covered)?;
        if change.covers[..at]
            .iter()
            .any(|before| before.split_once('@').map(|(n, _)| n) == Some(name))
        {
            return Err(format!(
                "a change record covers each claim once: it covers {name} twice"
            ));
        }
    }
    if change.files.is_empty() {
        return Err(format!("the change {} holds no file", change.record()));
    }
    for (at, file) in change.files.iter().enumerate() {
        check_change_path(&file.path)?;
        check_link_form(std::slice::from_ref(&file.sha256)).map_err(|_| {
            format!(
                "a change's file is named by the SHA-256 of its bytes: {} names {}",
                file.path, file.sha256
            )
        })?;
        if at > 0 && change.files[at - 1].path >= file.path {
            return Err(format!(
                "a change names its files once each, sorted by path: {} comes after {}",
                file.path,
                change.files[at - 1].path
            ));
        }
    }
    Ok(())
}

/// A version of a change record: it links a counted approval, covers
/// only what that approval covers
/// (a-change-record-covers-only-what-its-approval-covers), and amends the
/// newest version of a change that has not landed; the same version
/// repeats.
fn check_recorded(state: &State, change: &crate::entry::Change) -> Result<Verdict, String> {
    let short = change.approval.get(..12).unwrap_or(&change.approval);
    let Some(approval) = state
        .acts
        .get(&change.approval)
        .filter(|acted| acted.act == "approved")
        .and_then(|_| state.approvals.get(&change.approval))
    else {
        return Err(format!(
            "{} is not an approved entry: a change record links the approval of its plan",
            change.approval
        ));
    };
    for covered in &change.covers {
        if !approval.covers.contains(covered) {
            return Err(format!(
                "{covered} is a claim that the approval {short} does not cover"
            ));
        }
    }
    let record = change.record();
    match state
        .changes
        .get(&(change.repository.clone(), change.name.clone()))
    {
        None => match &change.base {
            Some(base) => Err(format!(
                "{record} has no version to amend: a first version names no --amends, and this one amends {base}"
            )),
            None => Ok(Verdict::Counts),
        },
        Some(existing) => {
            if let Some(same) = existing
                .versions
                .iter()
                .find(|version| version.version == change.version)
            {
                return Ok(Verdict::Repeats(same.seq));
            }
            if let Some(landed) = &existing.landed {
                return Err(format!(
                    "a landed change never changes: {record} landed at {landed}"
                ));
            }
            let newest = &existing.newest().expect("a change record has a version").version;
            if change.base.as_ref() != Some(newest) {
                return Err(format!(
                    "a new version of {record} amends its newest version: --amends {newest}"
                ));
            }
            Ok(Verdict::Counts)
        }
    }
}

/// An approval of a plan: it covers a claim or links an entry, each
/// version it covers is accepted and its proposal linked, and no counted
/// approval approves its plan.
fn check_approval(
    state: &State,
    plan: &str,
    links: &[String],
    covers: &[String],
) -> Result<Verdict, String> {
    if covers.is_empty() && links.is_empty() {
        return Err(
            "an approval covers a claim or links an entry that the plan took in: this one does neither"
                .to_owned(),
        );
    }
    if let Some(approved) = state
        .approvals
        .values()
        .find(|approval| approval.plan == plan)
    {
        return Err(format!(
            "the plan {plan} is approved already, by entry {}",
            approved.seq
        ));
    }
    let mut not_accepted = Vec::new();
    for covered in covers {
        let (name, version) = claim::edge(covered)?;
        let (_, found) = find(state, name, version)?;
        if found.status != Status::Accepted {
            not_accepted.push(format!("{covered} is {}", found.status.as_str()));
            continue;
        }
        let linked = links.iter().any(|link| {
            state
                .acts
                .get(link)
                .is_some_and(|acted| acted.seq == found.proposed_in)
        });
        if !linked {
            return Err(format!(
                "an approval links the entry that proposed each version it covers: it does not link entry {}, which proposed {covered}",
                found.proposed_in
            ));
        }
    }
    if !not_accepted.is_empty() {
        return Err(format!(
            "an approval covers only accepted versions: {}",
            not_accepted.join(", ")
        ));
    }
    Ok(Verdict::Counts)
}

/// Applies an entry that counts, numbered `seq`, whose signed part as
/// stored is `signed`, to the state.
pub fn apply(state: &mut State, seq: u64, signed: &str, entry: &Entry) {
    let actor = actor_name(&entry.actor).map(str::to_owned);
    state
        .acts
        .entry(crate::entry::act_hash(signed))
        .or_insert_with(|| Acted {
            seq,
            act: entry.act.name().to_owned(),
        });
    match &entry.act {
        Act::KeyAdded { person, key } => {
            let key = registered_key(key).expect("a counted add's key reads");
            if let Some(person) = state.persons.get_mut(person) {
                person.keys.push(HeldKey {
                    key,
                    added_in: seq,
                    removed_in: None,
                });
            }
        }
        Act::PrivateNameAdded { name } => {
            let form = private_name(name).expect("a counted add's name reads");
            state.private_names.insert(
                form,
                PrivateName {
                    added_in: seq,
                    removed_in: None,
                },
            );
        }
        Act::PrivateNameRemoved { name } => {
            let form = private_name(name).expect("a counted removal's name reads");
            if let Some(held) = state.private_names.get_mut(&form) {
                held.removed_in = Some(seq);
            }
        }
        Act::KeyRemoved { person, key } => {
            let key = registered_key(key).expect("a counted removal's key reads");
            if let Some(held) = state
                .persons
                .get_mut(person)
                .and_then(|person| person.keys.iter_mut().find(|held| held.is(&key)))
            {
                held.removed_in = Some(seq);
            }
        }
        Act::Other { act, links, .. } => {
            if act == LANDED {
                for link in links {
                    if let Some((repository, name, version)) = state.recorded.get(link).cloned() {
                        if let Some(record) = state.changes.get_mut(&(repository, name)) {
                            record.landed.get_or_insert(version);
                        }
                    }
                }
            }
        }
        Act::Recorded { change, .. } => {
            let hash = crate::entry::act_hash(signed);
            let key = (change.repository.clone(), change.name.clone());
            state
                .changes
                .entry(key)
                .or_insert_with(|| ChangeRecord {
                    repository: change.repository.clone(),
                    name: change.name.clone(),
                    versions: Vec::new(),
                    landed: None,
                })
                .versions
                .push(ChangeVersion {
                    version: change.version.clone(),
                    base: change.base.clone(),
                    seq,
                    act_hash: hash.clone(),
                });
            state.recorded.insert(
                hash,
                (
                    change.repository.clone(),
                    change.name.clone(),
                    change.version.clone(),
                ),
            );
        }
        Act::Approved { plan, covers, .. } => {
            state.approvals.insert(
                crate::entry::act_hash(signed),
                Approval {
                    seq,
                    plan: plan.clone(),
                    covers: covers.clone(),
                },
            );
        }
        Act::Registered { person, key, owner } => {
            let key = registered_key(key).expect("a counted registration's key reads");
            state.first_owner.get_or_insert_with(|| person.clone());
            state.persons.insert(
                person.clone(),
                Person {
                    name: person.clone(),
                    keys: vec![HeldKey {
                        key,
                        added_in: seq,
                        removed_in: None,
                    }],
                    owner: *owner,
                    registered_in: seq,
                },
            );
        }
        Act::Proposed {
            claim,
            imported,
            attach,
        } => {
            let term = (claim.kind == Kind::Term)
                .then(|| repositories(attach.as_ref()).first().cloned())
                .flatten();
            let entry_claim = state
                .claims
                .entry(key(&claim.name, term.as_deref()))
                .or_insert_with(|| Claim {
                    name: claim.name.clone(),
                    kind: claim.kind,
                    repository: term.clone(),
                    standing: None,
                    versions: Vec::new(),
                    whole: true,
                });
            entry_claim.versions.push(Version {
                proposal: (**claim).clone(),
                repositories: repositories(attach.as_ref()).to_vec(),
                contexts: contexts(attach.as_ref()).to_vec(),
                proposer: entry.actor.clone(),
                proposed_in: seq,
                status: Status::Proposed,
                decided_by: None,
                decided_in: None,
                reason: None,
                imported: imported.as_deref().cloned(),
            });
            // A new draft supersedes the draft it amends: this entry is
            // the event, and the old draft's entry stays as it is
            // (a-new-draft-replaces-the-one-before).
            if let Some(base) = &claim.base {
                if let Some(draft) = entry_claim
                    .version_mut(base)
                    .filter(|draft| draft.status == Status::Proposed)
                {
                    draft.status = Status::Superseded;
                }
            }
        }
        Act::Accepted { versions } => {
            for named in versions {
                apply_accept(state, seq, actor.clone(), &named.name, &named.version);
            }
        }
        Act::Repository {
            name,
            remote,
            session,
        } => {
            state.repositories.insert(
                name.clone(),
                Repository {
                    name: name.clone(),
                    remote: remote.clone(),
                    session: *session,
                    set_by: actor.unwrap_or_default(),
                    set_in: seq,
                },
            );
        }
        Act::Rejected {
            versions,
            reason,
            round,
        } => {
            for named in versions {
                close(state, seq, named, Status::Rejected, actor.clone(), reason);
            }
            // A note that a send back names is sent with it.
            mark_sent(state, seq, round.as_ref().map_or(&[][..], Round::notes));
        }
        Act::Withdrawn { versions, reason } => {
            for named in versions {
                close(state, seq, named, Status::Withdrawn, actor.clone(), reason);
            }
        }
        Act::Noted {
            name,
            version,
            paragraph,
            fingerprint,
            words,
            selected,
        } => {
            let person = actor.unwrap_or_default();
            let note = crate::narrative::note_name(
                name,
                version,
                *paragraph,
                words,
                &person,
                selected.as_ref(),
            );
            state.notes.insert(
                note.clone(),
                Note {
                    name: note,
                    claim: name.clone(),
                    selected: selected.clone(),
                    version: version.clone(),
                    paragraph: *paragraph,
                    fingerprint: fingerprint.clone(),
                    words: words.clone(),
                    person,
                    at: entry.at,
                    noted_in: seq,
                    sent_in: None,
                },
            );
        }
        Act::Sent { notes } => mark_sent(state, seq, notes),
        Act::IntentProposed { .. }
        | Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => crate::intent::apply(state, seq, entry),
    }
}

/// Marks each note of `notes` that the state holds sent in the entry
/// `seq`, where no entry before sent it.
fn mark_sent(state: &mut State, seq: u64, notes: &[String]) {
    for name in notes {
        if let Some(note) = state.notes.get_mut(name) {
            note.sent_in.get_or_insert(seq);
        }
    }
}

/// Judges one entry of the log, as stored, and applies it where it
/// counts.
pub fn step(state: &mut State, seq: u64, signed: &str, signature: Option<&str>) -> Judgment {
    let entry = match Entry::parse(signed) {
        Ok(entry) => entry,
        Err(why) => return Judgment::of(Verdict::Refused(why)),
    };
    state.next = seq;
    let signer = signed_by(state, &entry, signed, signature);
    let verdict = judge(state, &entry, signed, Proof::of(signature));
    if verdict == Verdict::Counts {
        apply(state, seq, signed, &entry);
    }
    if let Some(person) = signer {
        state
            .signed_last
            .insert(person, crate::entry::act_hash(signed));
    }
    Judgment::of(verdict)
}

/// Replays a log's entries, `(seq, signed, signature)` in order, through
/// the judge: the state they build, and each entry's judgment. It reads
/// no blob, so a note counts for nothing: [`replay_with`] reads them.
pub fn replay<'a>(
    entries: impl IntoIterator<Item = (u64, &'a str, Option<&'a str>)>,
) -> (State, Vec<(u64, Judgment)>) {
    replay_with(entries, |_, _| {})
}

/// Replays a log's entries as [`replay`] does, calling `counted` with the
/// state and each entry that counts, after it is applied: where the store
/// reads the body of a narrative proposed, for the notes after it.
pub fn replay_with<'a>(
    entries: impl IntoIterator<Item = (u64, &'a str, Option<&'a str>)>,
    counted: impl FnMut(&mut State, &Entry),
) -> (State, Vec<(u64, Judgment)>) {
    replay_from(State::default(), entries, counted)
}

/// Replays a log's entries as [`replay_with`] does, from `state`: where
/// the caller gives the tree's heads that the entries of rule set 2 name.
pub fn replay_from<'a>(
    mut state: State,
    entries: impl IntoIterator<Item = (u64, &'a str, Option<&'a str>)>,
    mut counted: impl FnMut(&mut State, &Entry),
) -> (State, Vec<(u64, Judgment)>) {
    let judgments = entries
        .into_iter()
        .map(|(seq, signed, signature)| {
            let judgment = step(&mut state, seq, signed, signature);
            if judgment.counted {
                if let Ok(entry) = Entry::parse(signed) {
                    counted(&mut state, &entry);
                }
            }
            (seq, judgment)
        })
        .collect();
    (state, judgments)
}

/// A counted reject or withdrawal of `named`, applied to the state: its
/// status, who decided it where a person did, the entry and the reason.
fn close(
    state: &mut State,
    seq: u64,
    named: &crate::entry::Named,
    status: Status,
    by: Option<String>,
    reason: &str,
) {
    let claim = state
        .holding_mut(&named.name, &named.version)
        .expect("a counted close's claim");
    let closed = claim
        .version_mut(&named.version)
        .expect("a counted close's version");
    closed.status = status;
    closed.decided_by = by;
    closed.decided_in = Some(seq);
    closed.reason = Some(reason.to_owned());
}

/// A counted accept of `name@version`, applied to the state.
fn apply_accept(state: &mut State, seq: u64, actor: Option<String>, name: &str, version: &str) {
    let claim = state
        .holding_mut(name, version)
        .expect("a counted accept's claim");
    let accepted = claim
        .version_mut(version)
        .expect("a counted accept's version");
    if let Some(history) = &accepted.proposal.history {
        // History is never in force and supersedes no version: it
        // keeps its file's own status.
        accepted.status = match history.status {
            claim::HistoryStatus::Superseded => Status::Superseded,
            claim::HistoryStatus::Deprecated => Status::Deprecated,
            claim::HistoryStatus::Rejected => Status::Rejected,
        };
        accepted.decided_by = actor;
        accepted.decided_in = Some(seq);
        return;
    }
    if let Some(standing) = claim.standing.take() {
        if let Some(superseded) = claim.version_mut(&standing) {
            superseded.status = Status::Superseded;
        }
    }
    let accepted = claim
        .version_mut(version)
        .expect("a counted accept's version");
    accepted.status = Status::Accepted;
    accepted.decided_by = actor;
    accepted.decided_in = Some(seq);
    let supersedes = accepted.proposal.supersedes.clone();
    claim.standing = Some(version.to_owned());
    // The version it supersedes leaves force, where it is still the
    // accepted version of its claim; its own entry stays as it is
    // (boom-supersede-retires-an-accepted-claim).
    if let Some((target, meant)) = supersedes
        .as_ref()
        .and_then(|supersession| supersession.claim.split_once('@'))
    {
        if let Some(superseded) = state
            .holding_mut(target, meant)
            .filter(|claim| claim.standing.as_deref() == Some(meant))
        {
            superseded.standing = None;
            if let Some(out) = superseded.version_mut(meant) {
                out.status = Status::Superseded;
            }
        }
    }
}

/// The claim that the version `name@version` of `state` supersedes, where
/// it supersedes one and `state` holds it.
pub fn superseded_by<'a>(state: &'a State, name: &str, version: &str) -> Option<&'a Claim> {
    let supersession = state
        .holding(name, version)?
        .version(version)?
        .proposal
        .supersedes
        .as_ref()?;
    let (target, meant) = supersession.claim.split_once('@')?;
    state.holding(target, meant)
}

/// A refusal of `name@version` that names it.
fn naming(name: &str, version: &str, why: String) -> String {
    let target = format!("{name}@{version}");
    if why.contains(&target) {
        why
    } else {
        format!("{target}: {why}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A state whose claims each stand, `(kind, name, repositories)`,
    /// and one whose only version is proposed.
    fn state(standing: &[(Kind, &str, &[&str])]) -> State {
        let mut state = State::default();
        let version = |kind, name: &str, repositories: &[&str], status| {
            let proposal = Proposal::new(
                kind,
                name,
                "It holds.",
                vec!["Given it, then it holds.".to_owned()],
                None,
                None,
                None,
            );
            Version {
                proposal,
                repositories: repositories.iter().map(|&name| name.to_owned()).collect(),
                contexts: Vec::new(),
                proposer: Actor::Agent {
                    provenance: "run-1".to_owned(),
                },
                proposed_in: 2,
                status,
                decided_by: (status == Status::Accepted).then_some("ada".to_owned()),
                decided_in: (status == Status::Accepted).then_some(3),
                reason: None,
                imported: None,
            }
        };
        let mut insert = |kind, name: &str, repositories: &[&str], status| {
            let version = version(kind, name, repositories, status);
            state.claims.insert(
                key(name, None),
                Claim {
                    name: name.to_owned(),
                    kind,
                    repository: None,
                    standing: (status == Status::Accepted)
                        .then_some(version.proposal.version.clone()),
                    versions: vec![version],
                    whole: true,
                },
            );
        };
        for &(kind, name, repositories) in standing {
            insert(kind, name, repositories, Status::Accepted);
        }
        insert(Kind::Invariant, "a-proposal", &[], Status::Proposed);
        state
    }

    fn names(standing: &[(&Claim, &Version)]) -> Vec<String> {
        standing
            .iter()
            .map(|(claim, _)| claim.name.clone())
            .collect()
    }

    #[test]
    fn standing_for_a_repository_gives_its_own_and_the_whole_systems() {
        let state = state(&[
            (Kind::Invariant, "in-shop", &["shop"]),
            (Kind::Invariant, "in-the-system", &[]),
            (Kind::Invariant, "in-ledger", &["ledger"]),
            (Kind::Decision, "in-both", &["ledger", "shop"]),
        ]);
        let standing = state.standing_for(Some("shop"), &[]);
        assert_eq!(names(&standing), ["in-shop", "in-the-system", "in-both"]);
        for (claim, version) in &standing {
            assert_eq!(
                claim.standing.as_deref(),
                Some(version.proposal.version.as_str())
            );
            assert_eq!(version.status, Status::Accepted);
        }
        assert_eq!(
            names(&state.standing_for(Some("ledger"), &[])),
            ["in-ledger", "in-the-system", "in-both"]
        );
        assert_eq!(
            names(&state.standing_for(Some("docs"), &[])),
            ["in-the-system"]
        );
    }

    #[test]
    fn standing_for_every_repository_gives_each_in_kind_and_name_order() {
        let state = state(&[
            (Kind::Assumption, "alpha-assumed", &["shop"]),
            (Kind::Decision, "beta-kept", &["ledger"]),
            (Kind::Decision, "alpha-kept", &[]),
            (Kind::Invariant, "gamma-holds", &["shop"]),
            (Kind::Invariant, "delta-holds", &["docs"]),
        ]);
        assert_eq!(
            names(&state.standing_for(None, &[])),
            [
                "delta-holds",
                "gamma-holds",
                "alpha-kept",
                "beta-kept",
                "alpha-assumed"
            ]
        );
    }

    #[test]
    fn standing_for_a_repository_gives_the_claims_of_the_contexts_named() {
        let mut state = state(&[
            (Kind::Invariant, "in-shop", &["shop"]),
            (Kind::Invariant, "in-the-system", &[]),
            (Kind::Invariant, "in-billing", &[]),
            (Kind::Invariant, "in-shipping", &[]),
        ]);
        for (name, context) in [
            ("in-billing", "shop-billing@aaaaaaaaaaaa"),
            ("in-shipping", "shop-shipping@aaaaaaaaaaaa"),
        ] {
            let claim = state.claims.get_mut(&key(name, None)).unwrap();
            claim.versions[0].contexts = vec![context.to_owned()];
        }
        assert_eq!(
            names(&state.standing_for(Some("shop"), &[])),
            ["in-shop", "in-the-system"]
        );
        assert_eq!(
            names(&state.standing_for(Some("shop"), &["shop-billing".to_owned()])),
            ["in-billing", "in-shop", "in-the-system"]
        );
        assert_eq!(
            names(&state.standing_for(None, &[])),
            ["in-billing", "in-shipping", "in-shop", "in-the-system"]
        );
    }

    #[test]
    fn an_edge_names_a_version_the_state_holds() {
        let state = state(&[(Kind::Invariant, "money-has-currency", &[])]);
        let held = state.named("money-has-currency")[0].versions[0]
            .proposal
            .version
            .clone();
        let entry = |source: &str| {
            let mut proposal = Proposal::new(
                Kind::Invariant,
                "amounts-in-cents",
                "Amounts are in cents.",
                Vec::new(),
                None,
                None,
                None,
            );
            proposal.source = vec![source.to_owned()];
            proposal.version = proposal.fingerprint(None);
            Entry {
                at: 1,
                rules: RULES,
                read: None,
                actor: Actor::Agent {
                    provenance: "run-1".to_owned(),
                },
                act: Act::Proposed {
                    claim: Box::new(proposal),
                    imported: None,
                    attach: None,
                },
            }
        };
        let judged = |source: &str| {
            let entry = entry(source);
            judge(&state, &entry, &entry.signed_part(), Proof::Unsigned)
        };
        assert_eq!(
            judged(&format!("money-has-currency@{held}")),
            Verdict::Counts
        );
        assert_eq!(
            judged("money-has-currency@000000000000"),
            Verdict::Refused(
                "--source money-has-currency@000000000000: the claim money-has-currency has no version 000000000000"
                    .to_owned()
            )
        );
        assert_eq!(
            judged("no-such-claim@000000000000"),
            Verdict::Refused(
                "--source no-such-claim@000000000000: no claim has the name no-such-claim"
                    .to_owned()
            )
        );
    }

    /// Each form of a private name, in which boom compares names, and each
    /// refusal, whose words name no name.
    #[test]
    fn a_private_names_form() {
        for (given, form) in [
            ("Example Client", "example client"),
            ("  example   CLIENT ", "example client"),
            ("EXAMPLE\u{a0}Client", "example client"),
            ("Exämple Client", "exämple client"),
            ("Example-Box 7", "example-box 7"),
            ("7", "7"),
            (&"e".repeat(200), &"e".repeat(200)),
        ] {
            assert_eq!(private_name(given), Ok(form.to_owned()), "{given:?}");
        }
        let refusal = "a private name holds a letter or a digit and no control character, in 200 characters or less";
        for given in [
            "",
            "   ",
            "-- __ ..",
            "Example\nClient",
            "Example\rClient",
            "Example\tClient",
            "Example\u{7}Client",
            &"e".repeat(201),
        ] {
            assert_eq!(private_name(given), Err(refusal.to_owned()), "{given:?}");
        }
    }
}
