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
//! then the act's own rules. A person's withdrawal, send and note alone
//! carry the person's name and no signature; a note of rule sets 2 to 10
//! is signed.
//!
//! An entry is judged by the rules it was written under, never by a rule
//! that came into force after it: each entry names its rule set, and a
//! rule that came in with a later set does not hold for it
//! (an-entry-is-judged-by-the-rules-it-was-written-under).

use std::collections::BTreeMap;

use ssh_key::PublicKey;

use crate::claim::{self, Binding, Kind, Proposal, Supersedes};
use crate::entry::{Act, Actor, Attach, Entry, Form, Imported, Named, Round, Selected};
use crate::layout::Layout;
use crate::relationship::Relationship;
use crate::{repository, sign};

/// The rule set this boom writes each new entry under, and the newest
/// rule set it judges by. An entry that names no rule set was written
/// under rule set 0: the rules that each boom held before entries named
/// their rule set (an-entry-is-judged-by-the-rules-it-was-written-under).
pub const RULES: u32 = 16;

/// The rule set from which a narrative binds one level: the whole
/// system, one repository or one context.
const ONE_LEVEL: u32 = 1;

/// The rule set from which a signed act names how far its signer had
/// read and its signer's last signed act
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed), and, until
/// [`UNSIGNED_NOTES`], a note is signed.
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

/// The rule set from which an entry is about an intent of the drive, a
/// version of it proposed, a person's answer to one, or their mark done,
/// reopen or cancel, and from which a version of a claim names the intent
/// versions it came from (boom-keeps-each-intent). They are new acts and
/// a new field of a version, so their rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, each
/// counts for nothing. Rule set 9 adds no rule over rule set 8.
pub const INTENTS: u32 = 10;

/// The rule set from which a person's note carries the person's name and no
/// signature, as a send does: the end of the round takes the one touch
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). It is a new
/// rule for an act that entries have already, so it is a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): a note of rule
/// sets 2 to 10 counts only with the person's signature.
pub const UNSIGNED_NOTES: u32 = 11;

/// The rule set from which a claim is a relationship between two contexts
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind). It is
/// a new kind with a field of its own, so its rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, each
/// counts for nothing. The other parts of version 8 of the store have no
/// rule set here: this boom refuses each of them by its name.
pub const RELATIONSHIPS: u32 = 12;

/// The rule set from which a term binds the one context that defines it,
/// and moves there from a repository or the whole system
/// (a-contexts-language-is-the-terms-that-bind-it,
/// a-term-binds-one-repository), and from which a word crosses between two
/// contexts in one relationship alone, whichever of its terms each names.
/// Before it, a term that binds a context counts for nothing, so its rules
/// are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under).
pub const CONTEXT_TERMS: u32 = 13;

/// The rule set from which the body of an outline is its layout, one TOML
/// text that [`Layout`] reads, and from which an outline with a body may
/// hold no narrative
/// (a-views-outline-is-a-claim-and-its-levels-come-from-the-view). Before
/// it, an outline's body was any text, so its rules are a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under).
pub const LAYOUTS: u32 = 15;

/// The rule set from which a proposal names the correlation id of the run
/// of work that made it
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it). An
/// entry of an earlier rule set that names one counts for nothing.
pub const CORRELATIONS: u32 = 14;

/// The most characters that a correlation id has.
pub const LONGEST_CORRELATION: usize = 128;

/// The form of a correlation id: 1 to [`LONGEST_CORRELATION`] characters,
/// and no other, since boom reads nothing from it.
pub fn check_correlation(id: &str) -> Result<(), String> {
    let characters = id.chars().count();
    if (1..=LONGEST_CORRELATION).contains(&characters) {
        Ok(())
    } else {
        Err(format!(
            "a correlation id has 1 to {LONGEST_CORRELATION} characters: this one has {characters}"
        ))
    }
}

/// The rule set from which a version of a context gives its testing tier,
/// its planning tier or both (a-context-can-hold-its-own-planning-level).
/// They are new fields of a version, so the rule for them is a new rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under): before it, a
/// proposal that gives a tier counts for nothing.
pub const TIERS: u32 = 16;

/// The rule set from which a version names the claims that it supersedes
/// in a list, each with its reason; an accept takes no version out of
/// force that a narrative of it includes; and no version amends a claim
/// that left force (boom-supersede-retires-an-accepted-claim). Under an
/// earlier rule set, a version names one superseded claim, outside a list.
pub const SUPERSESSIONS: u32 = 16;

/// The rule set from which a person takes accepted versions of claims out of
/// force with nothing in their place, by a signed act, `deprecated`
/// (boom-supersede-retires-an-accepted-claim). It is a new act, so its rules
/// are a new rule set (an-entry-is-judged-by-the-rules-it-was-written-under):
/// before it, each counts for nothing.
pub const DEPRECATIONS: u32 = 16;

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
    /// Accepted, and then taken out of force by a person with nothing in its
    /// place (boom-supersede-retires-an-accepted-claim); or, for a record
    /// that came in as history, deprecated as its file says. The version
    /// keeps the person and the entry of its accept, as a superseded one
    /// does: who took it out of force and why is in the act `deprecated`.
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
    /// The correlation id of the entry that proposed it, where it names
    /// one: the run of work that made the version.
    pub correlation: Option<String>,
}

/// A claim: its kind, its standing version, and its versions in the
/// order proposed.
#[derive(Debug, Clone)]
pub struct Claim {
    /// Its name.
    pub name: String,
    /// Its kind.
    pub kind: Kind,
    /// What a term binds, since one word can have a term of the whole
    /// system, of each repository and of each context; the whole system
    /// for each other kind, whose versions say what they bind.
    pub binding: Binding,
    /// The version that stands, where one does.
    pub standing: Option<String>,
    /// Its versions, in the order proposed.
    pub versions: Vec<Version>,
    /// Whether its versions were read whole, each with its proposer and
    /// its proposal, or made from an entry's act. A claim read short holds
    /// only the versions that an entry cites, and a context's shown
    /// version, and of each only what the other columns of `versions`
    /// hold: no proposer, and no part of its proposal but its name, its
    /// kind, its version, its base, its statement, its scenarios and its
    /// body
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
    /// accept superseded it, or a person deprecated it. A draft that a newer
    /// draft superseded, a rejected version and a version from history never
    /// stood.
    pub fn stood(&self) -> bool {
        self.proposal.history.is_none()
            && self.decided_in.is_some()
            && matches!(
                self.status,
                Status::Accepted | Status::Superseded | Status::Deprecated
            )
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

    /// Whether `version` stood, or a version in its line of bases did.
    fn builds_on_stood(&self, version: &str) -> bool {
        self.version(version)
            .is_some_and(|found| found.stood() || self.accepted_base(found).is_some())
    }

    /// Whether the claim left force: it has no accepted version, and a
    /// version of it stood, which the accept of another claim's version
    /// superseded or a person deprecated
    /// (boom-supersede-retires-an-accepted-claim), or, for a term, moved to a
    /// context.
    pub fn left_force(&self) -> bool {
        self.standing.is_none() && self.versions.iter().any(Version::stood)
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

/// The key of a claim among a state's claims: its name, and what a term
/// binds.
pub type Key = (String, Binding);

/// The key of the claim `name`, a term that binds `binding` where one is
/// given.
pub fn key(name: &str, binding: Option<&Binding>) -> Key {
    (name.to_owned(), binding.cloned().unwrap_or_default())
}

impl Claim {
    /// Its key among a state's claims.
    pub fn key(&self) -> Key {
        key(&self.name, Some(&self.binding))
    }
}

/// What the counted entries of a log, replayed in order, build.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// The persons registered, by name.
    pub persons: BTreeMap<String, Person>,
    /// The claims, by name and, for a term, what it binds.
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
    /// The layout that the body of an outline's version says, or why it
    /// says none, by the fingerprint of the body: of each body that the
    /// judge or a view is given. A replay with no bodies has none, and the
    /// judge then checks what the entry alone holds.
    pub layouts: BTreeMap<String, Result<Layout, String>>,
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
    /// The intents of the drive, by name, apart from the claims
    /// (an-intent-is-a-record-of-booms-own).
    pub intents: BTreeMap<String, crate::intent::Intent>,
}

impl State {
    /// Reads the layout of `entry`, the proposal of an outline, from
    /// `bodies`, the bytes given with it, where one of them is its body.
    pub fn read_layout(&mut self, entry: &Entry, bodies: &[&[u8]]) {
        let Some(body) = body_of_outline(entry) else {
            return;
        };
        if let Some(bytes) = bodies.iter().find(|bytes| crate::sha256_hex(bytes) == body) {
            self.keep_layout(body, bytes);
        }
    }

    /// Keeps the layout that `bytes`, the body `fingerprint` of an outline,
    /// say.
    pub fn keep_layout(&mut self, fingerprint: &str, bytes: &[u8]) {
        let layout = std::str::from_utf8(bytes)
            .map_err(|_| "the outline's text is not UTF-8".to_owned())
            .and_then(Layout::read);
        self.layouts.insert(fingerprint.to_owned(), layout);
    }

    /// The layout of `version`, of an outline. None where it has no body, or
    /// a body of an earlier rule set that says no layout.
    pub fn layout(&self, version: &Version) -> Option<&Layout> {
        self.layouts
            .get(version.proposal.body.as_ref()?)?
            .as_ref()
            .ok()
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
    /// its author did not withdraw. For a note on a term, a version of any
    /// term of its word can answer it, since a term moves to a context.
    /// None where the note is open.
    pub fn answer_of(&self, note: &Note) -> Option<(&Version, &str)> {
        self.answer_besides(note, &[])
    }

    /// The version that answers `note` as [`State::answer_of`] gives it,
    /// where each version of `rejected` counts as rejected too.
    pub fn answer_besides(&self, note: &Note, rejected: &[Named]) -> Option<(&Version, &str)> {
        self.holding(&note.claim, &note.version)?;
        self.named(&note.claim)
            .into_iter()
            .flat_map(|claim| &claim.versions)
            .filter(|version| !matches!(version.status, Status::Rejected | Status::Withdrawn))
            .filter(|version| {
                !rejected.iter().any(|named| {
                    named.name == note.claim && named.version == version.proposal.version
                })
            })
            .filter_map(|version| {
                version
                    .proposal
                    .answers
                    .iter()
                    .find(|answer| answer.note == note.name)
                    .map(|answer| (version, answer.words.as_str()))
            })
            .min_by_key(|(version, _)| version.proposed_in)
    }

    /// The elaboration that the version `note` is on came from, which
    /// that version's origin names; None where it names none.
    pub fn elaboration_of(&self, note: &Note) -> Option<&crate::claim::Origin> {
        self.holding(&note.claim, &note.version)
            .and_then(|claim| claim.version(&note.version))
            .and_then(|version| version.proposal.elaboration())
    }

    /// The correlation id of the version that `note` is on; None where that
    /// version has none.
    pub fn correlation_of(&self, note: &Note) -> Option<&str> {
        self.holding(&note.claim, &note.version)
            .and_then(|claim| claim.version(&note.version))
            .and_then(|version| version.correlation.as_deref())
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

    /// The claims named `name`: one, or for a word each of its terms, that
    /// of the whole system, then of each repository, then of each context,
    /// each in the order of their names.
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
            && claim.binding == Binding::System
            && self
                .standing_term(&claim.name, Binding::Repository(repository.to_owned()))
                .is_some()
    }

    /// The accepted term of the word `name` that binds `binding`, with its
    /// accepted version.
    fn standing_term(&self, name: &str, binding: Binding) -> Option<(&Claim, &Version)> {
        let claim = self
            .claims
            .get(&(name.to_owned(), binding))
            .filter(|claim| claim.kind == Kind::Term)?;
        Some((claim, claim.version(claim.standing.as_deref()?)?))
    }

    /// The language of the context `context`: each accepted term that binds
    /// it, by name (a-contexts-language-is-the-terms-that-bind-it).
    pub fn language(&self, context: &str) -> Vec<(&Claim, &Version)> {
        self.claims
            .values()
            .filter(|claim| claim.kind == Kind::Term && claim.binding.context() == Some(context))
            .filter_map(|claim| Some((claim, claim.version(claim.standing.as_deref()?)?)))
            .collect()
    }

    /// The accepted terms that stand for a file of `repository` that falls
    /// in `contexts`, by name: for each word, the narrowest, which is the
    /// term of each of those contexts that has one, else that of the
    /// repository, else that of the whole system
    /// (a-term-binds-one-repository).
    pub fn terms_of_file(&self, repository: &str, contexts: &[String]) -> Vec<(&Claim, &Version)> {
        let mut words: Vec<&str> = self
            .claims
            .values()
            .filter(|claim| claim.kind == Kind::Term && claim.standing.is_some())
            .map(|claim| claim.name.as_str())
            .collect();
        words.dedup();
        let mut contexts = contexts.to_vec();
        contexts.sort();
        contexts.dedup();
        let mut standing = Vec::new();
        for word in words {
            let own: Vec<(&Claim, &Version)> = contexts
                .iter()
                .filter_map(|context| self.standing_term(word, Binding::Context(context.clone())))
                .collect();
            if own.is_empty() {
                standing.extend(
                    self.standing_term(word, Binding::Repository(repository.to_owned()))
                        .or_else(|| self.standing_term(word, Binding::System)),
                );
            } else {
                standing.extend(own);
            }
        }
        standing
    }

    /// What stands for the files `files` of `repository`, each the names of
    /// the contexts that it falls in: as [`State::standing_for`] gives it
    /// for all those contexts, with each term that stands for one of the
    /// files ([`State::terms_of_file`]) and no other.
    pub fn standing_for_files(
        &self,
        repository: &str,
        files: &[Vec<String>],
    ) -> Vec<(&Claim, &Version)> {
        let mut contexts: Vec<String> = files.concat();
        contexts.sort();
        contexts.dedup();
        let terms: std::collections::BTreeSet<Key> = files
            .iter()
            .flat_map(|contexts| self.terms_of_file(repository, contexts))
            .map(|(claim, _)| claim.key())
            .collect();
        self.claims_of_kinds()
            .filter(|(claim, version)| {
                if claim.kind == Kind::Term {
                    terms.contains(&claim.key())
                } else {
                    version.binds(repository, &contexts)
                }
            })
            .collect()
    }

    /// The accepted version of a wider term, that of a repository or of the
    /// whole system, which a version of `claim`, a context's term, whose
    /// base is `base` moves to that context, with the wider claim: where
    /// its line of bases ends in it. None once a person accepted a version
    /// of the line, which then amends the context's own term.
    fn moved_by<'a>(&'a self, claim: &Claim, base: &str) -> Option<(&'a Claim, &'a Version)> {
        claim.binding.context()?;
        let mut base = base;
        while let Some(draft) = claim.version(base) {
            if draft.stood() {
                return None;
            }
            base = draft.proposal.base.as_deref()?;
        }
        let wider = self
            .holding(&claim.name, base)
            .filter(|wider| wider.binding.context().is_none())?;
        Some((wider, wider.version(base)?))
    }

    /// The version of a wider term that `version`, a version of `claim`,
    /// moves to a context, with the wider claim: see [`State::moved_by`].
    pub fn moved_from(&self, claim: &Claim, version: &Version) -> Option<(&Claim, &Version)> {
        self.moved_by(claim, version.proposal.base.as_deref()?)
    }

    /// Each relationship whose accepted version names the context `context`,
    /// by name, with that version and how it relates the two.
    pub fn relationships_of(&self, context: &str) -> Vec<(&Claim, &Version, &Relationship)> {
        self.claims
            .values()
            .filter(|claim| claim.kind == Kind::Relationship)
            .filter_map(|claim| {
                let version = claim.version(claim.standing.as_deref()?)?;
                let relationship = version.proposal.relationship.as_ref()?;
                relationship
                    .pair()
                    .contains(&context)
                    .then_some((claim, version, relationship))
            })
            .collect()
    }

    /// Each claim that stands with its standing version: for
    /// `Some(repository)`, those whose standing version binds that
    /// repository, a context named in `contexts`, or the whole system, less
    /// each term of the whole system that a term of the repository stands
    /// over; for `None`, every one. In the order invariants, decisions,
    /// assumptions, terms, contexts, relationships, narratives and outlines, each kind by
    /// name and a term then by what it binds. No term of a context hides
    /// one here, as no file is named: [`State::standing_for_files`] does.
    /// (an-agent-finds-claims-by-their-words-searched-in-memory-from-the-log).
    pub fn standing_for(
        &self,
        repository: Option<&str>,
        contexts: &[String],
    ) -> Vec<(&Claim, &Version)> {
        self.claims_of_kinds()
            .filter(|(claim, version)| {
                repository.is_none_or(|repository| version.binds(repository, contexts))
                    && !self.stands_over(claim, repository)
            })
            .collect()
    }

    /// Each claim that stands with its accepted version, in the order of
    /// [`State::standing_for`].
    fn claims_of_kinds(&self) -> impl Iterator<Item = (&Claim, &Version)> {
        [
            Kind::Invariant,
            Kind::Decision,
            Kind::Assumption,
            Kind::Term,
            Kind::Context,
            Kind::Relationship,
            Kind::Narrative,
            Kind::Outline,
        ]
        .into_iter()
        .flat_map(move |kind| self.claims.values().filter(move |claim| claim.kind == kind))
        .filter_map(|claim| Some((claim, claim.version(claim.standing.as_deref()?)?)))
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
    // The materializer stops before such an entry of a store's log and
    // never asks this judge of it ([`crate::ledger::stop_at`]).
    if entry.rules > RULES {
        return Err(format!(
            "it was written under rule set {}, and this boom judges by rule set {RULES} at most: a newer boom judges it",
            entry.rules
        ));
    }
    check_intents_rule_set(entry)?;
    check_relationships_rule_set(entry)?;
    check_context_terms_rule_set(entry)?;
    check_correlation_of(entry)?;
    check_tiers_rule_set(entry)?;
    check_supersessions_rule_set(entry)?;
    check_form(&entry.act)?;
    check_outline_holds(entry)?;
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

/// A relationship comes with rule set [`RELATIONSHIPS`]: one of an earlier
/// rule set counts for nothing.
fn check_relationships_rule_set(entry: &Entry) -> Result<(), String> {
    match &entry.act {
        Act::Proposed { claim, .. }
            if claim.kind == Kind::Relationship && entry.rules < RELATIONSHIPS =>
        {
            Err(format!(
                "a relationship comes with rule set {RELATIONSHIPS}: this one is of rule set {}",
                entry.rules
            ))
        }
        _ => Ok(()),
    }
}

/// A term that binds a context comes with rule set [`CONTEXT_TERMS`]: one
/// of an earlier rule set counts for nothing.
fn check_context_terms_rule_set(entry: &Entry) -> Result<(), String> {
    match &entry.act {
        Act::Proposed { claim, attach, .. }
            if claim.kind == Kind::Term
                && !contexts(attach.as_ref()).is_empty()
                && entry.rules < CONTEXT_TERMS =>
        {
            Err(format!(
                "a term of a context comes with rule set {CONTEXT_TERMS}: {} binds {}, and this one is of rule set {}",
                claim.name,
                crate::repository::words(contexts(attach.as_ref())),
                entry.rules
            ))
        }
        _ => Ok(()),
    }
}

/// The body of the version that `entry` proposes, where it is an outline's.
pub(crate) fn body_of_outline(entry: &Entry) -> Option<&str> {
    match &entry.act {
        Act::Proposed { claim, .. } if claim.kind == Kind::Outline => claim.body.as_deref(),
        _ => None,
    }
}

/// An outline holds one narrative at least, or, from rule set [`LAYOUTS`],
/// a body, which says its templates.
fn check_outline_holds(entry: &Entry) -> Result<(), String> {
    let Act::Proposed { claim, .. } = &entry.act else {
        return Ok(());
    };
    if claim.kind != Kind::Outline || !claim.narratives.is_empty() {
        return Ok(());
    }
    if entry.rules < LAYOUTS {
        return Err(format!(
            "an outline holds one narrative at least, with --narrative: {} holds none",
            claim.name
        ));
    }
    if claim.body.is_none() {
        return Err(format!(
            "an outline holds one narrative at least, with --narrative, or a text that says its layout, with --body: {} has neither",
            claim.name
        ));
    }
    Ok(())
}

/// A correlation id comes with rule set [`CORRELATIONS`], and has its form.
fn check_correlation_of(entry: &Entry) -> Result<(), String> {
    let Act::Proposed {
        correlation: Some(id),
        ..
    } = &entry.act
    else {
        return Ok(());
    };
    if entry.rules < CORRELATIONS {
        return Err(format!(
            "a correlation id comes with rule set {CORRELATIONS}: this one is of rule set {}",
            entry.rules
        ));
    }
    check_correlation(id)
}

/// A version of a context gives its tiers from rule set [`TIERS`]: a
/// proposal of an earlier rule set that gives one counts for nothing.
fn check_tiers_rule_set(entry: &Entry) -> Result<(), String> {
    match &entry.act {
        Act::Proposed { claim, .. } if entry.rules < TIERS && claim.gives_a_tier() => Err(format!(
            "a context gives its tiers from rule set {TIERS}: this one is of rule set {}",
            entry.rules
        )),
        _ => Ok(()),
    }
}

/// A version names the claims it supersedes in the form of its rule set:
/// in a list from rule set [`SUPERSESSIONS`], and one claim outside a list
/// before it.
fn check_supersessions_rule_set(entry: &Entry) -> Result<(), String> {
    let Act::Proposed { claim, .. } = &entry.act else {
        return Ok(());
    };
    match &claim.supersedes {
        Some(Supersedes::List(_)) if entry.rules < SUPERSESSIONS => Err(format!(
            "a list of superseded claims comes with rule set {SUPERSESSIONS}: this one is of rule set {}",
            entry.rules
        )),
        Some(Supersedes::One(one)) if entry.rules >= SUPERSESSIONS => Err(format!(
            "rule set {SUPERSESSIONS} names superseded claims in a list, each with its reason: this one names {} outside a list",
            one.claim
        )),
        _ => Ok(()),
    }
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
        Act::Proposed { claim, attach, .. } => {
            check_attach(attach.as_ref())?;
            let bound = contexts(attach.as_ref());
            if !bound.is_empty() {
                match claim.kind {
                    Kind::Context => {
                        return Err(format!(
                            "a context binds the repositories of its globs, and no context: {} binds {}",
                            claim.name,
                            crate::repository::words(bound)
                        ))
                    }
                    Kind::Relationship => {
                        return Err(format!(
                            "{BINDS_ITS_CONTEXTS}, and no context: {} binds {}",
                            claim.name,
                            crate::repository::words(bound)
                        ))
                    }
                    _ => {}
                }
            }
            crate::intent::check_claim_form(&claim.intents)?;
            claim.check(repositories(attach.as_ref()), bound)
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
        Act::Deprecated { versions, reason } => {
            check_versions("deprecation", versions)?;
            claim::check_reason(reason)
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

/// The form of a reject, a withdrawal or a deprecation: one version at
/// least, each named one time.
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
        Act::Noted { .. } if entry.rules < READS || entry.rules >= UNSIGNED_NOTES => Some("a note"),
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
        // signature, as a send and a note are. So is another tool's entry
        // of a person.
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
        Act::Deprecated { .. } => {
            return Err(
                "only a person deprecates a claim: a person's act needs their signature".to_owned(),
            )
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
        Act::Noted { .. } => return Err("only a person writes a note".to_owned()),
        Act::Sent { .. } => return Err("only a person sends notes".to_owned()),
        Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => {
            unreachable!("an agent's act on an intent is refused above")
        }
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
        Act::Proposed {
            claim,
            imported,
            attach,
            ..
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
        Act::Deprecated { versions, .. } => {
            if entry.rules < DEPRECATIONS {
                return Err(format!(
                    "a deprecation comes with rule set {DEPRECATIONS}: this one is of rule set {}",
                    entry.rules
                ));
            }
            check_deprecated(state, versions)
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
    if rules >= SUPERSESSIONS {
        check_includes_stay(state, versions)?;
    }
    let verdict = whole("accept", "accepted", versions, &verdicts)?;
    if verdict == Verdict::Counts {
        check_accepted_relationships(state, versions)?;
        check_accepted_moves(state, versions)?;
    }
    Ok(verdict)
}

/// One deprecation of `versions`, judged whole: each is the accepted version
/// of its claim, of any kind, or none leaves force. A context goes only with
/// each accepted relationship that joins it and each accepted term that binds
/// it, since neither stands with no accepted context; any other claim that
/// names one of them stays in force
/// (boom-supersede-retires-an-accepted-claim).
fn check_deprecated(state: &State, versions: &[Named]) -> Result<Verdict, String> {
    for named in versions {
        let target = format!("{}@{}", named.name, named.version);
        let (claim, found) = find(state, &named.name, &named.version)
            .map_err(|why| naming(&named.name, &named.version, why))?;
        match claim.standing.as_deref() {
            Some(standing) if standing == named.version => {}
            Some(standing) => {
                return Err(format!(
                    "only an accepted version is deprecated: {target} is {}, and {}@{standing} is accepted",
                    found.status.as_str(),
                    named.name
                ))
            }
            None => {
                return Err(format!(
                    "only an accepted version is deprecated: {target} is {}, and {} has no accepted version",
                    found.status.as_str(),
                    named.name
                ))
            }
        }
    }
    for named in versions {
        let (claim, _) = find(state, &named.name, &named.version)?;
        if claim.kind != Kind::Context {
            continue;
        }
        let relationships = state
            .relationships_of(&claim.name)
            .into_iter()
            .map(|(joining, version, _)| (joining, version));
        let staying: Vec<String> = relationships
            .chain(state.language(&claim.name))
            .filter(|(other, version)| {
                !versions
                    .iter()
                    .any(|also| also.name == other.name && also.version == version.proposal.version)
            })
            .map(|(other, version)| {
                format!(
                    "the {} {}@{}",
                    other.kind.as_str(),
                    other.name,
                    version.proposal.version
                )
            })
            .collect();
        if !staying.is_empty() {
            return Err(format!(
                "the context {}@{} goes only with each relationship and each term that names it, in the same act: name {} too",
                named.name,
                named.version,
                staying.join(", ")
            ));
        }
    }
    Ok(Verdict::Counts)
}

/// The terms that one accept of `versions` moves to their contexts, judged
/// whole: each context is accepted before the accept or with it, and no
/// other version of the accept takes the place of the version that it
/// moves, since the accept takes that version out of force and a person
/// names one that replaces it (a-term-binds-one-repository).
fn check_accepted_moves(state: &State, versions: &[Named]) -> Result<(), String> {
    for named in versions {
        let (claim, found) = find(state, &named.name, &named.version)?;
        let Some((wider, moved)) = state.moved_from(claim, found) else {
            continue;
        };
        let target = format!("{}@{}", named.name, named.version);
        let context = claim.binding.context().unwrap_or_default();
        let stands = versions.iter().any(|also| also.name == context)
            || state
                .named(context)
                .iter()
                .any(|claim| claim.standing.is_some());
        if !stands {
            return Err(format!(
                "{target}: the context {context} has no accepted version: a term moves to an accepted context, accepted before it or in the same accept"
            ));
        }
        let place = &moved.proposal.version;
        for also in versions.iter().filter(|also| *also != named) {
            let (other, version) = find(state, &also.name, &also.version)?;
            let moves_it = state
                .moved_from(other, version)
                .is_some_and(|(from, _)| from.key() == wider.key());
            if moves_it || other.key() == wider.key() {
                return Err(format!(
                    "{target} and {}@{} each take the place of {}@{place}, the accepted term of {}: an accept takes one version that replaces it",
                    also.name,
                    also.version,
                    wider.name,
                    wider.binding.words()
                ));
            }
        }
    }
    Ok(())
}

/// The relationships that one accept of `versions` takes, judged whole: a
/// relationship stands only between two contexts that are accepted before
/// it or with it, and where the accept leaves two contexts with more than
/// one accepted relationship, each names its terms
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
fn check_accepted_relationships(state: &State, versions: &[Named]) -> Result<(), String> {
    let taken: Vec<(&Named, &Relationship)> = versions
        .iter()
        .filter_map(|named| {
            let (_, found) = find(state, &named.name, &named.version).ok()?;
            Some((named, found.proposal.relationship.as_ref()?))
        })
        .collect();
    for (named, relationship) in &taken {
        let lacking: Vec<&str> = relationship
            .contexts()
            .into_iter()
            .filter_map(|stored| Some(stored.split_once('@')?.0))
            .filter(|context| {
                !versions.iter().any(|also| also.name == *context)
                    && !state
                        .named(context)
                        .iter()
                        .any(|claim| claim.standing.is_some())
            })
            .collect();
        let why = match lacking.as_slice() {
            [] => continue,
            [one] => format!("the context {one} has no accepted version"),
            _ => format!(
                "the contexts {} have no accepted version",
                lacking.join(" and ")
            ),
        };
        return Err(format!(
            "{}@{}: {why}: a relationship stands between two accepted contexts, accepted before it or in the same accept",
            named.name, named.version
        ));
    }
    // Each relationship that is accepted once the accept counts, at the
    // version that then stands.
    let after: Vec<(&str, &str, &Relationship)> = state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Relationship)
        .filter_map(|claim| {
            let version = versions
                .iter()
                .find(|named| named.name == claim.name)
                .map(|named| named.version.as_str())
                .or(claim.standing.as_deref())?;
            let relationship = claim.version(version)?.proposal.relationship.as_ref()?;
            Some((claim.name.as_str(), version, relationship))
        })
        .collect();
    for (_, relationship) in &taken {
        let of_pair: Vec<&(&str, &str, &Relationship)> = after
            .iter()
            .filter(|(_, _, other)| other.pair() == relationship.pair())
            .collect();
        let unnamed: Vec<String> = of_pair
            .iter()
            .filter(|(_, _, other)| other.terms.is_empty())
            .map(|(name, version, _)| format!("{name}@{version}"))
            .collect();
        if of_pair.len() > 1 && !unnamed.is_empty() {
            return Err(format!(
                "{} would have {} accepted relationships, and each of several names its terms: {} {} none",
                relationship.pair().join(" and "),
                of_pair.len(),
                unnamed.join(" and "),
                if unnamed.len() == 1 { "names" } else { "name" }
            ));
        }
    }
    Ok(())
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

/// The version that `named` names, where the state holds it.
fn version_of<'a>(state: &'a State, named: &crate::entry::Named) -> Option<&'a Version> {
    state
        .holding(&named.name, &named.version)?
        .version(&named.version)
}

/// The narratives of one accept: none includes a version that the same
/// accept takes out of force, where a version of the accept supersedes
/// its claim, the accept names a newer version of its claim, or a version
/// of the accept moves it, a term, to a context. The narrative would explain a rule that no longer holds as soon as it is
/// accepted.
fn check_includes_stay(state: &State, versions: &[crate::entry::Named]) -> Result<(), String> {
    for narrative in versions {
        let Some(found) = version_of(state, narrative) else {
            continue;
        };
        for include in &found.proposal.includes {
            let (target, meant) = claim::edge(include)?;
            // Only the accepted version of a claim leaves force.
            let Some(included) = state
                .holding(target, meant)
                .filter(|claim| claim.standing.as_deref() == Some(meant))
            else {
                continue;
            };
            // Two terms of one name, each of its own binding, are two
            // claims, so a claim is told by its key.
            let Some(by) = versions.iter().find(|named| {
                let amends = named.version != meant
                    && state
                        .holding(&named.name, &named.version)
                        .is_some_and(|claim| claim.key() == included.key());
                amends
                    || superseded_by(state, &named.name, &named.version)
                        .iter()
                        .any(|left| left.key() == included.key())
            }) else {
                continue;
            };
            return Err(format!(
                "the narrative {}@{} includes {include}, which {}@{} takes out of force in the same accept: an accept takes no claim out of force that its narrative includes",
                narrative.name, narrative.version, by.name, by.version
            ));
        }
    }
    Ok(())
}

/// The supersessions of one accept: no version it names supersedes a
/// claim of which it names a version too, and no two versions it names
/// supersede one claim, since the accept of a version that supersedes
/// takes each claim it names out of force. Each version is judged
/// against the state before the entry, so an accept of both would take
/// out of force a version that the person did not name.
fn check_supersessions_of(state: &State, versions: &[crate::entry::Named]) -> Result<(), String> {
    let mut superseding: Vec<(&crate::entry::Named, &str, &str)> = Vec::new();
    for named in versions {
        let supersessions = version_of(state, named)
            .map(|version| version.proposal.supersessions())
            .unwrap_or_default();
        for supersession in supersessions {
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

/// Whether `proposal`, which has the version of `held`, a version of
/// `claim`, holds other words: a version is 48 bits of its content's hash,
/// so two texts can have one. A claim read short holds no more of a version
/// than its statement, its scenarios, its body and its base.
fn other_words(claim: &Claim, held: &Proposal, proposal: &Proposal) -> bool {
    if claim.whole {
        return held != proposal;
    }
    held.statement != proposal.statement
        || held.scenarios != proposal.scenarios
        || held.body != proposal.body
        || held.base != proposal.base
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
        if other_words(held, &version.proposal, proposal) {
            return Err(format!(
                "the log holds {name}@{} with other words, by entry {}: this proposal does not repeat it",
                proposal.version, version.proposed_in
            ));
        }
        // The content of a version that left force is its version again,
        // which no accept takes: nothing would wait on a person.
        if rules >= SUPERSESSIONS && held.left_force() && version.stood() {
            return Err(format!(
                "{name}@{} left force{}: the claim comes back in a version of other content, as a first version",
                proposal.version,
                superseded_words(state, held)
            ));
        }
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
    let binding = if proposal.kind == Kind::Term {
        Binding::of_term(name, repositories(attach), contexts(attach))?
    } else {
        Binding::System
    };
    let claim = state.claims.get(&key(name, Some(&binding)));
    // The wider term whose accepted version it moves to its context, where
    // it is of a term's move.
    let mut moved = None;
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
            // A claim that left force comes back as a first version: no
            // accept takes a version that builds on one that stood and is
            // no longer accepted.
            if rules >= SUPERSESSIONS && claim.left_force() && claim.builds_on_stood(base) {
                return Err(format!(
                    "the claim {name} left force{}: propose it with no --amends, as a first version",
                    superseded_words(state, claim)
                ));
            }
            moved = state.moved_by(claim, base).map(|(wider, _)| wider);
        }
        (Some(base), _) => {
            let Some(other) = state
                .holding(name, base)
                .filter(|other| proposal.kind == Kind::Term && other.kind == Kind::Term)
            else {
                return Err(format!("the claim {name} has no version {base}"));
            };
            check_move(claim, other, base, &binding)?;
            moved = Some(other);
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
    for supersession in proposal.supersessions() {
        check_superseded(state, &supersession.claim)?;
    }
    if proposal.kind == Kind::Narrative && rules >= ONE_LEVEL {
        check_level(proposal, attach)?;
    }
    if proposal.kind == Kind::Narrative || rules >= ANY_CLAIM {
        let claims: Vec<Key> = claim.into_iter().chain(moved).map(Claim::key).collect();
        check_answers(state, proposal, &claims)?;
    } else if !proposal.answers.is_empty() {
        return Err(format!(
            "only a narrative answers notes under rule set {rules}: {name} is {} {}",
            claim::article(proposal.kind),
            proposal.kind.as_str()
        ));
    }
    if proposal.kind == Kind::Outline {
        check_outline(state, proposal, attach, rules)?;
    }
    if let Some(relationship) = &proposal.relationship {
        check_relationship(state, name, relationship, attach, rules)?;
    }
    Ok(Verdict::Counts)
}

/// An amendment that binds `binding` where its base, `base`, is a version
/// of `other`, another term of its word: it is a move of the accepted term
/// of a repository or of the whole system to one context, and nothing
/// else. `own` is the context's own term of the word, where the store
/// holds one, which has no accepted version yet.
fn check_move(
    own: Option<&Claim>,
    other: &Claim,
    base: &str,
    binding: &Binding,
) -> Result<(), String> {
    let name = &other.name;
    let (Some(context), None) = (binding.context(), other.binding.context()) else {
        return Err(format!(
            "the term {name}@{base} binds {}, not {}: a term amends a version of its own binding or moves to one context from a repository or the whole system",
            other.binding.words(),
            binding.words()
        ));
    };
    if let Some(standing) = own.and_then(|own| own.standing.as_deref()) {
        return Err(format!(
            "{name}@{standing} is the accepted term of {}: amend it, with --amends {standing}",
            binding.words()
        ));
    }
    if other.standing.as_deref() == Some(base) {
        return Ok(());
    }
    let status = other
        .version(base)
        .map_or("not there", |found| found.status.as_str());
    let accepted = other
        .standing
        .as_deref()
        .map_or_else(String::new, |standing| {
            format!(", and {name}@{standing} is accepted")
        });
    Err(format!(
        "only an accepted term moves to a context: {name}@{base} is {status}{accepted}. A term of {context} can be proposed with no --amends"
    ))
}

/// What a relationship binds, for each refusal of another binding.
pub const BINDS_ITS_CONTEXTS: &str = "a relationship binds the repositories of its two contexts";

/// The relationship of the claim `name`: each of its contexts is a version
/// of a context that no person rejected and no author withdrew, each of its
/// terms a version of a term, each term one time, and it binds the
/// repositories of its contexts. A term crosses in one relationship of two
/// contexts, so no accepted or proposed version of another relationship of
/// the two names a term of it, at any version of the term, whatever the
/// direction and the pattern of either; from rule set [`CONTEXT_TERMS`],
/// each term of one word is that term
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
fn check_relationship(
    state: &State,
    name: &str,
    relationship: &Relationship,
    attach: Option<&Attach>,
    rules: u32,
) -> Result<(), String> {
    let same =
        |one: &Key, other: &Key| one == other || (rules >= CONTEXT_TERMS && one.0 == other.0);
    let mut named: Vec<String> = Vec::new();
    for stored in relationship.contexts() {
        let (target, version) = claim::edge(stored)?;
        let (context, found) = find(state, target, version)?;
        if context.kind != Kind::Context {
            return Err(format!(
                "{target} is not a context: it is {} {}",
                claim::article(context.kind),
                context.kind.as_str()
            ));
        }
        if matches!(found.status, Status::Rejected | Status::Withdrawn) {
            return Err(format!(
                "a relationship joins two contexts of the store: {stored} is {}",
                found.status.as_str()
            ));
        }
        named.extend(found.repositories.iter().cloned());
    }
    named.sort();
    named.dedup();
    if repositories(attach) != named.as_slice() {
        return Err(format!(
            "{BINDS_ITS_CONTEXTS}: {name} binds {}, and its contexts bind {}",
            crate::repository::words(repositories(attach)),
            crate::repository::words(&named)
        ));
    }
    let mut terms: Vec<Key> = Vec::with_capacity(relationship.terms.len());
    for crossing in &relationship.terms {
        let (target, version) = claim::edge(&crossing.term)?;
        let (term, _) = find(state, target, version)
            .map_err(|why| format!("the term {}: {why}", crossing.term))?;
        if term.kind != Kind::Term {
            return Err(format!(
                "{target} is not a term: it is {} {}",
                claim::article(term.kind),
                term.kind.as_str()
            ));
        }
        if terms.iter().any(|before| same(before, &term.key())) {
            return Err(crate::relationship::names_twice(target));
        }
        terms.push(term.key());
    }
    let others = state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Relationship && claim.name != name)
        .flat_map(|claim| claim.versions.iter().map(move |version| (claim, version)))
        .filter(|(_, version)| matches!(version.status, Status::Accepted | Status::Proposed));
    for (claim, version) in others {
        let Some(other) = &version.proposal.relationship else {
            continue;
        };
        if other.pair() != relationship.pair() {
            continue;
        }
        for crossing in &other.terms {
            let (target, meant) = claim::edge(&crossing.term)?;
            if state
                .holding(target, meant)
                .is_some_and(|term| terms.iter().any(|named| same(named, &term.key())))
            {
                return Err(format!(
                    "{target} crosses {}@{} already, which is {}: between two contexts, a term crosses in one relationship alone",
                    claim.name,
                    version.proposal.version,
                    version.status.as_str()
                ));
            }
        }
    }
    Ok(())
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
/// rejected or has left force, so a store has one book. From rule set [`LAYOUTS`] its body is
/// its layout, which the judge checks where it is given the body.
fn check_outline(
    state: &State,
    proposal: &Proposal,
    attach: Option<&Attach>,
    rules: u32,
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
                && !crate::view::closed(other)
                && other.versions.iter().any(|version| {
                    !matches!(version.status, Status::Rejected | Status::Withdrawn)
                        && version.proposal.view.as_deref() == Some(claim::BOOK)
                })
        }) {
            return Err(format!(
                "a store has one design book, and the outline {} is its outline: amend it, or reject or deprecate each of its versions first",
                other.name
            ));
        }
    }
    let layout = proposal
        .body
        .as_ref()
        .and_then(|body| state.layouts.get(body));
    if let (Some(layout), true) = (layout, rules >= LAYOUTS) {
        layout
            .as_ref()
            .map_err(Clone::clone)?
            .check(&proposal.narratives, |name| {
                state.repositories.contains_key(name)
            })?;
    }
    Ok(())
}

/// The answers of a new version of a claim: one to each open note of the
/// claim, and none to a note that does not exist, is of another claim or
/// is not open. A note stays open until a version answers it. `claims` are
/// the keys of the claim that the version is of, where the store holds it,
/// and of the wider term that it moves to a context: a term's notes are
/// those of what it binds.
fn check_answers(state: &State, proposal: &Proposal, claims: &[Key]) -> Result<(), String> {
    let name = &proposal.name;
    let of_claim = |note: &Note| {
        state
            .holding(&note.claim, &note.version)
            .is_some_and(|claim| claims.contains(&claim.key()))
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
        let base = base.or_else(|| {
            let (_, moved) = state.moved_from(claim, found)?;
            Some(moved.proposal.version.as_str())
        });
        let builds_on = base.map_or("no version".to_owned(), |base| format!("{name}@{base}"));
        return Err(match &claim.standing {
            Some(standing) => format!(
                "{name}@{standing} is accepted, and {name}@{version} builds on {builds_on}: propose its words again amending {standing}"
            ),
            None => format!("{name}@{version} builds on {builds_on}, which is not accepted"),
        });
    }
    // A term moves to its context while the version that it moves is still
    // the accepted one of the wider term, which its accept takes out of
    // force (a-term-binds-one-repository).
    if let Some((wider, moved)) = state.moved_from(claim, found) {
        let meant = &moved.proposal.version;
        if wider.standing.as_ref() != Some(meant) {
            let now = match &wider.standing {
                Some(standing) => format!("{name}@{standing} is accepted"),
                None => format!(
                    "the term {name} of {} has no accepted version",
                    wider.binding.words()
                ),
            };
            return Err(format!(
                "{name}@{version} moves {name}@{meant} from {} to {}, and {name}@{meant} is no longer accepted: {now}",
                wider.binding.words(),
                claim.binding.words()
            ));
        }
    }
    // A version that supersedes is accepted while each version it names
    // is still the accepted version of its claim, and its accept takes
    // each of those claims out of force
    // (boom-supersede-retires-an-accepted-claim).
    for supersession in found.proposal.supersessions() {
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
            correlation,
        } => {
            let binding = if claim.kind == Kind::Term {
                Binding::of_term(
                    &claim.name,
                    repositories(attach.as_ref()),
                    contexts(attach.as_ref()),
                )
                .expect("a counted term binds one of the three")
            } else {
                Binding::System
            };
            let entry_claim = state
                .claims
                .entry(key(&claim.name, Some(&binding)))
                .or_insert_with(|| Claim {
                    name: claim.name.clone(),
                    kind: claim.kind,
                    binding,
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
                correlation: correlation.clone(),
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
        Act::Deprecated { versions, .. } => {
            for named in versions {
                let claim = state
                    .holding_mut(&named.name, &named.version)
                    .expect("a counted deprecation's claim");
                claim.standing = None;
                claim
                    .version_mut(&named.version)
                    .expect("a counted deprecation's version")
                    .status = Status::Deprecated;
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
    // The version that it moves to a context, which leaves force.
    let moved = find(state, name, version)
        .ok()
        .and_then(|(claim, found)| state.moved_from(claim, found))
        .map(|(_, moved)| moved.proposal.version.clone());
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
    let supersedes = accepted.proposal.supersessions().to_vec();
    claim.standing = Some(version.to_owned());
    // Each version it supersedes, or the one it moves to a context, leaves
    // force, where it is still the accepted version of its claim; its own
    // entry stays as it is (boom-supersede-retires-an-accepted-claim).
    let retired = supersedes
        .iter()
        .filter_map(|supersession| supersession.claim.split_once('@'))
        .chain(moved.as_deref().map(|moved| (name, moved)));
    for (target, meant) in retired {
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

/// Each claim that the accept of the version `name@version` of `state`
/// takes out of force, where `state` holds it: those that it supersedes, in
/// the order that it names them, or the wider term that it moves to a
/// context.
pub fn superseded_by<'a>(state: &'a State, name: &str, version: &str) -> Vec<&'a Claim> {
    let Some((claim, found)) = state
        .holding(name, version)
        .and_then(|claim| Some((claim, claim.version(version)?)))
    else {
        return Vec::new();
    };
    found
        .proposal
        .supersessions()
        .iter()
        .filter_map(|supersession| supersession.claim.split_once('@'))
        .filter_map(|(target, meant)| state.holding(target, meant))
        .chain(state.moved_from(claim, found).map(|(wider, _)| wider))
        .collect()
}

/// The version, `<name>@<version>`, whose accept took the claim `left` out
/// of force, where `state` holds it: the one that stood and names the
/// version of `left` that a person accepted last.
fn superseding_of(state: &State, left: &Claim) -> Option<String> {
    let last = left
        .versions
        .iter()
        .filter(|version| version.stood())
        .max_by_key(|version| version.decided_in)?;
    let target = format!("{}@{}", left.name, last.proposal.version);
    state.claims.values().find_map(|claim| {
        claim
            .versions
            .iter()
            .filter(|version| version.stood())
            .find(|version| {
                version
                    .proposal
                    .supersessions()
                    .iter()
                    .any(|one| one.claim == target)
            })
            .map(|version| format!("{}@{}", claim.name, version.proposal.version))
    })
}

/// What took the claim `left` out of force, as a refusal says it after
/// `left force`: `, superseded by <name>@<version>`, or `, deprecated`.
fn superseded_words(state: &State, left: &Claim) -> String {
    let last = left
        .versions
        .iter()
        .filter(|version| version.stood())
        .max_by_key(|version| version.decided_in);
    if last.is_some_and(|version| version.status == Status::Deprecated) {
        return ", deprecated".to_owned();
    }
    superseding_of(state, left)
        .map(|by| format!(", superseded by {by}"))
        .unwrap_or_default()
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
    use crate::relationship::{Crossing, DownstreamRole, Parties, Pattern, Side};

    /// Two invariants of one name, one version and two statements: a version
    /// is 48 bits of its content's hash, and these two share them.
    fn one_version_of_two_statements() -> [Proposal; 2] {
        [
            "Every amount names its currency, case 4488863.",
            "Every amount names its currency, case 28870815.",
        ]
        .map(|statement| {
            Proposal::new(
                Kind::Invariant,
                "money-has-currency",
                statement,
                Vec::new(),
                None,
                None,
                None,
            )
        })
    }

    /// A proposal whose version the log holds with other words is refused by
    /// its name, and the same words again repeat it.
    #[test]
    fn a_proposal_whose_version_the_log_holds_with_other_words() {
        let [first, other] = one_version_of_two_statements();
        assert_eq!(first.version, other.version);
        let mut state = State::default();
        let proposed = |claim: &Proposal| Entry {
            at: 1_763_424_600,
            rules: RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(claim.clone()),
                imported: None,
                attach: None,
                correlation: None,
            },
        };
        let entry = proposed(&first);
        apply(&mut state, 2, &entry.signed_part(), &entry);
        let judged = |entry: &Entry, state: &State| {
            judge(state, entry, &entry.signed_part(), Proof::Unsigned)
        };
        assert_eq!(judged(&entry, &state), Verdict::Repeats(2));
        assert_eq!(
            judged(&proposed(&other), &state),
            Verdict::Refused(format!(
                "the log holds money-has-currency@{} with other words, by entry 2: this proposal does not repeat it",
                other.version
            ))
        );
    }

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
                correlation: None,
            }
        };
        let mut insert = |kind, name: &str, repositories: &[&str], status| {
            let version = version(kind, name, repositories, status);
            state.claims.insert(
                key(name, None),
                Claim {
                    name: name.to_owned(),
                    kind,
                    binding: Binding::System,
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
                    correlation: None,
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

    const PROPOSED: Status = Status::Proposed;
    const ACCEPTED: Status = Status::Accepted;

    fn of_shop() -> Binding {
        Binding::Repository("shop".to_owned())
    }

    /// The relationships' tests' state: the contexts `catalog`, `checkout`
    /// and `shipping` of `shop` and `ledger` of `books`, and the terms
    /// `price`, in two versions, and `money`, each accepted.
    fn shop() -> State {
        let mut state = State::default();
        for (name, repository) in [
            ("catalog", "shop"),
            ("checkout", "shop"),
            ("shipping", "shop"),
            ("ledger", "books"),
        ] {
            let context = Proposal::context(
                name,
                "It owns its part.",
                None,
                None,
                &[format!("{repository}:src/{name}/**")],
            );
            hold(&mut state, context, &[repository], None, ACCEPTED);
        }
        for (name, meaning) in [
            ("price", "What a thing costs."),
            ("money", "An amount and its currency."),
        ] {
            let term = Proposal::term(name, meaning, None, None, &of_shop(), &[]);
            hold(&mut state, term, &["shop"], Some(&of_shop()), ACCEPTED);
        }
        let first = version_of(&state, "price");
        let second = Proposal::term(
            "price",
            "What a thing costs, with tax.",
            None,
            Some(first),
            &of_shop(),
            &[],
        );
        hold(&mut state, second, &["shop"], Some(&of_shop()), PROPOSED);
        state
    }

    /// Puts `proposal` into `state`, at `status`.
    fn hold(
        state: &mut State,
        proposal: Proposal,
        repositories: &[&str],
        term: Option<&Binding>,
        status: Status,
    ) {
        let claim = state
            .claims
            .entry(key(&proposal.name, term))
            .or_insert_with(|| Claim {
                name: proposal.name.clone(),
                kind: proposal.kind,
                binding: term.cloned().unwrap_or_default(),
                standing: None,
                versions: Vec::new(),
                whole: true,
            });
        if status == ACCEPTED {
            claim.standing = Some(proposal.version.clone());
        }
        claim.versions.push(Version {
            proposal,
            repositories: repositories.iter().map(|&name| name.to_owned()).collect(),
            contexts: Vec::new(),
            proposer: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            proposed_in: 2,
            status,
            decided_by: (status == ACCEPTED).then_some("ada".to_owned()),
            decided_in: (status == ACCEPTED).then_some(3),
            reason: None,
            imported: None,
            correlation: None,
        });
    }

    /// The first version of the claim `name` in `state`.
    fn version_of(state: &State, name: &str) -> String {
        state.named(name)[0].versions[0].proposal.version.clone()
    }

    /// The first version of `name` in `state`, as an edge names it.
    fn at(state: &State, name: &str) -> String {
        format!("{name}@{}", version_of(state, name))
    }

    /// A relationship `name` with `up` upstream of `down`, crossed by
    /// `terms`, each an edge, which `up` defines.
    fn relating(state: &State, name: &str, [up, down]: [&str; 2], terms: &[String]) -> Proposal {
        let relationship = Relationship {
            pattern: Pattern::Conformist,
            parties: Parties::Sides {
                upstream: Side {
                    context: at(state, up),
                    roles: Vec::new(),
                },
                downstream: Side {
                    context: at(state, down),
                    roles: vec![DownstreamRole::Conformist],
                },
            },
            terms: crossings(terms, &at(state, up)),
        };
        related(name, relationship, None)
    }

    /// A shared kernel `name` of `catalog` and `checkout`.
    fn kernel(state: &State, name: &str, terms: &[String]) -> Proposal {
        let relationship = Relationship {
            pattern: Pattern::SharedKernel,
            parties: Parties::Equals(vec![at(state, "catalog"), at(state, "checkout")]),
            terms: crossings(terms, &at(state, "catalog")),
        };
        related(name, relationship, None)
    }

    fn crossings(terms: &[String], context: &str) -> Vec<Crossing> {
        terms
            .iter()
            .map(|term| Crossing {
                term: term.clone(),
                context: context.to_owned(),
            })
            .collect()
    }

    fn related(name: &str, relationship: Relationship, base: Option<String>) -> Proposal {
        let mut proposal = Proposal::new(
            Kind::Relationship,
            name,
            "They share one model.",
            Vec::new(),
            None,
            base,
            None,
        );
        proposal.relationship = Some(relationship);
        proposal.version = proposal.fingerprint(None);
        proposal
    }

    /// The judge's verdict on `proposal`, of the rule set `rules`, that
    /// binds `repositories`.
    fn judged(state: &State, proposal: &Proposal, repositories: &[&str], rules: u32) -> Verdict {
        let entry = Entry {
            at: 1,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(proposal.clone()),
                imported: None,
                attach: (!repositories.is_empty()).then(|| Attach {
                    repositories: repositories.iter().map(|&name| name.to_owned()).collect(),
                    contexts: Vec::new(),
                }),
                correlation: None,
            },
        };
        judge(state, &entry, &entry.signed_part(), Proof::Unsigned)
    }

    /// Why the judge refuses `proposal`, which binds `shop`.
    fn refused(state: &State, proposal: &Proposal) -> String {
        match judged(state, proposal, &["shop"], RULES) {
            Verdict::Refused(why) => why,
            other => panic!("{other:?}"),
        }
    }

    const PAIR: [&str; 2] = ["catalog", "checkout"];

    #[test]
    fn a_relationship_comes_with_its_rule_set() {
        let state = shop();
        let one = relating(&state, "one", PAIR, &[]);
        assert_eq!(judged(&state, &one, &["shop"], RULES), Verdict::Counts);
        for rules in [10, 11] {
            assert_eq!(
                judged(&state, &one, &["shop"], rules),
                Verdict::Refused(format!(
                    "a relationship comes with rule set 12: this one is of rule set {rules}"
                ))
            );
        }
    }

    #[test]
    fn a_relationship_joins_two_contexts_of_the_store() {
        let mut state = shop();
        let price = at(&state, "price");
        let mut other = relating(&state, "one", PAIR, &[]);
        let mut to = |context: &str| {
            if let Some(Parties::Sides { upstream, .. }) =
                other.relationship.as_mut().map(|found| &mut found.parties)
            {
                context.clone_into(&mut upstream.context);
            }
            other.version = other.fingerprint(None);
            other.clone()
        };
        for (context, words) in [
            ("catalogue@0123456789ab", "no claim has the name catalogue"),
            (
                "catalog@0123456789ab",
                "the claim catalog has no version 0123456789ab",
            ),
            (&price, "price is not a context: it is a term"),
        ] {
            let why = refused(&state, &to(context));
            assert!(why.contains(words), "{words}: {why}");
        }
        let one = relating(&state, "one", PAIR, &[]);
        for status in [Status::Rejected, Status::Withdrawn] {
            let catalog = state.claims.get_mut(&key("catalog", None)).unwrap();
            catalog.standing = None;
            catalog.versions[0].status = status;
            let why = refused(&state, &one);
            assert!(why.contains(&format!("is {}", status.as_str())), "{why}");
        }
        state
            .claims
            .get_mut(&key("catalog", None))
            .unwrap()
            .versions[0]
            .status = PROPOSED;
        assert_eq!(judged(&state, &one, &["shop"], RULES), Verdict::Counts);
    }

    #[test]
    fn a_relationship_binds_the_repositories_of_its_contexts() {
        let state = shop();
        let one = relating(&state, "one", ["catalog", "ledger"], &[]);
        assert_eq!(
            judged(&state, &one, &["books", "shop"], RULES),
            Verdict::Counts
        );
        for bound in [&["shop"][..], &["books", "docs", "shop"], &[]] {
            let Verdict::Refused(why) = judged(&state, &one, bound, RULES) else {
                panic!("{bound:?} counts");
            };
            assert!(why.starts_with(BINDS_ITS_CONTEXTS), "{why}");
        }
    }

    #[test]
    fn a_relationship_names_terms_of_the_store() {
        let state = shop();
        let price = at(&state, "price");
        let newer = format!(
            "price@{}",
            state.named("price")[0].versions[1].proposal.version
        );
        for (terms, words) in [
            (
                vec![at(&state, "shipping")],
                "shipping is not a term: it is a context",
            ),
            (
                vec!["cost@0123456789ab".to_owned()],
                "no claim has the name cost",
            ),
            (vec![price, newer], "it names price two times"),
        ] {
            let why = refused(&state, &relating(&state, "one", PAIR, &terms));
            assert!(why.contains(words), "{words}: {why}");
        }
    }

    #[test]
    fn a_relationship_beside_another_of_its_pair() {
        let mut state = shop();
        let price = at(&state, "price");
        let money = at(&state, "money");
        let newer = format!(
            "price@{}",
            state.named("price")[0].versions[1].proposal.version
        );
        let first = relating(&state, "first", PAIR, std::slice::from_ref(&price));
        hold(&mut state, first.clone(), &["shop"], None, ACCEPTED);
        let turned = ["checkout", "catalog"];
        // Each upstream of the other, a shared kernel beside it, a pair
        // that shares one context alone, and one with no term yet.
        for counts in [
            relating(&state, "second", turned, std::slice::from_ref(&money)),
            kernel(&state, "second", std::slice::from_ref(&money)),
            relating(
                &state,
                "second",
                ["catalog", "shipping"],
                std::slice::from_ref(&price),
            ),
            relating(&state, "second", turned, &[]),
        ] {
            assert_eq!(judged(&state, &counts, &["shop"], RULES), Verdict::Counts);
        }
        for (term, second) in [
            (
                &price,
                relating(&state, "second", turned, std::slice::from_ref(&price)),
            ),
            (
                &newer,
                kernel(&state, "second", std::slice::from_ref(&newer)),
            ),
        ] {
            assert_eq!(
                refused(&state, &second),
                format!(
                    "price crosses first@{} already, which is accepted: between two contexts, a term crosses in one relationship alone",
                    first.version
                ),
                "{term}"
            );
        }
        // An amendment is held to the other relationships, and never to
        // the versions of its own.
        let mut amended = relating(&state, "first", turned, std::slice::from_ref(&price));
        amended.base = Some(first.version.clone());
        amended.version = amended.fingerprint(None);
        assert_eq!(judged(&state, &amended, &["shop"], RULES), Verdict::Counts);
        let second = kernel(&state, "second", std::slice::from_ref(&money));
        hold(&mut state, second.clone(), &["shop"], None, PROPOSED);
        let mut taking = kernel(&state, "second", std::slice::from_ref(&price));
        taking.base = Some(second.version.clone());
        taking.version = taking.fingerprint(None);
        assert!(refused(&state, &taking).starts_with("price crosses first@"));
        // A rejected version holds its terms no longer.
        state.claims.get_mut(&key("first", None)).unwrap().versions[0].status = Status::Rejected;
        assert_eq!(judged(&state, &taking, &["shop"], RULES), Verdict::Counts);
    }

    /// The versions `names` of `state` as an accept names them.
    fn taken(state: &State, names: &[&str]) -> Vec<Named> {
        names
            .iter()
            .map(|name| Named {
                name: (*name).to_owned(),
                version: version_of(state, name),
            })
            .collect()
    }

    #[test]
    fn a_relationship_is_accepted_between_accepted_contexts() {
        let mut state = shop();
        let one = relating(&state, "one", PAIR, &[]);
        hold(&mut state, one.clone(), &["shop"], None, PROPOSED);
        assert_eq!(
            check_accepted(&state, "ada", &taken(&state, &["one"])),
            Ok(Verdict::Counts)
        );
        for name in PAIR {
            let context = state.claims.get_mut(&key(name, None)).unwrap();
            context.standing = None;
            context.versions[0].status = PROPOSED;
            context.versions[0].decided_by = None;
        }
        for (names, words) in [
            (
                &["one"][..],
                "the contexts catalog and checkout have no accepted version",
            ),
            (
                &["one", "catalog"],
                "the context checkout has no accepted version",
            ),
        ] {
            let why = check_accepted(&state, "ada", &taken(&state, names)).unwrap_err();
            assert!(
                why.starts_with(&format!("one@{}: {words}", one.version)),
                "{why}"
            );
        }
        assert_eq!(
            check_accepted(
                &state,
                "ada",
                &taken(&state, &["one", "catalog", "checkout"])
            ),
            Ok(Verdict::Counts)
        );
    }

    #[test]
    fn a_relationship_that_names_no_term_is_accepted_alone() {
        let mut state = shop();
        let none = relating(&state, "none", PAIR, &[]);
        let money = relating(
            &state,
            "with-money",
            ["checkout", "catalog"],
            &[at(&state, "money")],
        );
        hold(&mut state, none.clone(), &["shop"], None, PROPOSED);
        hold(&mut state, money, &["shop"], None, PROPOSED);
        let accepted =
            |state: &State, names: &[&str]| check_accepted(state, "ada", &taken(state, names));
        for alone in ["none", "with-money"] {
            assert_eq!(accepted(&state, &[alone]), Ok(Verdict::Counts));
        }
        let words = format!(
            "catalog and checkout would have 2 accepted relationships, and each of several names its terms: none@{} names none",
            none.version
        );
        assert_eq!(
            accepted(&state, &["none", "with-money"]),
            Err(words.clone())
        );
        // One accepted before is held to it as one of the same accept.
        for (before, after) in [("none", "with-money"), ("with-money", "none")] {
            let mut state = state.clone();
            let version = version_of(&state, before);
            let claim = state.claims.get_mut(&key(before, None)).unwrap();
            claim.standing = Some(version);
            claim.versions[0].status = ACCEPTED;
            assert_eq!(accepted(&state, &[after]), Err(words.clone()));
        }
    }

    fn of_context(name: &str) -> Binding {
        Binding::Context(name.to_owned())
    }

    /// The term `name` that binds `binding`, meaning `meaning`, whose base
    /// is `base`.
    fn term(name: &str, meaning: &str, base: Option<&str>, binding: &Binding) -> Proposal {
        Proposal::term(name, meaning, None, base.map(str::to_owned), binding, &[])
    }

    /// Puts the term `proposal`, which binds `binding`, into `state`, at
    /// `status`: a context at its first version.
    fn hold_term(state: &mut State, proposal: Proposal, binding: &Binding, status: Status) {
        let (name, version) = (proposal.name.clone(), proposal.version.clone());
        let repositories: Vec<&str> = binding.repository().into_iter().collect();
        hold(state, proposal, &repositories, Some(binding), status);
        if let Some(context) = binding.context() {
            let meant = at(state, context);
            let claim = state.claims.get_mut(&key(&name, Some(binding))).unwrap();
            let held = claim
                .versions
                .iter_mut()
                .find(|held| held.proposal.version == version)
                .unwrap();
            held.contexts = vec![meant];
        }
    }

    /// The judge's verdict on the term `proposal`, of the rule set `rules`,
    /// that binds `repositories` and `contexts`, each by name at its first
    /// version.
    fn judged_term(
        state: &State,
        proposal: &Proposal,
        repositories: &[&str],
        contexts: &[&str],
        rules: u32,
    ) -> Verdict {
        let entry = Entry {
            at: 1,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(proposal.clone()),
                imported: None,
                attach: Some(Attach {
                    repositories: repositories.iter().map(|&name| name.to_owned()).collect(),
                    contexts: contexts.iter().map(|name| at(state, name)).collect(),
                }),
                correlation: None,
            },
        };
        judge(state, &entry, &entry.signed_part(), Proof::Unsigned)
    }

    /// Asserts that `verdict` is a refusal that holds each of `words`.
    fn refused_with(verdict: &Verdict, words: &[&str]) {
        let Verdict::Refused(why) = verdict else {
            panic!("{verdict:?}");
        };
        for word in words {
            assert!(why.contains(word), "{word}: {why}");
        }
    }

    #[test]
    fn a_terms_binding_of_one_context_comes_with_rule_set_13() {
        let state = shop();
        let cart = term(
            "cart",
            "What a person will buy.",
            None,
            &of_context("checkout"),
        );
        assert_eq!(
            judged_term(&state, &cart, &[], &["checkout"], CONTEXT_TERMS),
            Verdict::Counts
        );
        for rules in [1, 12] {
            refused_with(
                &judged_term(&state, &cart, &[], &["checkout"], rules),
                &["a term of a context comes with rule set 13", "cart"],
            );
        }
        // A term of a repository is of every rule set.
        let sum = term("sum", "Amounts added.", None, &of_shop());
        assert_eq!(
            judged_term(&state, &sum, &["shop"], &[], 12),
            Verdict::Counts
        );
    }

    #[test]
    fn a_terms_binding_of_two_contexts_is_refused_with_the_way_out() {
        let state = shop();
        let cost = term("cost", "What is paid.", None, &of_context("catalog"));
        refused_with(
            &judged_term(&state, &cost, &[], &["catalog", "checkout"], RULES),
            &[
                "cost binds the contexts catalog and checkout",
                "Draw a context for the words that catalog and checkout share, and bind cost to that context",
            ],
        );
    }

    #[test]
    fn a_terms_binding_of_a_context_and_a_repository_is_refused() {
        let state = shop();
        let cost = term("cost", "What is paid.", None, &of_context("catalog"));
        for (repositories, contexts) in
            [(&["shop"][..], &["catalog"][..]), (&["books", "shop"], &[])]
        {
            refused_with(
                &judged_term(&state, &cost, repositories, contexts, RULES),
                &[claim::TERM_BINDS_ONE],
            );
        }
    }

    /// `shop` with a move of `money` to `context` that waits, giving the
    /// version of `money` that it moves and the move's.
    fn moving(state: &mut State, context: &str) -> (String, String) {
        let money = state.standing_term("money", of_shop()).unwrap().1;
        let from = money.proposal.version.clone();
        let binding = of_context(context);
        let moved = term("money", "An amount, in cents.", Some(&from), &binding);
        assert_eq!(
            judged_term(state, &moved, &[], &[context], RULES),
            Verdict::Counts
        );
        let version = moved.version.clone();
        hold_term(state, moved, &binding, PROPOSED);
        (from, version)
    }

    fn accept_of(versions: &[(&str, &str)]) -> Vec<Named> {
        versions
            .iter()
            .map(|(name, version)| Named {
                name: (*name).to_owned(),
                version: (*version).to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_moved_term_is_a_version_of_its_contexts_claim() {
        let mut state = shop();
        let (from, version) = moving(&mut state, "checkout");
        let claim = &state.claims[&key("money", Some(&of_context("checkout")))];
        let (wider, moved) = state
            .moved_from(claim, claim.version(&version).unwrap())
            .unwrap();
        assert_eq!(wider.binding, of_shop());
        assert_eq!(moved.proposal.version, from);
        assert_eq!(wider.standing.as_deref(), Some(from.as_str()));
        assert_eq!(
            check_accepted(&state, "ada", &accept_of(&[("money", &version)])),
            Ok(Verdict::Counts)
        );
    }

    #[test]
    fn a_moved_term_of_the_whole_system() {
        let mut state = shop();
        let link = term("link", "One hop.", None, &Binding::System);
        let from = link.version.clone();
        hold_term(&mut state, link, &Binding::System, ACCEPTED);
        let moved = term("link", "One hop.", Some(&from), &of_context("catalog"));
        assert_eq!(
            judged_term(&state, &moved, &[], &["catalog"], RULES),
            Verdict::Counts
        );
    }

    #[test]
    fn a_moved_term_whose_base_is_a_draft_is_refused() {
        let state = shop();
        // The second version of `price` waits.
        let draft = state.named("price")[0].versions[1].proposal.version.clone();
        let moved = term(
            "price",
            "What it costs.",
            Some(&draft),
            &of_context("catalog"),
        );
        refused_with(
            &judged_term(&state, &moved, &[], &["catalog"], RULES),
            &[
                "only an accepted term moves to a context",
                &draft,
                "A term of catalog can be proposed with no --amends",
            ],
        );
    }

    #[test]
    fn a_moved_term_of_a_context_that_has_the_word_is_refused() {
        let mut state = shop();
        let own = term("money", "Coins.", None, &of_context("catalog"));
        let version = own.version.clone();
        hold_term(&mut state, own, &of_context("catalog"), ACCEPTED);
        let from = state.standing_term("money", of_shop()).unwrap().1;
        let from = from.proposal.version.clone();
        let moved = term("money", "An amount.", Some(&from), &of_context("catalog"));
        refused_with(
            &judged_term(&state, &moved, &[], &["catalog"], RULES),
            &[&format!("money@{version}"), &format!("--amends {version}")],
        );
    }

    #[test]
    fn a_moved_term_goes_to_no_other_binding() {
        let mut state = shop();
        let own = term("cart", "What a person buys.", None, &of_context("catalog"));
        let cart = own.version.clone();
        hold_term(&mut state, own, &of_context("catalog"), ACCEPTED);
        let from = state.standing_term("money", of_shop()).unwrap().1;
        let money = from.proposal.version.clone();
        let words = "a term amends a version of its own binding or moves to one context from a repository or the whole system";
        // From a context to another, and to a repository.
        let moved = term("cart", "A cart.", Some(&cart), &of_context("checkout"));
        refused_with(
            &judged_term(&state, &moved, &[], &["checkout"], RULES),
            &[words],
        );
        let moved = term("cart", "A cart.", Some(&cart), &of_shop());
        refused_with(
            &judged_term(&state, &moved, &["shop"], &[], RULES),
            &[words],
        );
        // From a repository to another.
        let books = Binding::Repository("books".to_owned());
        let moved = term("money", "Coins.", Some(&money), &books);
        refused_with(
            &judged_term(&state, &moved, &["books"], &[], RULES),
            &[words],
        );
    }

    #[test]
    fn a_moved_term_answers_the_notes_of_the_wider_term() {
        let mut state = shop();
        let from = state.standing_term("money", of_shop()).unwrap().1;
        let from = from.proposal.version.clone();
        state.notes.insert(
            "0123456789ab".to_owned(),
            Note {
                name: "0123456789ab".to_owned(),
                claim: "money".to_owned(),
                version: from.clone(),
                paragraph: 0,
                fingerprint: String::new(),
                words: "Say which currency.".to_owned(),
                person: "ada".to_owned(),
                at: 1,
                noted_in: 4,
                selected: None,
                sent_in: None,
            },
        );
        let checkout = of_context("checkout");
        let mut moved = term("money", "An amount.", Some(&from), &checkout);
        refused_with(
            &judged_term(&state, &moved, &[], &["checkout"], RULES),
            &["0123456789ab"],
        );
        moved.answers = vec![claim::Answer {
            note: "0123456789ab".to_owned(),
            words: "Each amount names it.".to_owned(),
        }];
        moved.version = moved.fingerprint(Some(&checkout));
        assert_eq!(
            judged_term(&state, &moved, &[], &["checkout"], RULES),
            Verdict::Counts
        );
    }

    #[test]
    fn a_moved_term_keeps_its_move_in_a_second_draft() {
        let mut state = shop();
        let (from, first) = moving(&mut state, "checkout");
        let binding = of_context("checkout");
        let second = term(
            "money",
            "An amount and its currency, here.",
            Some(&first),
            &binding,
        );
        assert_eq!(
            judged_term(&state, &second, &[], &["checkout"], RULES),
            Verdict::Counts
        );
        let version = second.version.clone();
        hold_term(&mut state, second, &binding, PROPOSED);
        let claim = state.claims.get_mut(&key("money", Some(&binding))).unwrap();
        claim.versions[0].status = Status::Superseded;
        let claim = &state.claims[&key("money", Some(&binding))];
        let (_, moved) = state
            .moved_from(claim, claim.version(&version).unwrap())
            .unwrap();
        assert_eq!(moved.proposal.version, from);
        assert_eq!(
            check_accepted(&state, "ada", &accept_of(&[("money", &version)])),
            Ok(Verdict::Counts)
        );
    }

    #[test]
    fn a_moved_term_after_a_rejected_move() {
        let mut state = shop();
        let (from, _) = moving(&mut state, "checkout");
        let binding = of_context("checkout");
        let claim = state.claims.get_mut(&key("money", Some(&binding))).unwrap();
        claim.versions[0].status = Status::Rejected;
        claim.versions[0].decided_by = Some("ada".to_owned());
        claim.versions[0].decided_in = Some(5);
        claim.versions[0].reason = Some("Not now.".to_owned());
        let again = term("money", "An amount of one currency.", Some(&from), &binding);
        assert_eq!(
            judged_term(&state, &again, &[], &["checkout"], RULES),
            Verdict::Counts
        );
    }

    /// Accepts `version` of the context's term `money` in `state`, as a
    /// counted entry does.
    fn taken_in(state: &mut State, version: &str) {
        let entry = Entry {
            at: 1,
            rules: RULES,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::accepted("money", version),
        };
        apply(state, 9, &entry.signed_part(), &entry);
    }

    #[test]
    fn a_moved_term_accepted_retires_the_wider_term() {
        let mut state = shop();
        let (from, version) = moving(&mut state, "checkout");
        taken_in(&mut state, &version);
        let wider = &state.claims[&key("money", Some(&of_shop()))];
        assert_eq!(wider.standing, None);
        assert_eq!(wider.version(&from).unwrap().status, Status::Superseded);
        let own = &state.claims[&key("money", Some(&of_context("checkout")))];
        assert_eq!(own.standing.as_deref(), Some(version.as_str()));
        // A later version amends the context's own term, and moves none.
        let next = term(
            "money",
            "An amount of cents.",
            Some(&version),
            &of_context("checkout"),
        );
        assert_eq!(
            judged_term(&state, &next, &[], &["checkout"], RULES),
            Verdict::Counts
        );
        let named = next.version.clone();
        hold_term(&mut state, next, &of_context("checkout"), PROPOSED);
        let own = &state.claims[&key("money", Some(&of_context("checkout")))];
        assert!(state
            .moved_from(own, own.version(&named).unwrap())
            .is_none());
    }

    #[test]
    fn a_moved_term_whose_wider_term_changed_is_not_accepted() {
        let mut state = shop();
        let (from, version) = moving(&mut state, "checkout");
        let newer = term("money", "Cents.", Some(&from), &of_shop());
        let now = newer.version.clone();
        let wider = state
            .claims
            .get_mut(&key("money", Some(&of_shop())))
            .unwrap();
        wider.versions[0].status = Status::Superseded;
        hold_term(&mut state, newer, &of_shop(), ACCEPTED);
        let why = check_accepted(&state, "ada", &accept_of(&[("money", &version)])).unwrap_err();
        assert!(why.contains(&format!("money@{now} is accepted")), "{why}");
    }

    #[test]
    fn a_moved_term_waits_on_its_context() {
        let mut state = shop();
        let (_, version) = moving(&mut state, "checkout");
        let context = state.claims.get_mut(&key("checkout", None)).unwrap();
        context.standing = None;
        context.versions[0].status = PROPOSED;
        context.versions[0].decided_by = None;
        context.versions[0].decided_in = None;
        let why = check_accepted(&state, "ada", &accept_of(&[("money", &version)])).unwrap_err();
        assert!(
            why.contains("the context checkout has no accepted version"),
            "{why}"
        );
        let checkout = version_of(&state, "checkout");
        assert_eq!(
            check_accepted(
                &state,
                "ada",
                &accept_of(&[("money", &version), ("checkout", &checkout)])
            ),
            Ok(Verdict::Counts)
        );
    }

    #[test]
    fn a_moved_term_and_another_version_that_replaces_the_same_one() {
        let mut state = shop();
        let (from, first) = moving(&mut state, "checkout");
        let (_, second) = moving(&mut state, "catalog");
        let newer = term("money", "Cents.", Some(&from), &of_shop());
        let amended = newer.version.clone();
        hold_term(&mut state, newer, &of_shop(), PROPOSED);
        for other in [&second, &amended] {
            let why = check_accepted(
                &state,
                "ada",
                &accept_of(&[("money", &first), ("money", other)]),
            )
            .unwrap_err();
            for named in [&first, other, &from] {
                assert!(why.contains(&format!("money@{named}")), "{named}: {why}");
            }
        }
    }

    /// `shop` with the word `plan` accepted for the whole system, for
    /// `shop`, for `catalog` and for `checkout`.
    fn planned() -> State {
        let mut state = shop();
        for (meaning, binding) in [
            ("What is meant.", Binding::System),
            ("What the shop means.", of_shop()),
            ("What the catalog means.", of_context("catalog")),
            ("What checkout means.", of_context("checkout")),
        ] {
            let plan = term("plan", meaning, None, &binding);
            hold_term(&mut state, plan, &binding, ACCEPTED);
        }
        state
    }

    fn bindings(terms: &[(&Claim, &Version)], word: &str) -> Vec<Binding> {
        terms
            .iter()
            .filter(|(claim, _)| claim.name == word)
            .map(|(claim, _)| claim.binding.clone())
            .collect()
    }

    #[test]
    fn the_narrowest_term_of_a_word_at_each_level() {
        let state = planned();
        let of = |repository: &str, contexts: &[&str]| {
            let contexts: Vec<String> = contexts.iter().map(|&name| name.to_owned()).collect();
            bindings(&state.terms_of_file(repository, &contexts), "plan")
        };
        assert_eq!(of("shop", &["catalog"]), [of_context("catalog")]);
        assert_eq!(of("shop", &[]), [of_shop()]);
        assert_eq!(of("shop", &["shipping"]), [of_shop()]);
        assert_eq!(of("books", &[]), [Binding::System]);
        // A word that the context has no term of keeps its wider term.
        let terms = state.terms_of_file("shop", &["catalog".to_owned()]);
        assert_eq!(bindings(&terms, "money"), [of_shop()]);
    }

    #[test]
    fn the_narrowest_terms_of_a_file_of_two_contexts() {
        let state = planned();
        let both = ["checkout".to_owned(), "catalog".to_owned()];
        assert_eq!(
            bindings(&state.terms_of_file("shop", &both), "plan"),
            [of_context("catalog"), of_context("checkout")]
        );
    }

    #[test]
    fn the_narrowest_terms_of_several_files() {
        let state = planned();
        let files = [vec!["catalog".to_owned()], Vec::new()];
        assert_eq!(
            bindings(&state.standing_for_files("shop", &files), "plan"),
            [of_shop(), of_context("catalog")]
        );
        // With no file, a context's term hides nothing.
        assert_eq!(
            bindings(&state.standing_for(Some("shop"), &[]), "plan"),
            [of_shop()]
        );
    }

    #[test]
    fn the_narrowest_term_is_no_term_that_waits() {
        let mut state = shop();
        let own = term("money", "Coins.", None, &of_context("catalog"));
        hold_term(&mut state, own, &of_context("catalog"), PROPOSED);
        assert_eq!(
            bindings(
                &state.terms_of_file("shop", &["catalog".to_owned()]),
                "money"
            ),
            [of_shop()]
        );
    }

    #[test]
    fn the_language_of_a_context_by_name() {
        let mut state = shop();
        let checkout = of_context("checkout");
        for (word, status) in [
            ("order-placed", ACCEPTED),
            ("cart", ACCEPTED),
            ("basket", PROPOSED),
        ] {
            let word = term(word, "A word of checkout.", None, &checkout);
            hold_term(&mut state, word, &checkout, status);
        }
        assert_eq!(names(&state.language("checkout")), ["cart", "order-placed"]);
        assert!(state.language("catalog").is_empty());
    }

    /// The judge's verdict on an invariant of the rule set `rules` with the
    /// correlation id `id`.
    fn correlated(rules: u32, id: &str) -> Verdict {
        let entry = Entry {
            at: 1,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(Proposal::new(
                    Kind::Invariant,
                    "money-has-currency",
                    "Every amount names its currency.",
                    Vec::new(),
                    None,
                    None,
                    None,
                )),
                imported: None,
                attach: None,
                correlation: Some(id.to_owned()),
            },
        };
        judge(&shop(), &entry, &entry.signed_part(), Proof::Unsigned)
    }

    #[test]
    fn a_correlation_id_of_an_earlier_rule_set_counts_for_nothing() {
        assert_eq!(correlated(14, "run-a"), Verdict::Counts);
        assert_eq!(
            correlated(13, "run-a"),
            Verdict::Refused(
                "a correlation id comes with rule set 14: this one is of rule set 13".to_owned()
            )
        );
    }

    /// The length is of characters, whatever bytes each one takes.
    #[test]
    fn a_correlation_id_of_1_to_128_characters_counts() {
        for id in [
            "r",
            "é",
            " ",
            "Refunds, round 2",
            &"r".repeat(128),
            &"é".repeat(128),
        ] {
            assert_eq!(correlated(14, id), Verdict::Counts, "{id}");
        }
        for (id, characters) in [
            (String::new(), 0),
            ("r".repeat(129), 129),
            ("é".repeat(129), 129),
        ] {
            assert_eq!(
                correlated(14, &id),
                Verdict::Refused(format!(
                    "a correlation id has 1 to 128 characters: this one has {characters}"
                ))
            );
        }
    }

    const REASON: &str = "It follows.";

    /// A version of the claim `name` with `statement`, that amends `base`
    /// and supersedes `claims`, each `<name>@<version>`, in a list.
    fn version(
        kind: Kind,
        name: &str,
        statement: &str,
        base: Option<&str>,
        claims: &[&str],
    ) -> Proposal {
        let mut proposal = Proposal::new(
            kind,
            name,
            statement,
            Vec::new(),
            matches!(kind, Kind::Decision | Kind::Narrative).then(|| "a".repeat(64)),
            base.map(str::to_owned),
            None,
        );
        if !claims.is_empty() {
            proposal.supersedes = Some(Supersedes::List(
                claims
                    .iter()
                    .map(|claim| claim::Supersession {
                        claim: (*claim).to_owned(),
                        reason: Some(REASON.to_owned()),
                    })
                    .collect(),
            ));
        }
        proposal.version = proposal.fingerprint(None);
        proposal
    }

    /// The judgment of an agent's proposal of `proposal` under `rules`.
    fn judged_under(state: &State, proposal: &Proposal, rules: u32) -> Verdict {
        let entry = Entry {
            at: 1,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(proposal.clone()),
                imported: None,
                attach: None,
                correlation: None,
            },
        };
        judge(state, &entry, &entry.signed_part(), Proof::Unsigned)
    }

    /// Why the judge refuses the proposal of `proposal` under `rules`.
    fn refused_under(state: &State, proposal: &Proposal, rules: u32) -> String {
        match judged_under(state, proposal, rules) {
            Verdict::Refused(why) => why,
            other => panic!("{other:?}"),
        }
    }

    /// `state` with `proposal` proposed, whatever the judge says of it;
    /// gives `<name>@<version>`.
    fn put(state: &mut State, proposal: Proposal) -> String {
        let target = format!("{}@{}", proposal.name, proposal.version);
        state.next += 1;
        let proposed_in = state.next;
        if let Some(base) = &proposal.base {
            let claim = state.holding_mut(&proposal.name, base).unwrap();
            let base = claim.version_mut(base).unwrap();
            if base.status == Status::Proposed {
                base.status = Status::Superseded;
            }
        }
        state
            .claims
            .entry(key(&proposal.name, None))
            .or_insert_with(|| Claim {
                name: proposal.name.clone(),
                kind: proposal.kind,
                binding: Binding::System,
                standing: None,
                versions: Vec::new(),
                whole: true,
            })
            .versions
            .push(Version {
                proposal,
                repositories: Vec::new(),
                contexts: Vec::new(),
                proposer: Actor::Agent {
                    provenance: "run-1".to_owned(),
                },
                proposed_in,
                status: Status::Proposed,
                decided_by: None,
                decided_in: None,
                reason: None,
                imported: None,
                correlation: None,
            });
        target
    }

    fn named(target: &str) -> Named {
        let (name, version) = target.split_once('@').unwrap();
        Named {
            name: name.to_owned(),
            version: version.to_owned(),
        }
    }

    /// The judge's word on ada's accept of `targets` under `rules`.
    fn accepting(state: &State, targets: &[&str], rules: u32) -> Result<Verdict, String> {
        let versions: Vec<Named> = targets.iter().map(|target| named(target)).collect();
        check_accepts(state, "ada", &versions, rules)
    }

    /// Ada's accept of `targets`, which counts, applied to `state`.
    fn accept(state: &mut State, targets: &[&str]) {
        assert_eq!(accepting(state, targets, RULES), Ok(Verdict::Counts));
        state.next += 1;
        let seq = state.next;
        for target in targets {
            let Named { name, version } = named(target);
            apply_accept(state, seq, Some("ada".to_owned()), &name, &version);
        }
    }

    /// The version of the claim `name` that `state` holds accepted.
    fn standing(state: &State, name: &str) -> Option<String> {
        state.named(name)[0].standing.clone()
    }

    /// A state with an accepted invariant, decision and assumption, each
    /// as `<name>@<version>`, in that order.
    fn three() -> (State, [String; 3]) {
        let mut state = State::default();
        let claims = [
            (Kind::Invariant, "no-refund-over-the-total"),
            (Kind::Decision, "refunds-are-checked-by-hand"),
            (Kind::Assumption, "a-refund-names-its-payment"),
        ]
        .map(|(kind, name)| put(&mut state, version(kind, name, "It holds.", None, &[])));
        for claim in &claims {
            accept(&mut state, &[claim]);
        }
        (state, claims)
    }

    /// The first version of `refund-within-payment`, which supersedes
    /// `claims`.
    fn within(claims: &[&str]) -> Proposal {
        version(
            Kind::Invariant,
            "refund-within-payment",
            "A refund is within its payment.",
            None,
            claims,
        )
    }

    #[test]
    fn several_claims_of_the_three_kinds_leave_force_by_one_accept() {
        let (mut state, [n1, h1, p1]) = three();
        let proposal = within(&[&n1, &h1, &p1]);
        assert_eq!(judged_under(&state, &proposal, RULES), Verdict::Counts);
        let r1 = put(&mut state, proposal);
        accept(&mut state, &[&r1]);
        for claim in [&n1, &h1, &p1] {
            let Named { name, version } = named(claim);
            let claim = state.named(&name)[0];
            assert_eq!(claim.standing, None, "{name}");
            assert_eq!(claim.version(&version).unwrap().status, Status::Superseded);
            assert!(claim.left_force());
        }
        let left: Vec<&str> = superseded_by(&state, "refund-within-payment", &named(&r1).version)
            .iter()
            .map(|claim| claim.name.as_str())
            .collect();
        assert_eq!(
            left,
            [
                "no-refund-over-the-total",
                "refunds-are-checked-by-hand",
                "a-refund-names-its-payment"
            ]
        );
    }

    #[test]
    fn several_claims_of_which_one_moved_on_all_stay() {
        let (mut state, [n1, h1, p1]) = three();
        let r1 = put(&mut state, within(&[&n1, &h1, &p1]));
        let h2 = put(
            &mut state,
            version(
                Kind::Decision,
                "refunds-are-checked-by-hand",
                "It holds again.",
                Some(&named(&h1).version),
                &[],
            ),
        );
        accept(&mut state, &[&h2]);
        let why = accepting(&state, &[&r1], RULES).unwrap_err();
        assert!(why.contains(&format!("{h2} is accepted")), "{why}");
        assert!(why.contains(&r1), "{why}");
        for claim in [&n1, &h2, &p1] {
            assert_eq!(
                standing(&state, &named(claim).name),
                Some(named(claim).version)
            );
        }
        // A proposal that names the version that moved on is refused too.
        let why = refused_under(&state, &within(&[&n1, &h1]), RULES);
        assert!(
            why.contains(&format!("{h2} is accepted, not {h1}")),
            "{why}"
        );
    }

    #[test]
    fn several_versions_that_supersede_one_claim_among_others() {
        let (mut state, [n1, h1, p1]) = three();
        let r1 = put(&mut state, within(&[&h1, &n1]));
        let o1 = put(
            &mut state,
            version(
                Kind::Invariant,
                "payments-own-refunds",
                "A payment owns its refunds.",
                None,
                &[&p1, &n1],
            ),
        );
        let why = accepting(&state, &[&r1, &o1], RULES).unwrap_err();
        for words in [&r1, &o1, "each supersede no-refund-over-the-total"] {
            assert!(why.contains(words), "{words}: {why}");
        }
    }

    #[test]
    fn several_claims_beside_a_version_of_one_of_them() {
        let (mut state, [n1, h1, p1]) = three();
        let r1 = put(&mut state, within(&[&n1, &h1, &p1]));
        let p2 = put(
            &mut state,
            version(
                Kind::Assumption,
                "a-refund-names-its-payment",
                "It holds again.",
                Some(&named(&p1).version),
                &[],
            ),
        );
        for targets in [[&r1, &p2], [&p2, &r1]] {
            let why = accepting(&state, &targets.map(String::as_str), RULES).unwrap_err();
            for words in [r1.as_str(), &p1, &p2, "not both"] {
                assert!(why.contains(words), "{words}: {why}");
            }
        }
    }

    /// A list comes with rule set 16 and one claim outside a list ends
    /// with rule set 15, and a version of the older form that waits is
    /// accepted under rule set 16.
    #[test]
    fn several_rule_sets_hold_one_form_each_and_an_older_version_is_accepted() {
        let (mut state, [n1, h1, _]) = three();
        let list = within(&[&n1, &h1]);
        assert_eq!(
            refused_under(&state, &list, 15),
            "a list of superseded claims comes with rule set 16: this one is of rule set 15"
        );
        let mut older = within(&[]);
        older.supersedes = Some(Supersedes::One(claim::Supersession {
            claim: n1.clone(),
            reason: None,
        }));
        older.version = older.fingerprint(None);
        let why = refused_under(&state, &older, RULES);
        assert!(
            why.starts_with("rule set 16 names superseded claims in a list"),
            "{why}"
        );
        assert_eq!(judged_under(&state, &older, 15), Verdict::Counts);
        let r1 = put(&mut state, older);
        accept(&mut state, &[&r1]);
        assert_eq!(standing(&state, "no-refund-over-the-total"), None);
        assert!(standing(&state, "refunds-are-checked-by-hand").is_some());
    }

    /// A narrative that includes `claims`.
    fn narrative(claims: &[&str]) -> Proposal {
        let mut narrative = version(
            Kind::Narrative,
            "refunds-end-to-end",
            "Refunds end to end",
            None,
            &[],
        );
        narrative.includes = claims.iter().map(|&claim| claim.to_owned()).collect();
        narrative.version = narrative.fingerprint(None);
        narrative
    }

    #[test]
    fn an_include_superseded_in_the_same_accept_refuses_it() {
        let (mut state, [n1, h1, _]) = three();
        let r1 = put(&mut state, within(&[&h1, &n1]));
        let e1 = put(&mut state, narrative(&[&n1, &r1]));
        for targets in [[&e1, &r1], [&r1, &e1]] {
            let why = accepting(&state, &targets.map(String::as_str), RULES).unwrap_err();
            for words in [&e1, &n1, &r1] {
                assert!(why.contains(words.as_str()), "{words}: {why}");
            }
        }
    }

    #[test]
    fn an_include_amended_in_the_same_accept_refuses_it() {
        let (mut state, [n1, ..]) = three();
        let e1 = put(&mut state, narrative(&[&n1]));
        let n2 = put(
            &mut state,
            version(
                Kind::Invariant,
                "no-refund-over-the-total",
                "It holds again.",
                Some(&named(&n1).version),
                &[],
            ),
        );
        let why = accepting(&state, &[&e1, &n2], RULES).unwrap_err();
        for words in [&e1, &n1, &n2] {
            assert!(why.contains(words.as_str()), "{words}: {why}");
        }
        // The narrative of the newer version is accepted with it.
        let mut later = narrative(&[&n2]);
        later.name = "refunds-again".to_owned();
        later.version = later.fingerprint(None);
        let e2 = put(&mut state, later);
        assert_eq!(accepting(&state, &[&e2, &n2], RULES), Ok(Verdict::Counts));
    }

    #[test]
    fn an_include_that_stays_leaves_the_accept_as_it_is() {
        let (mut state, [n1, h1, p1]) = three();
        let r1 = put(&mut state, within(&[&n1, &h1]));
        let e1 = put(&mut state, narrative(&[&r1, &p1]));
        accept(&mut state, &[&e1, &r1]);
        assert_eq!(standing(&state, "no-refund-over-the-total"), None);
        assert_eq!(
            standing(&state, "a-refund-names-its-payment"),
            Some(named(&p1).version)
        );
    }

    #[test]
    fn an_include_taken_out_of_force_under_rule_set_15_counts() {
        let (mut state, [n1, ..]) = three();
        let r1 = put(&mut state, within(&[&n1]));
        let e1 = put(&mut state, narrative(&[&n1, &r1]));
        assert_eq!(accepting(&state, &[&e1, &r1], 15), Ok(Verdict::Counts));
        assert!(accepting(&state, &[&e1, &r1], 16).is_err());
    }

    const TOTAL: &str = "no-refund-over-the-total";

    /// A state where `no-refund-over-the-total@<n1>` left force by
    /// `refund-within-payment@<r1>`, with a draft `<n2>` that amends
    /// `<n1>` and waited then; gives the three.
    fn left() -> (State, [String; 3]) {
        let (mut state, [n1, ..]) = three();
        let r1 = put(&mut state, within(&[&n1]));
        let n2 = put(&mut state, again("It waits.", Some(&n1)));
        accept(&mut state, &[&r1]);
        (state, [n1, n2, r1])
    }

    /// A version of `no-refund-over-the-total` that amends `base`.
    fn again(statement: &str, base: Option<&str>) -> Proposal {
        let base = base.map(|base| named(base).version);
        version(Kind::Invariant, TOTAL, statement, base.as_deref(), &[])
    }

    #[test]
    fn a_claim_that_left_force_is_not_amended() {
        let (state, [n1, n2, r1]) = left();
        for base in [&n1, &n2] {
            let why = refused_under(&state, &again("It comes back.", Some(base)), RULES);
            assert_eq!(
                why,
                format!("the claim {TOTAL} left force, superseded by {r1}: propose it with no --amends, as a first version")
            );
        }
    }

    #[test]
    fn a_claim_that_left_force_comes_back_as_a_first_version() {
        let (mut state, _) = left();
        let first = again("It comes back.", None);
        assert_eq!(judged_under(&state, &first, RULES), Verdict::Counts);
        let m1 = put(&mut state, first);
        let draft = again("It comes back well.", Some(&m1));
        assert_eq!(judged_under(&state, &draft, RULES), Verdict::Counts);
        let m2 = put(&mut state, draft);
        accept(&mut state, &[&m2]);
        assert_eq!(standing(&state, TOTAL), Some(named(&m2).version));
        assert!(!state.named(TOTAL)[0].left_force());
    }

    #[test]
    fn a_claim_that_left_force_takes_its_old_content_no_more() {
        let (state, [n1, _, r1]) = left();
        let old = again("It holds.", None);
        assert_eq!(format!("{TOTAL}@{}", old.version), n1);
        assert_eq!(
            refused_under(&state, &old, RULES),
            format!("{n1} left force, superseded by {r1}: the claim comes back in a version of other content, as a first version")
        );
        assert!(matches!(
            judged_under(&state, &old, 15),
            Verdict::Repeats(_)
        ));
    }

    #[test]
    fn a_claim_that_left_force_is_amended_under_rule_set_15() {
        let (state, [n1, n2, _]) = left();
        for base in [&n1, &n2] {
            assert_eq!(
                judged_under(&state, &again("It comes back.", Some(base)), 15),
                Verdict::Counts
            );
        }
    }

    const WHY: &str = "Nobody works by it any more.";

    /// The entry of `actor`, of the rule set `rules`, that deprecates
    /// `targets`.
    fn deprecation(actor: Actor, targets: &[&str], rules: u32) -> Entry {
        Entry {
            at: 1,
            rules,
            read: None,
            actor,
            act: Act::Deprecated {
                versions: targets.iter().map(|target| named(target)).collect(),
                reason: WHY.to_owned(),
            },
        }
    }

    /// The judge's word on ada's deprecation of `targets` under `rules`,
    /// her signature aside.
    fn deprecating(state: &State, targets: &[&str], rules: u32) -> Result<Verdict, String> {
        check_act(
            state,
            &deprecation(Actor::Person("ada".to_owned()), targets, rules),
        )
    }

    /// Ada's deprecation of `targets`, which counts, applied to `state`.
    fn deprecate(state: &mut State, targets: &[&str]) {
        assert_eq!(deprecating(state, targets, RULES), Ok(Verdict::Counts));
        let entry = deprecation(Actor::Person("ada".to_owned()), targets, RULES);
        let seq = state.next + 1;
        apply(state, seq, &entry.signed_part(), &entry);
        state.next = state.next.max(seq);
    }

    #[test]
    fn a_deprecation_takes_claims_of_each_kind_out_of_force() {
        let (mut state, [n1, h1, p1]) = three();
        let accepted_in = state.named(TOTAL)[0].versions[0].decided_in;
        deprecate(&mut state, &[&n1, &h1]);
        for target in [&n1, &h1] {
            let Named { name, version } = named(target);
            let claim = state.named(&name)[0];
            assert_eq!(claim.standing, None, "{name}");
            assert!(claim.left_force(), "{name}");
            let version = claim.version(&version).unwrap();
            assert_eq!(version.status, Status::Deprecated);
            // The version keeps its accept, and no reason of a reject.
            assert_eq!(version.decided_by.as_deref(), Some("ada"));
            assert!(version.decided_in.is_some());
            assert_eq!(version.reason, None);
        }
        assert_eq!(
            state.named(TOTAL)[0].versions[0].decided_in,
            accepted_in,
            "the accept stays the accept"
        );
        assert_eq!(
            names(&state.standing_for(None, &[])),
            ["a-refund-names-its-payment"]
        );
        assert!(standing(&state, &named(&p1).name).is_some());
    }

    #[test]
    fn a_deprecation_of_a_version_that_is_not_accepted_takes_none() {
        let (mut state, [n1, h1, p1]) = three();
        let n2 = put(&mut state, again("It holds again.", Some(&n1)));
        let why = deprecating(&state, &[&h1, &n2], RULES).unwrap_err();
        assert!(why.contains(&format!("{n2} is proposed")), "{why}");
        assert!(why.contains(&format!("{n1} is accepted")), "{why}");
        accept(&mut state, &[&n2]);
        let why = deprecating(&state, &[&h1, &n1, &p1], RULES).unwrap_err();
        assert!(why.contains(&format!("{n1} is superseded")), "{why}");
        assert!(why.contains(&format!("{n2} is accepted")), "{why}");
        deprecate(&mut state, &[&h1]);
        let why = deprecating(&state, &[&p1, &h1], RULES).unwrap_err();
        assert!(why.contains(&format!("{h1} is deprecated")), "{why}");
        for target in [&n2, &p1] {
            let Named { name, version } = named(target);
            assert_eq!(standing(&state, &name), Some(version), "{name}");
        }
        let why = deprecating(&state, &["no-such-claim@000000000000"], RULES).unwrap_err();
        assert!(why.contains("no claim has the name no-such-claim"), "{why}");
    }

    #[test]
    fn a_deprecation_is_a_persons_act_of_rule_set_16() {
        let (state, [n1, ..]) = three();
        let agent = deprecation(
            Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            &[&n1],
            RULES,
        );
        refused_with(
            &judge(&state, &agent, &agent.signed_part(), Proof::Unsigned),
            &["only a person deprecates a claim"],
        );
        let why = deprecating(&state, &[&n1], 15).unwrap_err();
        assert!(why.contains("rule set 16"), "{why}");
        assert!(why.contains("rule set 15"), "{why}");
    }

    #[test]
    fn a_deprecation_names_each_version_once_and_one_line_of_reason() {
        let (_, [n1, h1, _]) = three();
        let form = |targets: &[&str], reason: &str| {
            check_form(&Act::Deprecated {
                versions: targets.iter().map(|target| named(target)).collect(),
                reason: reason.to_owned(),
            })
        };
        assert_eq!(form(&[&n1, &h1], WHY), Ok(()));
        assert!(form(&[], WHY).is_err());
        assert!(form(&[&n1, &n1], WHY).is_err());
        assert!(form(&[&n1], " ").is_err());
        assert!(form(&[&n1], "One line.\nTwo.").is_err());
    }

    #[test]
    fn a_deprecated_claim_comes_back_as_a_first_version_alone() {
        let (mut state, [n1, ..]) = three();
        let n2 = put(&mut state, again("It waits.", Some(&n1)));
        deprecate(&mut state, &[&n1]);
        for base in [&n1, &n2] {
            assert_eq!(
                refused_under(&state, &again("It comes back.", Some(base)), RULES),
                format!("the claim {TOTAL} left force, deprecated: propose it with no --amends, as a first version")
            );
        }
        let first = again("It comes back.", None);
        assert_eq!(judged_under(&state, &first, RULES), Verdict::Counts);
        let m1 = put(&mut state, first);
        accept(&mut state, &[&m1]);
        assert_eq!(standing(&state, TOTAL), Some(named(&m1).version));
    }

    #[test]
    fn a_context_is_deprecated_with_each_term_that_binds_it() {
        let mut state = shop();
        let checkout = of_context("checkout");
        let cart = term("cart", "What a buyer picked.", None, &checkout);
        hold_term(&mut state, cart, &checkout, ACCEPTED);
        let (context, cart) = (at(&state, "checkout"), at(&state, "cart"));
        let why = deprecating(&state, &[&context], RULES).unwrap_err();
        assert!(why.contains(&format!("the term {cart}")), "{why}");
        for targets in [[&context, &cart], [&cart, &context]] {
            assert_eq!(
                deprecating(&state, &targets.map(String::as_str), RULES),
                Ok(Verdict::Counts)
            );
        }
        // A term goes alone, and a context that nothing names too.
        assert_eq!(deprecating(&state, &[&cart], RULES), Ok(Verdict::Counts));
        let catalog = at(&state, "catalog");
        assert_eq!(deprecating(&state, &[&catalog], RULES), Ok(Verdict::Counts));
    }

    #[test]
    fn a_context_is_deprecated_with_each_relationship_that_names_it() {
        let mut state = shop();
        let one = relating(&state, "one", ["catalog", "ledger"], &[]);
        hold(&mut state, one, &["books", "shop"], None, ACCEPTED);
        let one = at(&state, "one");
        for context in ["catalog", "ledger"] {
            let context = at(&state, context);
            let why = deprecating(&state, &[&context], RULES).unwrap_err();
            assert!(why.contains(&format!("the relationship {one}")), "{why}");
            assert_eq!(
                deprecating(&state, &[&context, &one], RULES),
                Ok(Verdict::Counts)
            );
        }
        // The relationship goes alone.
        assert_eq!(deprecating(&state, &[&one], RULES), Ok(Verdict::Counts));
    }

    #[test]
    fn a_deprecated_narrative_is_closed_in_the_book() {
        let (mut state, [n1, ..]) = three();
        let e1 = put(&mut state, narrative(&[&n1]));
        accept(&mut state, &[&e1]);
        assert!(!crate::view::closed(state.named("refunds-end-to-end")[0]));
        deprecate(&mut state, &[&e1]);
        assert!(crate::view::closed(state.named("refunds-end-to-end")[0]));
    }
}
