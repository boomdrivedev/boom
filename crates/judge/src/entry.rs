//! An entry of the log: its signed part and its place in the chain
//! (boom-keeps-its-records-in-a-database-on-each-machine-and-the-drive-orders-them-when-attached).
//!
//! The signed part is one JSON object, written once from a struct whose
//! fields are in a fixed order and stored exactly as written, so
//! nothing depends on writing JSON the same way twice. It holds no
//! number, no chain and no signature, so a person's signature holds
//! wherever the entry is ordered
//! (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use serde::{Deserialize, Serialize};
use weir_instance::{Checkers, Refused};

use crate::claim::{Kind, Proposal, Supersedes};
use crate::events::{v1, v2, v5, v6, v7, v8};
use crate::tier::{PlanningTier, TestingTier, Tier as _};

/// The format every entry names.
pub const FORMAT: &str = "boom-entry/1";

/// The `prev` of a log's first entry: the SHA-256 of no bytes.
pub const GENESIS: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// Who made an entry: a person, whose entry is signed, or an agent,
/// whose entry is not and names where it came from. It reads past a field
/// that it does not know.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "ActorFields")]
pub enum Actor {
    /// A person the store registers, by name.
    Person(String),
    /// An agent, by its session or run.
    Agent {
        /// The session or run it names.
        provenance: String,
    },
}

/// The object that an [`Actor`] is read from, which names one of the two:
/// an enum's own read refuses each key beside its variant's. `_rest` passes
/// over each other key, and holds the read to an object, where a struct
/// alone reads a list too.
#[derive(Deserialize)]
struct ActorFields {
    #[serde(default, deserialize_with = "present")]
    person: Option<String>,
    #[serde(default, deserialize_with = "present")]
    agent: Option<AgentFields>,
    #[serde(flatten)]
    _rest: serde::de::IgnoredAny,
}

/// The fields of an agent.
#[derive(Deserialize)]
struct AgentFields {
    provenance: String,
}

impl TryFrom<ActorFields> for Actor {
    type Error = &'static str;

    fn try_from(fields: ActorFields) -> Result<Actor, Self::Error> {
        match (fields.person, fields.agent) {
            (Some(person), None) => Ok(Actor::Person(person)),
            (None, Some(AgentFields { provenance })) => Ok(Actor::Agent { provenance }),
            (None, None) => Err("an actor names a person or an agent: this one names neither"),
            (Some(_), Some(_)) => Err("an actor names a person or an agent: this one names both"),
        }
    }
}

/// The form of the file a record came in from.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    /// A MADR decision record.
    Madr,
    /// A rules page in the family's form.
    Rules,
}

impl Form {
    /// The form as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Form::Madr => "madr",
            Form::Rules => "rules",
        }
    }
}

/// Where an imported version came from: the repository, the file and
/// what the file said of it
/// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
/// It is where a version came from, not what it says, and no part of
/// its fingerprint.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    /// The repository the import names.
    pub repository: String,
    /// The file's name, `0003-amounts-in-cents.md` or `core.md`.
    pub from: String,
    /// The file's form.
    pub form: Form,
    /// The record's number, `0003`, or the rule's id, `core.1`; none
    /// for an unnumbered record.
    pub legacy: Option<String>,
    /// The file's status as written, or none.
    pub status: Option<String>,
    /// The file's date, or none.
    pub date: Option<String>,
    /// The file's decision-makers.
    pub deciders: Vec<String>,
    /// A rule's `###` heading, or none.
    pub section: Option<String>,
    /// Whether an agent drafted its scenarios at import: true only of an
    /// old entry, since a new version has no scenarios.
    pub drafted: bool,
}

impl Imported {
    /// The record's source: its repository, its file and its number or id
    /// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
    pub fn source(&self) -> (&str, &str, Option<&str>) {
        (&self.repository, &self.from, self.legacy.as_deref())
    }

    /// The record as a refusal names it: an ADR by its file, a rule by
    /// its id and its page, each of its repository.
    pub fn named(&self) -> String {
        match (self.form, &self.legacy) {
            (Form::Rules, Some(id)) => format!("{id} of {} of {}", self.from, self.repository),
            _ => format!("{} of {}", self.from, self.repository),
        }
    }
}

/// The words that a person selected in the paragraph that a note is on,
/// with the words of the paragraph before and after them, so that a
/// reader finds them again (a-note-is-on-a-paragraph-of-any-claims-version).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    /// The selected words.
    pub words: String,
    /// The words of the paragraph before them, 32 characters or fewer.
    pub before: String,
    /// The words of the paragraph after them, 32 characters or fewer.
    pub after: String,
}

/// A version of an intent: its name for life, its version, the version
/// it amends, its subject, the fingerprint of its body, and, for a first
/// version that a split made, the intent version it was split from
/// (an-intent-is-a-record-of-booms-own;
/// an-intent-has-versions-and-work-keeps-the-version-it-started-with).
/// A first version writes `base` null, a version with no body writes
/// `body` null, and only a split's intent writes `split_from`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct IntentVersion {
    /// The intent's name, kebab case, its own for life.
    pub name: String,
    /// The version: the fingerprint of the rest
    /// ([`crate::intent::fingerprint`]).
    pub version: String,
    /// The version it amends; none for a first version.
    #[serde(default)]
    pub base: Option<String>,
    /// The intent in one line.
    pub subject: String,
    /// The fingerprint of its body, where it has one.
    #[serde(default)]
    pub body: Option<String>,
    /// For a first version that a split made, the intent version it was
    /// split from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_from: Option<Named>,
}

/// A person's answer to a version of an intent that waits: an accept, a
/// reject, or a split into two intents, the words that answer a version
/// of a claim (a-person-accepts-rejects-or-splits-an-intents-version;
/// an-intent-is-proposed-in-progress-done-or-canceled;
/// a-split-intent-reads-split).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IntentAnswer {
    /// The version is accepted and is the intent's words.
    Accept,
    /// The version is rejected.
    Reject,
    /// The intent is split into the two intents that the answer holds.
    Split,
}

impl IntentAnswer {
    /// The answer as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            IntentAnswer::Accept => "accept",
            IntentAnswer::Reject => "reject",
            IntentAnswer::Split => "split",
        }
    }
}

/// What an entry does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// A person registered, with their key, an owner or not.
    Registered {
        /// Their name.
        person: String,
        /// Their public key, an OpenSSH public key line.
        key: String,
        /// Whether they are an owner.
        owner: bool,
    },
    /// A key added to a registered person by an owner, from rule set 8
    /// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
    KeyAdded {
        /// The person's name.
        person: String,
        /// The key, an OpenSSH public key line with no comment.
        key: String,
    },
    /// A key removed from a person by an owner, from rule set 8, named
    /// whole so the entry says which key it removes without the store
    /// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
    KeyRemoved {
        /// The person's name.
        person: String,
        /// The key, an OpenSSH public key line with no comment.
        key: String,
    },
    /// A version of a claim proposed.
    Proposed {
        /// The claim's version, boxed so a proposal with its edges is no
        /// larger than the other acts by much.
        claim: Box<Proposal>,
        /// Where it came in from, for a version an import proposes,
        /// boxed so a proposal is no larger than the other acts by it.
        imported: Option<Box<Imported>>,
        /// What it binds: the repositories and the contexts it names,
        /// or, where it is `None`, the whole system.
        attach: Option<Attach>,
        /// The id of the run of work that proposed it, an elaboration's or
        /// a place's, from rule set 14: one opaque value, no part of the
        /// version's fingerprint
        /// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
        correlation: Option<String>,
    },
    /// One or more versions accepted, by one act of a person that one
    /// signature covers, which names each version.
    Accepted {
        /// The versions, in the order the person named them, each claim
        /// once.
        versions: Vec<Named>,
    },
    /// A repository's settings, set by an owner:
    /// its name, its remote in one form, and whether a session gets its
    /// context when it starts.
    Repository {
        /// The repository's name, kebab case.
        name: String,
        /// Its remote, in the one form `repository::remote_form` gives.
        remote: String,
        /// Whether a session in it gets its context at session start.
        session: bool,
    },
    /// One or more versions rejected, with one reason, by one act of a
    /// person that one signature covers; from rule set 4, one that ends
    /// the person's round by a send back or a drop
    /// (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
    Rejected {
        /// The versions, in the order the person named them.
        versions: Vec<Named>,
        /// Why: empty for a send back that names a note, or a drop, that
        /// gives none.
        reason: String,
        /// The end of the round it says, a send back or a drop; none for
        /// a reject that says neither, as each before rule set 4.
        round: Option<Round>,
    },
    /// One or more proposed versions withdrawn by their author, with one
    /// reason and no signature (the-author-of-a-proposal-withdraws-it).
    Withdrawn {
        /// The versions, in the order the author named them.
        versions: Vec<Named>,
        /// Why.
        reason: String,
    },
    /// One or more accepted versions of claims of any kind taken out of
    /// force, with one reason and nothing in their place, by one act of a
    /// person that one signature covers, from rule set 16
    /// (boom-supersede-retires-an-accepted-claim).
    Deprecated {
        /// The versions, in the order the person named them.
        versions: Vec<Named>,
        /// Why, one line.
        reason: String,
    },
    /// A person's note on one paragraph of a version of a claim, with the
    /// person's name and no signature, and signed by their key in rule sets
    /// 2 to 10: of a narrative's body before rule set 5, and from it of any claim, its statement as paragraph 0,
    /// with the words selected in it where the person selected some
    /// (a-note-is-on-a-paragraph-of-any-claims-version).
    Noted {
        /// The claim's name.
        name: String,
        /// The version.
        version: String,
        /// The paragraph's number: 0 for the statement, from rule set 5,
        /// and the paragraphs of the body from 1.
        paragraph: u64,
        /// The paragraph's fingerprint, 12 hexadecimal characters.
        fingerprint: String,
        /// The note's words.
        words: String,
        /// The words selected in the paragraph, from rule set 5; none
        /// where the note is on the whole paragraph.
        selected: Option<Selected>,
    },
    /// A person's send of their notes not yet sent, from rule set 6: the
    /// person's name and no signature, naming each note it sends, and
    /// changing no claim
    /// (the-person-sends-the-notes-written-outside-a-round-in-one-act).
    Sent {
        /// The notes' names, each 12 hexadecimal characters, in the order
        /// written.
        notes: Vec<String>,
    },
    /// A person's approval of a plan, signed: the plan by the SHA-256 of
    /// its document, the entries it links, its outputs and the claims it
    /// covers (a-plans-approval-links-the-claims-it-covers).
    Approved {
        /// The SHA-256 of the plan document's bytes, 64 hexadecimal
        /// characters.
        plan: String,
        /// The act hashes of the entries it links: the entry that
        /// proposed each version it covers, then each entry the plan took
        /// in.
        links: Vec<String>,
        /// Each output, `git:<repository>@<commit>:<path>`.
        outputs: Vec<String>,
        /// Each claim it covers, `<name>@<version>`.
        covers: Vec<String>,
    },
    /// An agent's record of a version of a change record, with no
    /// signature and no accept
    /// (a-change-record-is-a-record-of-its-own-that-no-person-accepts).
    Recorded {
        /// The version, boxed so the act is no larger than the others by
        /// much.
        change: Box<Change>,
        /// The commit the change's folder came from,
        /// `git:<repository>@<commit>:<path>`, out of the version.
        origin: Option<String>,
    },
    /// A version of an intent proposed, from rule set 10: an agent's,
    /// with no signature, which waits on a person's answer, or a person's,
    /// signed, which is their accept (boom-keeps-each-intent).
    IntentProposed {
        /// The version, boxed so the act is no larger than the others by
        /// much.
        intent: Box<IntentVersion>,
    },
    /// A person's signed answer to a version of an intent that waits,
    /// from rule set 10: an accept, a reject, or a split into the two
    /// intents of `into`.
    IntentAnswered {
        /// The intent's name.
        name: String,
        /// The version it answers.
        version: String,
        /// The answer.
        answer: IntentAnswer,
        /// For an accept that starts work, the digest of what it starts, 64
        /// lowercase hexadecimal characters, which the person signs with
        /// the rest. No rule of the judge reads it
        /// (boom-is-a-claims-engine-that-coordinates-no-work).
        starts: Option<String>,
        /// For a split, the two first versions that replace the intent, in
        /// the order given; none for an accept or a reject.
        into: Vec<IntentVersion>,
    },
    /// A person's signed mark done of an intent in progress, naming its
    /// words, from rule set 10.
    IntentMarkedDone {
        /// The intent's name.
        name: String,
        /// The version it acts on: the intent's words.
        version: String,
    },
    /// A person's signed reopen of a done intent, naming its words, from
    /// rule set 10.
    IntentReopened {
        /// The intent's name.
        name: String,
        /// The version it acts on: the intent's words.
        version: String,
    },
    /// A person's signed cancel of an intent in progress, naming its
    /// words, from rule set 10.
    IntentCanceled {
        /// The intent's name.
        name: String,
        /// The version it acts on: the intent's words.
        version: String,
    },
    /// An entry of a type that another tool owns, `<tool>.<type>`, which
    /// boom judges by its form, its actor and its links alone
    /// (boom-takes-an-entry-of-another-tools-type-and-judges-only-its-form-and-links).
    Other {
        /// Its type, two kebab names joined by a dot, the tool's first.
        act: String,
        /// The act hashes of the entries it links, in the order given.
        links: Vec<String>,
        /// One JSON object, as written, which boom never reads.
        content: String,
    },
}

impl Act {
    /// The act's name as an entry writes it.
    pub fn name(&self) -> &str {
        match self {
            Act::Other { act, .. } => act,
            Act::Approved { .. } => "approved",
            Act::Recorded { .. } => "recorded",
            Act::Registered { .. } => "registered",
            Act::KeyAdded { .. } => "key_added",
            Act::KeyRemoved { .. } => "key_removed",
            Act::Proposed { .. } => "proposed",
            Act::Accepted { .. } => "accepted",
            Act::Rejected { .. } => "rejected",
            Act::Withdrawn { .. } => "withdrawn",
            Act::Deprecated { .. } => "deprecated",
            Act::Repository { .. } => "repository",
            Act::Noted { .. } => "noted",
            Act::Sent { .. } => "sent",
            Act::IntentProposed { .. } => "intent_proposed",
            Act::IntentAnswered { .. } => "intent_answered",
            Act::IntentMarkedDone { .. } => "intent_marked_done",
            Act::IntentReopened { .. } => "intent_reopened",
            Act::IntentCanceled { .. } => "intent_canceled",
        }
    }

    /// The intent version that an act on an intent names, as its name
    /// and its version: a proposal's version, and an answer's, a mark
    /// done's, a reopen's or a cancel's; none for any other act.
    pub fn intent_target(&self) -> Option<(&str, &str)> {
        match self {
            Act::IntentProposed { intent } => Some((&intent.name, &intent.version)),
            Act::IntentAnswered { name, version, .. }
            | Act::IntentMarkedDone { name, version }
            | Act::IntentReopened { name, version }
            | Act::IntentCanceled { name, version } => Some((name, version)),
            _ => None,
        }
    }

    /// The versions the act names, each as its claim's name and its
    /// version: a proposal's or a note's one, an accept's, a reject's, a
    /// withdrawal's or a deprecation's each, and none for a registration, a
    /// key's add or removal, a send, which names notes, or an act on an
    /// intent, which names an intent ([`Act::intent_target`]).
    pub fn targets(&self) -> Vec<(&str, &str)> {
        match self {
            Act::Registered { .. }
            | Act::KeyAdded { .. }
            | Act::KeyRemoved { .. }
            | Act::Repository { .. }
            | Act::Other { .. }
            | Act::Approved { .. }
            | Act::Recorded { .. }
            | Act::Sent { .. }
            | Act::IntentProposed { .. }
            | Act::IntentAnswered { .. }
            | Act::IntentMarkedDone { .. }
            | Act::IntentReopened { .. }
            | Act::IntentCanceled { .. } => Vec::new(),
            Act::Proposed { claim, .. } => vec![(&claim.name, &claim.version)],
            Act::Accepted { versions }
            | Act::Rejected { versions, .. }
            | Act::Withdrawn { versions, .. }
            | Act::Deprecated { versions, .. } => versions
                .iter()
                .map(|named| (named.name.as_str(), named.version.as_str()))
                .collect(),
            Act::Noted { name, version, .. } => vec![(name, version)],
        }
    }

    /// The act hashes of the entries the act links, in order: none for
    /// an act that links none.
    pub fn links(&self) -> &[String] {
        match self {
            Act::Other { links, .. } | Act::Approved { links, .. } => links,
            Act::Recorded { change, .. } => std::slice::from_ref(&change.approval),
            _ => &[],
        }
    }

    /// An accept of the one version `name@version`.
    pub fn accepted(name: &str, version: &str) -> Act {
        Act::Accepted {
            versions: vec![Named {
                name: name.to_owned(),
                version: version.to_owned(),
            }],
        }
    }
}

/// How a reject ends the person's round
/// (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Round {
    /// Sent back with the notes the reject leaves open, each by its name,
    /// in the order written.
    SendBack {
        /// The notes' names, each 12 hexadecimal characters.
        notes: Vec<String>,
    },
    /// Dropped, with no note.
    Drop,
}

impl Round {
    /// The round as an entry writes it: `send_back` or `drop`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Round::SendBack { .. } => "send_back",
            Round::Drop => "drop",
        }
    }

    /// The notes it names: a send back's, and none for a drop.
    pub fn notes(&self) -> &[String] {
        match self {
            Round::SendBack { notes } => notes,
            Round::Drop => &[],
        }
    }
}

/// A version named by its claim's name and its fingerprint.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The claim's name.
    pub name: String,
    /// The version.
    pub version: String,
}

/// A version of a change record: the change, its base, the approval of
/// its plan, its unit and its bolt, the claims it covers and its files.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The repository of the change, kebab case.
    pub repository: String,
    /// The change's name, kebab case.
    pub name: String,
    /// The version: the first 12 hexadecimal characters of
    /// [`Change::fingerprint`].
    pub version: String,
    /// The version it amends; none for a first version.
    pub base: Option<String>,
    /// The act hash of the `approved` entry of its plan.
    pub approval: String,
    /// The unit's name in the approved plan.
    pub unit: String,
    /// The bolt's name in the approved plan.
    pub bolt: String,
    /// The claims it covers, each `<name>@<version>`.
    pub covers: Vec<String>,
    /// The files of the change's folder, sorted by path.
    pub files: Vec<ChangeFile>,
}

/// A file of a change's folder, by its path in the folder and the
/// SHA-256 of its bytes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ChangeFile {
    /// Its path in the change's folder, with `/` between its parts.
    pub path: String,
    /// The SHA-256 of its bytes, 64 hexadecimal characters.
    pub sha256: String,
}

/// What a version of a change record is the fingerprint of: all but the
/// version itself, in this order.
#[derive(Serialize)]
struct ChangeContent<'a> {
    repository: &'a str,
    name: &'a str,
    base: Option<&'a str>,
    approval: &'a str,
    unit: &'a str,
    bolt: &'a str,
    covers: &'a [String],
    files: &'a [ChangeFile],
}

impl Change {
    /// The version its content gives: the first 12 hexadecimal characters
    /// of the SHA-256 of its repository, name, base, approval, unit, bolt,
    /// covered claims and files
    /// (a-change-records-version-is-the-fingerprint-of-its-files-and-its-links).
    pub fn fingerprint(&self) -> String {
        let content = serde_json::to_string(&ChangeContent {
            repository: &self.repository,
            name: &self.name,
            base: self.base.as_deref(),
            approval: &self.approval,
            unit: &self.unit,
            bolt: &self.bolt,
            covers: &self.covers,
            files: &self.files,
        })
        .expect("a change's fields are all JSON");
        crate::sha256_hex(content.as_bytes())[..12].to_owned()
    }

    /// The change record as a person names it, `<repository>:<name>`.
    pub fn record(&self) -> String {
        format!("{}:{}", self.repository, self.name)
    }
}

/// What a proposed version binds, written after its claim and no part
/// of its fingerprint
/// (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds):
/// its repositories and its contexts, each field written only where it
/// names one, so an entry written before contexts reads and writes as
/// it did.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Attach {
    /// The repositories, each kebab case, sorted and each once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
    /// The contexts, each `<name>@<version>` of the version of the
    /// context that the binding meant, sorted by name and each name once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contexts: Vec<String>,
}

/// An entry: its time, the rule set it was written under, its actor and
/// its act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// When it was made, in Unix seconds, as its maker's clock read.
    pub at: u64,
    /// The rule set it was written under, [`crate::judge::RULES`] for an
    /// entry boom writes now, and 0 for one written before entries named
    /// their rule set, whose signed part holds no `rules`
    /// (an-entry-is-judged-by-the-rules-it-was-written-under).
    pub rules: u32,
    /// Who made it.
    pub actor: Actor,
    /// For a signed act of rule set 2, how far its signer had read and
    /// its signer's last signed act
    /// (a-signed-act-links-only-what-is-fixed-when-it-is-signed); none
    /// otherwise.
    pub read: Option<Read>,
    /// What it does.
    pub act: Act,
}

/// How far a signer had read the log: the number of the newest event
/// that the store's orderer had fixed, and the tree's head there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ReadUpTo {
    /// The event's number, 0 for a log of no event.
    pub number: u64,
    /// The tree's head at it.
    pub head: String,
}

/// What a signed act of rule set 2 links, fixed when it is signed
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed): how far its
/// signer had read, and the act hash of its signer's last signed act, or
/// none where they signed none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// How far the signer had read.
    pub read_up_to: ReadUpTo,
    /// The act hash of the signer's last signed act.
    pub signers_last_act: Option<String>,
}

/// A field present in a signed part, null or not: none only where the
/// signed part leaves it out, and a null is refused where `T` takes none.
pub(crate) fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// The read of a signed part's two fields: both or neither.
fn read_of(
    read_up_to: Option<ReadUpTo>,
    signers_last_act: Option<Option<String>>,
) -> Result<Option<Read>, String> {
    match (read_up_to, signers_last_act) {
        (Some(read_up_to), Some(signers_last_act)) => Ok(Some(Read {
            read_up_to,
            signers_last_act,
        })),
        (None, None) => Ok(None),
        _ => Err("a signed act names both read_up_to and signers_last_act, or neither".to_owned()),
    }
}

#[derive(Serialize, Deserialize)]
struct RegisteredPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    person: String,
    key: String,
    owner: bool,
}

/// A key's add or removal: the person and the key, after the fields of
/// each signed act.
#[derive(Serialize, Deserialize)]
struct KeyPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    person: String,
    key: String,
}

#[derive(Serialize, Deserialize)]
struct ProposedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    claim: Box<Proposal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    imported: Option<Box<Imported>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attach: Option<Attach>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    correlation: Option<String>,
}

/// An accept of one version keeps the form it always had, `name` and
/// `version`; an accept of several names them in `versions`, so an entry
/// written before several could be accepted at once reads as it did.
#[derive(Serialize, Deserialize)]
struct AcceptedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    versions: Option<Vec<Named>>,
}

#[derive(Serialize, Deserialize)]
struct RepositoryPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    name: String,
    remote: String,
    session: bool,
}

#[derive(Serialize, Deserialize)]
struct NotedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    name: String,
    version: String,
    paragraph: u64,
    fingerprint: String,
    words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selected: Option<Selected>,
}

/// A send names no `read_up_to` and no `signers_last_act`: no key signs
/// it, and it links each note by its name.
#[derive(Serialize, Deserialize)]
struct SentPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    notes: Vec<String>,
}

/// A reject of one version keeps the form it always had, `name` and
/// `version`; a reject of several names them in `versions`, as an accept
/// does.
#[derive(Serialize, Deserialize)]
struct ApprovedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    plan: String,
    links: Vec<String>,
    outputs: Vec<String>,
    covers: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct RecordedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    change: Box<Change>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct OtherPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    links: Vec<String>,
    content: Box<serde_json::value::RawValue>,
}

#[derive(Serialize, Deserialize)]
struct RejectedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    versions: Option<Vec<Named>>,
    reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    round: Option<RoundWord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notes: Option<Vec<String>>,
}

/// The word of a reject's `round`.
#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum RoundWord {
    SendBack,
    Drop,
}

/// A reject's round from its `round` and its `notes`: `notes` only with
/// `send_back`.
fn round_of(round: Option<RoundWord>, notes: Option<Vec<String>>) -> Result<Option<Round>, String> {
    match (round, notes) {
        (None, None) => Ok(None),
        (Some(RoundWord::SendBack), notes) => Ok(Some(Round::SendBack {
            notes: notes.unwrap_or_default(),
        })),
        (Some(RoundWord::Drop), None) => Ok(Some(Round::Drop)),
        (_, Some(_)) => {
            Err("its form: a reject names notes only where its round is send_back".to_owned())
        }
    }
}

/// A withdrawal, and a deprecation, whose signed parts hold the same
/// fields.
#[derive(Serialize, Deserialize)]
struct WithdrawnPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    versions: Vec<Named>,
    reason: String,
}

/// A version of an intent proposed: the version, after the fields of
/// each signed act.
#[derive(Serialize, Deserialize)]
struct IntentProposedPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    intent: Box<IntentVersion>,
}

/// A person's answer to a version of an intent: the version, the answer,
/// for an accept alone `starts`, and for a split alone `into`. The struct's
/// read passes over `starts`, whatever it holds, and [`starts_in`] reads it.
#[derive(Serialize, Deserialize)]
struct IntentAnsweredPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    name: String,
    version: String,
    answer: IntentAnswer,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    starts: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    into: Option<Vec<IntentVersion>>,
}

/// A person's mark done, reopen or cancel of an intent: the version it
/// acts on, after the fields of each signed act.
#[derive(Serialize, Deserialize)]
struct IntentActPart {
    format: String,
    act: String,
    at: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    rules: u32,
    actor: Actor,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    read_up_to: Option<ReadUpTo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    signers_last_act: Option<Option<String>>,
    name: String,
    version: String,
}

/// The versions of an accept or a reject: `name` and `version` for one,
/// `versions` for several, never both and never one in `versions`.
fn one_or_several(
    act: &str,
    name: Option<String>,
    version: Option<String>,
    versions: Option<Vec<Named>>,
) -> Result<Vec<Named>, String> {
    match (name, version, versions) {
        (Some(name), Some(version), None) => Ok(vec![Named { name, version }]),
        (None, None, Some(several)) if several.len() > 1 => Ok(several),
        (None, None, Some(_)) => Err(format!(
            "its form: an {act} of one version names it by `name` and `version`"
        )),
        _ => Err(format!(
            "its form: an {act} names `name` and `version`, or `versions`"
        )),
    }
}

impl Entry {
    /// The entry's signed part: one JSON object, its fields `format`,
    /// `act`, `at`, `rules` where it is not 0, `actor` and then the act's
    /// own, in that order, so a signature covers the rule set; a proposal's
    /// `imported` after its `claim`, its `attach` after that and its
    /// `correlation` last, each only where present.
    pub fn signed_part(&self) -> String {
        let format = FORMAT.to_owned();
        let act = self.act.name().to_owned();
        let at = self.at;
        let rules = self.rules;
        let actor = self.actor.clone();
        let read_up_to = self.read.as_ref().map(|read| read.read_up_to.clone());
        let signers_last_act = self.read.as_ref().map(|read| read.signers_last_act.clone());
        let written = match &self.act {
            Act::Registered { person, key, owner } => serde_json::to_string(&RegisteredPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                person: person.clone(),
                key: key.clone(),
                owner: *owner,
            }),
            Act::KeyAdded { person, key } | Act::KeyRemoved { person, key } => {
                serde_json::to_string(&KeyPart {
                    format,
                    act,
                    at,
                    rules,
                    actor,
                    read_up_to: read_up_to.clone(),
                    signers_last_act: signers_last_act.clone(),
                    person: person.clone(),
                    key: key.clone(),
                })
            }
            Act::Proposed {
                claim,
                imported,
                attach,
                correlation,
            } => serde_json::to_string(&ProposedPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                claim: claim.clone(),
                imported: imported.clone(),
                attach: attach.clone(),
                correlation: correlation.clone(),
            }),
            Act::Accepted { versions } => serde_json::to_string(&match versions.as_slice() {
                [one] => AcceptedPart {
                    format,
                    act,
                    at,
                    rules,
                    actor,
                    read_up_to: read_up_to.clone(),
                    signers_last_act: signers_last_act.clone(),
                    name: Some(one.name.clone()),
                    version: Some(one.version.clone()),
                    versions: None,
                },
                several => AcceptedPart {
                    format,
                    act,
                    at,
                    rules,
                    actor,
                    read_up_to: read_up_to.clone(),
                    signers_last_act: signers_last_act.clone(),
                    name: None,
                    version: None,
                    versions: Some(several.to_vec()),
                },
            }),
            Act::Repository {
                name,
                remote,
                session,
            } => serde_json::to_string(&RepositoryPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                name: name.clone(),
                remote: remote.clone(),
                session: *session,
            }),
            Act::Rejected {
                versions,
                reason,
                round,
            } => {
                let (name, version, versions) = match versions.as_slice() {
                    [one] => (Some(one.name.clone()), Some(one.version.clone()), None),
                    several => (None, None, Some(several.to_vec())),
                };
                let notes = round
                    .as_ref()
                    .map(Round::notes)
                    .filter(|notes| !notes.is_empty())
                    .map(<[String]>::to_vec);
                serde_json::to_string(&RejectedPart {
                    format,
                    act,
                    at,
                    rules,
                    actor,
                    read_up_to: read_up_to.clone(),
                    signers_last_act: signers_last_act.clone(),
                    name,
                    version,
                    versions,
                    reason: reason.clone(),
                    round: round.as_ref().map(|round| match round {
                        Round::SendBack { .. } => RoundWord::SendBack,
                        Round::Drop => RoundWord::Drop,
                    }),
                    notes,
                })
            }
            Act::Withdrawn { versions, reason } | Act::Deprecated { versions, reason } => {
                serde_json::to_string(&WithdrawnPart {
                    format,
                    act,
                    at,
                    rules,
                    actor,
                    read_up_to: read_up_to.clone(),
                    signers_last_act: signers_last_act.clone(),
                    versions: versions.clone(),
                    reason: reason.clone(),
                })
            }
            Act::Noted {
                name,
                version,
                paragraph,
                fingerprint,
                words,
                selected,
            } => serde_json::to_string(&NotedPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                name: name.clone(),
                version: version.clone(),
                paragraph: *paragraph,
                fingerprint: fingerprint.clone(),
                words: words.clone(),
                selected: selected.clone(),
            }),
            Act::Sent { notes } => serde_json::to_string(&SentPart {
                format,
                act,
                at,
                rules,
                actor,
                notes: notes.clone(),
            }),
            Act::Approved {
                plan,
                links,
                outputs,
                covers,
            } => serde_json::to_string(&ApprovedPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                plan: plan.clone(),
                links: links.clone(),
                outputs: outputs.clone(),
                covers: covers.clone(),
            }),
            Act::Recorded { change, origin } => serde_json::to_string(&RecordedPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                change: change.clone(),
                origin: origin.clone(),
            }),
            Act::IntentProposed { intent } => serde_json::to_string(&IntentProposedPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                intent: intent.clone(),
            }),
            Act::IntentAnswered {
                name,
                version,
                answer,
                starts,
                into,
            } => serde_json::to_string(&IntentAnsweredPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                name: name.clone(),
                version: version.clone(),
                answer: *answer,
                starts: starts.clone(),
                into: Some(into.clone()).filter(|into| !into.is_empty()),
            }),
            Act::IntentMarkedDone { name, version }
            | Act::IntentReopened { name, version }
            | Act::IntentCanceled { name, version } => serde_json::to_string(&IntentActPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                name: name.clone(),
                version: version.clone(),
            }),
            Act::Other { links, content, .. } => serde_json::to_string(&OtherPart {
                format,
                act,
                at,
                rules,
                actor,
                read_up_to: read_up_to.clone(),
                signers_last_act: signers_last_act.clone(),
                links: links.clone(),
                content: serde_json::value::RawValue::from_string(content.clone())
                    .expect("an entry's content is JSON"),
            }),
        };
        written.expect("an entry's fields are all JSON")
    }

    /// Reads an entry back from its signed part as stored, answering
    /// what is wrong with its form where it is not one. It passes over a
    /// field that it does not know, at any depth, which a newer boom or the
    /// cloud wrote (a-reader-ignores-properties-its-pinned-set-lacks), so
    /// [`Entry::signed_part`] of what it gives need not be `signed`: whoever
    /// hashes or verifies an entry of the log takes its signed part as
    /// written.
    pub fn parse(signed: &str) -> Result<Entry, String> {
        let value: serde_json::Value = serde_json::from_str(signed)
            .map_err(|error| format!("its signed part is not JSON: {error}"))?;
        let field = |name: &str| value.get(name).and_then(serde_json::Value::as_str);
        match field("format") {
            Some(FORMAT) => {}
            Some(other) => return Err(format!("its format is {other}, not {FORMAT}")),
            None => return Err(format!("it names no format, {FORMAT}")),
        }
        let form = |error: serde_json::Error| format!("its form: {error}");
        match field("act") {
            Some("registered") => {
                let part: RegisteredPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Registered {
                        person: part.person,
                        key: part.key,
                        owner: part.owner,
                    },
                })
            }
            Some(act @ ("key_added" | "key_removed")) => {
                let part: KeyPart = serde_json::from_str(signed).map_err(form)?;
                let (person, key) = (part.person, part.key);
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: if act == "key_added" {
                        Act::KeyAdded { person, key }
                    } else {
                        Act::KeyRemoved { person, key }
                    },
                })
            }
            Some("proposed") => {
                let not_held = not_held_of(&value);
                if !not_held.is_empty() {
                    return Err(not_held.join("; "));
                }
                let part: ProposedPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Proposed {
                        claim: part.claim,
                        imported: part.imported,
                        attach: part.attach, correlation: part.correlation,
                    },
                })
            }
            Some("accepted") => {
                let part: AcceptedPart = serde_json::from_str(signed).map_err(form)?;
                let versions = one_or_several("accept", part.name, part.version, part.versions)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Accepted { versions },
                })
            }
            Some("repository") => {
                let part: RepositoryPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Repository {
                        name: part.name,
                        remote: part.remote,
                        session: part.session,
                    },
                })
            }
            Some("rejected") => {
                let part: RejectedPart = serde_json::from_str(signed).map_err(form)?;
                let versions = one_or_several("reject", part.name, part.version, part.versions)?;
                let round = round_of(part.round, part.notes)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Rejected {
                        versions,
                        reason: part.reason,
                        round,
                    },
                })
            }
            Some(act @ ("withdrawn" | "deprecated")) => {
                let part: WithdrawnPart = serde_json::from_str(signed).map_err(form)?;
                let (versions, reason) = (part.versions, part.reason);
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: if act == "withdrawn" {
                        Act::Withdrawn { versions, reason }
                    } else {
                        Act::Deprecated { versions, reason }
                    },
                })
            }
            Some("noted") => {
                let part: NotedPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Noted {
                        name: part.name,
                        version: part.version,
                        paragraph: part.paragraph,
                        fingerprint: part.fingerprint,
                        words: part.words,
                        selected: part.selected,
                    },
                })
            }
            Some("sent") => {
                let part: SentPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: None,
                    act: Act::Sent { notes: part.notes },
                })
            }
            Some("approved") => {
                let part: ApprovedPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Approved {
                        plan: part.plan,
                        links: part.links,
                        outputs: part.outputs,
                        covers: part.covers,
                    },
                })
            }
            Some("recorded") => {
                let part: RecordedPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Recorded {
                        change: part.change,
                        origin: part.origin,
                    },
                })
            }
            Some("intent_proposed") => {
                let part: IntentProposedPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::IntentProposed {
                        intent: part.intent,
                    },
                })
            }
            Some("intent_answered") => {
                let part: IntentAnsweredPart = serde_json::from_str(signed).map_err(form)?;
                if part.into.as_ref().is_some_and(Vec::is_empty) {
                    return Err(
                        "its form: an answer names `into` only with the two intents of a split"
                            .to_owned(),
                    );
                }
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::IntentAnswered {
                        name: part.name,
                        version: part.version,
                        answer: part.answer,
                        starts: starts_in(&value, part.answer),
                        into: part.into.unwrap_or_default(),
                    },
                })
            }
            Some(act @ ("intent_marked_done" | "intent_reopened" | "intent_canceled")) => {
                let part: IntentActPart = serde_json::from_str(signed).map_err(form)?;
                let (name, version) = (part.name, part.version);
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: match act {
                        "intent_marked_done" => Act::IntentMarkedDone { name, version },
                        "intent_reopened" => Act::IntentReopened { name, version },
                        _ => Act::IntentCanceled { name, version },
                    },
                })
            }
            Some(other) if other.contains('.') => {
                let part: OtherPart = serde_json::from_str(signed).map_err(form)?;
                Ok(Entry {
                    at: part.at,
                    rules: part.rules,
                    actor: part.actor,
                    read: read_of(part.read_up_to, part.signers_last_act)?,
                    act: Act::Other {
                        act: part.act,
                        links: part.links,
                        content: part.content.get().to_owned(),
                    },
                })
            }
            Some(other) => Err(format!(
                "its act is {other}, none of registered, key_added, key_removed, proposed, accepted, rejected, withdrawn, repository, noted, sent, approved, recorded, intent_proposed, intent_answered, intent_marked_done, intent_reopened and intent_canceled, nor another tool's <tool>.<type>"
            )),
            None => Err("it names no act".to_owned()),
        }
    }
}

/// What the answer `answer`, whose signed part is `value`, starts: its
/// `starts`, where it is an accept and `starts` has its form. Any other
/// `starts` is passed over and refuses nothing, since a boom that does not
/// know the field counts the entry under the same rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under). What boom writes
/// is held to the form ([`crate::intent::check_new`]).
fn starts_in(value: &serde_json::Value, answer: IntentAnswer) -> Option<String> {
    value
        .get("starts")
        .filter(|_| answer == IntentAnswer::Accept)
        .and_then(serde_json::Value::as_str)
        .filter(|starts| crate::intent::check_starts(starts).is_ok())
        .map(str::to_owned)
}

/// Whether a rule set is 0, which a signed part leaves out.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(rules: &u32) -> bool {
    *rules == 0
}

/// An entry's act hash: the SHA-256 of its signed part as stored, which
/// holds no number, no chain and no signature, so a link to it holds
/// wherever the entry is ordered
/// (a-link-is-the-hash-of-the-signed-part-it-names).
pub fn act_hash(signed: &str) -> String {
    crate::sha256_hex(signed.as_bytes())
}

/// An entry's hash: the SHA-256 of its `prev`, a newline, its signed
/// part, a newline and its armored signature or nothing.
pub fn hash(prev: &str, signed: &str, signature: Option<&str>) -> String {
    let mut bytes = Vec::with_capacity(prev.len() + signed.len() + 2);
    bytes.extend_from_slice(prev.as_bytes());
    bytes.push(b'\n');
    bytes.extend_from_slice(signed.as_bytes());
    bytes.push(b'\n');
    bytes.extend_from_slice(signature.unwrap_or("").as_bytes());
    crate::sha256_hex(&bytes)
}

/// Each part of the proposal `value` that a published version of the
/// store's schema holds and this boom does not, in words: the form that
/// version 5 gives a relationship and an example. Passed over in silence, each would say less here than its
/// author wrote.
fn not_held_of(value: &serde_json::Value) -> Vec<String> {
    let Some(claim) = value.get("claim") else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    match claim.get("kind").and_then(serde_json::Value::as_str) {
        Some("relationship") if claim.get("relationship").is_none() => parts.push(format!(
            "a relationship is a {}, whose claim holds `relationship`: this one holds none",
            v8::Proposed::NAME
        )),
        Some("example") => {
            parts.push("it proposes an example, and this boom holds no example".to_owned());
        }
        _ => {}
    }
    parts
}

/// The name of the event that boom writes for each act, `v<N>.<Name>`,
/// by the act's name as an entry writes it; another tool's act is
/// `v1.Appended`. A key's add and its removal are events of version 2,
/// which version 1 does not hold; each act on an intent is its event of
/// version 6 (boom-keeps-each-intent), and a person's answer to an
/// intent's version is version 7's
/// (a-person-accepts-rejects-or-splits-an-intents-version); a deprecation
/// is version 8's (boom-supersede-retires-an-accepted-claim); each other
/// act's event is of version 1. A proposal is `v1.Proposed` here, and
/// [`Event::of`] writes a relationship, a version that gives a tier and a
/// version that lists the claims it supersedes as a `v8.Proposed`, any other that
/// names a correlation id as a `v7.Proposed` and any other whose claim names
/// its intents as a `v5.Proposed`. boom writes a person's accept and reject
/// as version 1, which their host reports; the cloud writes a member's as version 2,
/// which [`events_of`] names too.
pub fn event_name(act: &str) -> &'static str {
    match act {
        "registered" => v1::Registered::NAME,
        "key_added" => v2::KeyAdded::NAME,
        "key_removed" => v2::KeyRemoved::NAME,
        "proposed" => v1::Proposed::NAME,
        "accepted" => v1::Accepted::NAME,
        "repository" => v1::RepositorySet::NAME,
        "rejected" => v1::Rejected::NAME,
        "withdrawn" => v1::Withdrawn::NAME,
        "deprecated" => v8::Deprecated::NAME,
        "noted" => v1::Noted::NAME,
        "sent" => v1::Sent::NAME,
        "approved" => v1::Approved::NAME,
        "recorded" => v1::Recorded::NAME,
        "intent_proposed" => v6::IntentProposed::NAME,
        "intent_answered" => v7::IntentAnswered::NAME,
        "intent_marked_done" => v6::IntentMarkedDone::NAME,
        "intent_reopened" => v6::IntentReopened::NAME,
        "intent_canceled" => v6::IntentCanceled::NAME,
        _ => v1::Appended::NAME,
    }
}

/// The events that an entry of the act `act` may be, the one that boom
/// writes first: an accept is `v1.Accepted` or `v2.Accepted`, a reject
/// `v1.Rejected` or `v2.Rejected`, one act in two events, a proposal
/// `v1.Proposed`, `v5.Proposed`, `v7.Proposed` or `v8.Proposed`, and each
/// other act is the one event of [`event_name`]. Version 2's accept and reject
/// are a member's act that the cloud writes under the member's own
/// permission
/// (a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission).
pub fn events_of(act: &str) -> &'static [&'static str] {
    match act {
        "accepted" => &[v1::Accepted::NAME, v2::Accepted::NAME],
        "rejected" => &[v1::Rejected::NAME, v2::Rejected::NAME],
        "registered" => &[v1::Registered::NAME],
        "key_added" => &[v2::KeyAdded::NAME],
        "key_removed" => &[v2::KeyRemoved::NAME],
        "proposed" => &[
            v1::Proposed::NAME,
            v5::Proposed::NAME,
            v7::Proposed::NAME,
            v8::Proposed::NAME,
        ],
        "repository" => &[v1::RepositorySet::NAME],
        "withdrawn" => &[v1::Withdrawn::NAME],
        "deprecated" => &[v8::Deprecated::NAME],
        "noted" => &[v1::Noted::NAME],
        "sent" => &[v1::Sent::NAME],
        "approved" => &[v1::Approved::NAME],
        "recorded" => &[v1::Recorded::NAME],
        "intent_proposed" => &[v6::IntentProposed::NAME],
        "intent_answered" => &[v7::IntentAnswered::NAME],
        "intent_marked_done" => &[v6::IntentMarkedDone::NAME],
        "intent_reopened" => &[v6::IntentReopened::NAME],
        "intent_canceled" => &[v6::IntentCanceled::NAME],
        _ => &[v1::Appended::NAME],
    }
}

/// LiveStore's input of an event of the generated type `E`, from its
/// arguments `args`: refused, saying why, where they do not hold to `E`.
fn typed<E: livestore_schema::Event>(
    args: serde_json::Value,
) -> Result<livestore_schema::EventInput, String> {
    serde_json::from_value::<E>(args)
        .map(Into::into)
        .map_err(|error| format!("its event {} does not hold to its schema: {error}", E::NAME))
}

/// Holds the arguments `args` of an event to the generated type `E`:
/// refused, saying why, where they do not hold to it.
fn held<E: livestore_schema::Event>(args: serde_json::Value) -> Result<(), String> {
    serde_json::from_value::<E>(args)
        .map(|_| ())
        .map_err(|error| format!("its event {} does not hold to its schema: {error}", E::NAME))
}

/// How the judge reads an event of boom's store, from the event's type
/// that weir writes from the schema: its name, LiveStore's input of it
/// and its arguments held to its type
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[derive(Clone, Copy)]
struct Reading {
    /// The event's name, `v<N>.<Name>`, as the generated type gives it.
    name: &'static str,
    /// LiveStore's input of the event, from its arguments.
    input: fn(serde_json::Value) -> Result<livestore_schema::EventInput, String>,
    /// The event's arguments held to its generated type.
    read: fn(serde_json::Value) -> Result<(), String>,
}

/// The reading of the event of the generated type `E`.
const fn reading<E: livestore_schema::Event>() -> Reading {
    Reading {
        name: E::NAME,
        input: typed::<E>,
        read: held::<E>,
    }
}

/// Each event that the judge reads, in the order of the acts.
const READINGS: [Reading; 24] = [
    reading::<v1::Registered>(),
    reading::<v2::KeyAdded>(),
    reading::<v2::KeyRemoved>(),
    reading::<v1::Proposed>(),
    reading::<v5::Proposed>(),
    reading::<v7::Proposed>(),
    reading::<v8::Proposed>(),
    reading::<v1::Accepted>(),
    reading::<v2::Accepted>(),
    reading::<v1::RepositorySet>(),
    reading::<v1::Rejected>(),
    reading::<v2::Rejected>(),
    reading::<v1::Withdrawn>(),
    reading::<v8::Deprecated>(),
    reading::<v1::Noted>(),
    reading::<v1::Sent>(),
    reading::<v1::Approved>(),
    reading::<v1::Recorded>(),
    reading::<v6::IntentProposed>(),
    reading::<v7::IntentAnswered>(),
    reading::<v6::IntentMarkedDone>(),
    reading::<v6::IntentReopened>(),
    reading::<v6::IntentCanceled>(),
    reading::<v1::Appended>(),
];

/// The reading of the event `name`: refused, saying so, where the judge
/// does not read it.
fn reading_of(name: &str) -> Result<Reading, String> {
    READINGS
        .iter()
        .find(|reading| reading.name == name)
        .copied()
        .ok_or_else(|| format!("boom's judge does not read its event {name}"))
}

/// The name of each event of boom's store that the judge reads, in the
/// order of the acts.
pub const EVENT_NAMES: [&str; 24] = {
    let mut names = [""; 24];
    let mut at = 0;
    while at < READINGS.len() {
        names[at] = READINGS[at].name;
        at += 1;
    }
    names
};

/// What the judge does with an event of the log, by the event's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// The judge reads it: its leaf, its judgment and its rows.
    Read,
    /// The judge does not read it, and its schema marks it skippable: its
    /// leaf alone.
    Skip,
    /// The judge does not read it, and nothing marks it skippable: the
    /// tables stop before it, and nothing is written.
    Stop,
}

impl Class {
    /// Its word: `read`, `skip` or `stop`.
    pub fn word(self) -> &'static str {
        match self {
            Class::Read => "read",
            Class::Skip => "skip",
            Class::Stop => "stop",
        }
    }
}

/// The class of the event `name`, by the events that the judge reads and
/// those that the pinned set marks skippable. An event that the pinned set
/// lacks stops the tables, since boom cannot see a mark of it
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
pub fn class_of(name: &str) -> Class {
    class_among(name, &EVENT_NAMES, crate::events::SKIPPABLE)
}

/// The class of the event `name` where the judge reads the events `read`
/// and the set marks the events `skippable`.
pub fn class_among(name: &str, read: &[&str], skippable: &[&str]) -> Class {
    if read.contains(&name) {
        Class::Read
    } else if skippable.contains(&name) {
        Class::Skip
    } else {
        Class::Stop
    }
}

/// The permission of an event that a host reports, which is each event
/// that boom commits.
pub const HOST_REPORT: &str = "boomdrive.host.report";

/// The permission that the event `name` asks, from `x-permission` of its
/// file in the pinned set: none where the set holds no such event.
pub fn permission_of(name: &str) -> Option<&'static str> {
    static PERMISSIONS: std::sync::LazyLock<BTreeMap<String, String>> =
        std::sync::LazyLock::new(|| {
            SCHEMAS
                .iter()
                .flat_map(|version| {
                    version.files.iter().filter_map(|(name, text)| {
                        let permission = parse(text)["x-permission"].as_str()?.to_owned();
                        Some((format!("v{}.{name}", version.number), permission))
                    })
                })
                .collect()
        });
    PERMISSIONS.get(name).map(String::as_str)
}

/// The rule set that the signed part `signed` names, where it is later
/// than `known`, the newest rule set of a judge. It is read from the JSON
/// alone, since an entry of a later rule set may have a form that this boom
/// does not read.
pub fn later_rule_set(signed: &str, known: u32) -> Option<u64> {
    #[derive(Deserialize)]
    struct Named {
        rules: Option<serde_json::Value>,
    }
    serde_json::from_str::<Named>(signed)
        .ok()?
        .rules?
        .as_u64()
        .filter(|rules| *rules > u64::from(known))
}

/// Holds the event `name`, whose entry's signed part is `signed`, to what
/// boom commits: refused, naming it, where the pinned set lacks it, where
/// the judge does not read it or does not know its entry's rule set, which
/// would stop boom's own tables, and where its permission is not
/// [`HOST_REPORT`], which the store's object in the cloud refuses from a
/// host, holding each later event of the drive on the machine
/// (a-members-accept-and-reject-are-events-of-version-2-and-boom-writes-version-1).
pub fn may_commit(name: &str, signed: &str) -> Result<(), String> {
    let Some(permission) = permission_of(name) else {
        return Err(format!("its event {name} is none of boom's schema"));
    };
    if class_of(name) != Class::Read {
        return Err(format!(
            "boom does not commit the event {name}, which it does not read"
        ));
    }
    if permission != HOST_REPORT {
        return Err(format!(
            "boom does not commit the event {name}, whose permission is {permission}: boom commits an event of {HOST_REPORT} alone"
        ));
    }
    if let Some(rules) = later_rule_set(signed, crate::judge::RULES) {
        return Err(format!(
            "boom does not commit the event {name} of rule set {rules}, which this boom does not know: a newer boom judges it"
        ));
    }
    Ok(())
}

/// A blob that an event carries: its fingerprint, the SHA-256 of its
/// bytes, and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    /// The fingerprint the event gives it.
    pub fingerprint: String,
    /// Its bytes.
    pub bytes: Vec<u8>,
}

impl Blob {
    /// The blob of `bytes`, named by their SHA-256.
    pub fn of(bytes: &[u8]) -> Blob {
        Blob {
            fingerprint: crate::sha256_hex(bytes),
            bytes: bytes.to_vec(),
        }
    }
}

/// Each version of boom's store schema as the Rust that weir writes from
/// the pinned set holds it: its number, the text of its `shared.schema.json`
/// and the text of each event's file, by the event's `<Name>`. The judge
/// keeps no list of the schema's files or versions of its own, and a test
/// holds these to the generated `VERSIONS`
/// (a-reader-names-each-event-by-its-stores-generated-definition).
const SCHEMAS: [weir_instance::Version<'static>; 7] = [
    crate::events::v1::SCHEMA,
    crate::events::v2::SCHEMA,
    crate::events::v3::SCHEMA,
    crate::events::v5::SCHEMA,
    crate::events::v6::SCHEMA,
    crate::events::v7::SCHEMA,
    crate::events::v8::SCHEMA,
];

/// The registry of each version's shared definitions, each at
/// `json-schema:///v<N>/shared.schema.json`.
fn registry() -> jsonschema::Registry<'static> {
    jsonschema::Registry::new()
        .extend(SCHEMAS.iter().filter_map(|version| {
            version.shared.map(|shared| {
                (
                    format!("json-schema:///v{}/shared.schema.json", version.number),
                    parse(shared),
                )
            })
        }))
        .and_then(|registry| registry.prepare())
        .expect("the crate's schema resolves")
}

/// A file of the crate's schema, read as JSON.
fn parse(text: &str) -> serde_json::Value {
    serde_json::from_str(text).expect("the crate's schema reads")
}

/// The most bytes that a body holds: 256 KiB
/// (booms-event-holds-the-signed-part-as-written-and-its-new-blobs).
pub const LARGEST_BODY: usize = 262_144;

/// Holds the body `bytes` to [`LARGEST_BODY`]: refused, naming its size
/// and the limit, where it is larger.
pub fn body_fits(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > LARGEST_BODY {
        return Err(format!(
            "the body is {} bytes: a body is 256 KiB or less",
            crate::grouped(bytes.len())
        ));
    }
    Ok(())
}

/// Holds the arguments `args` of the event `name` to its file of boom's
/// store schema, by the checker of its name that `checkers` hold: refused,
/// saying where and by which keyword, where the event is none of the
/// schema's or does not hold to it. An open store gives its own checkers,
/// and [`crate::checkers::own`] gives those of a reader that has none.
pub fn held_to_schema(
    name: &str,
    args: &serde_json::Value,
    checkers: &dyn Checkers,
) -> Result<(), String> {
    checkers
        .checker(name)
        .and_then(|checker| checker.check(args))
        .map_err(|refused| not_held(name, &refused))
}

/// The words of `refused`, a checker's refusal of the event `name`.
fn not_held(name: &str, refused: &Refused) -> String {
    match refused {
        Refused::Unknown { .. } => format!("its event {name} is none of boom's schema"),
        Refused::Failed { failures, .. } => {
            let mut places: Vec<String> = failures
                .iter()
                .map(|failure| {
                    let at = match failure.at.as_str() {
                        "" => "its root",
                        at => at,
                    };
                    format!("{at} fails `{}`", failure.keyword)
                })
                .collect();
            // A judgment keeps these words, so their order never changes.
            places.sort();
            format!(
                "its event {name} does not hold to its schema: {}",
                places.join(", ")
            )
        }
        other => other.to_string(),
    }
}

/// The definition in its version's `shared.schema.json` of the signed
/// part of the event `name`'s entry, named for the event: the `<Name>` of
/// `v<N>.<Name>` in snake case, with `_entry`, `proposed_entry` for
/// `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. None for an event
/// that the judge does not read.
pub fn definition_of(name: &str) -> Option<&'static str> {
    static DEFINITIONS: std::sync::LazyLock<BTreeMap<&'static str, String>> =
        std::sync::LazyLock::new(|| {
            EVENT_NAMES
                .iter()
                .map(|event| {
                    let named = event.split_once('.').map_or(*event, |(_, named)| named);
                    let mut snake = String::new();
                    for (at, letter) in named.chars().enumerate() {
                        if letter.is_ascii_uppercase() && at > 0 {
                            snake.push('_');
                        }
                        snake.push(letter.to_ascii_lowercase());
                    }
                    (*event, format!("{snake}_entry"))
                })
                .collect()
        });
    DEFINITIONS.get(name).map(String::as_str)
}

/// A validator for the entry of each event, by the event's name, built
/// once from a reference to its definition in its version's shared
/// definitions.
fn definition_validators() -> &'static BTreeMap<String, jsonschema::Validator> {
    static VALIDATORS: std::sync::OnceLock<BTreeMap<String, jsonschema::Validator>> =
        std::sync::OnceLock::new();
    VALIDATORS.get_or_init(|| {
        let registry = registry();
        EVENT_NAMES
            .iter()
            .map(|name| {
                let definition =
                    definition_of(name).expect("each event has its entry's definition");
                let version = name
                    .split_once('.')
                    .map_or("v1", |(version, _)| version);
                let reference = serde_json::json!({
                    "$schema": "https://json-schema.org/draft/2020-12/schema",
                    "$ref": format!("json-schema:///{version}/shared.schema.json#/$defs/{definition}"),
                });
                let validator = jsonschema::options()
                    .with_registry(&registry)
                    .with_base_uri(format!("json-schema:///{version}/entry.schema.json"))
                    .build(&reference)
                    .expect("the crate's schema builds");
                ((*name).to_owned(), validator)
            })
            .collect()
    })
}

/// Holds the signed part `signed` of an event `name` to the definition of
/// its entry in boom's store schema: refused, naming each place and the
/// keyword that refuses it, where the event is none of the schema's, the
/// signed part is not JSON or it does not hold to its definition. Boom's
/// judge reads a signed part with its own structs; the tests hold those
/// to the definitions with this.
pub fn held_to_definition(name: &str, signed: &str) -> Result<(), String> {
    let (Some(definition), Some(validator)) =
        (definition_of(name), definition_validators().get(name))
    else {
        return Err(format!("its event {name} is none of boom's schema"));
    };
    let value: serde_json::Value = serde_json::from_str(signed)
        .map_err(|error| format!("its signed part is not JSON: {error}"))?;
    let mut places: Vec<String> = validator
        .iter_errors(&value)
        .map(|error| {
            let at = error.instance_path().as_str();
            let at = if at.is_empty() { "its root" } else { at };
            format!("{at} fails `{}`", error.kind().keyword())
        })
        .collect();
    if places.is_empty() {
        return Ok(());
    }
    places.sort();
    places.dedup();
    Err(format!(
        "its signed part does not hold to {definition}: {}",
        places.join(", ")
    ))
}

/// The checker of the signed part of the event `name`'s entry: weir's
/// checker of a file that is a reference to the entry's definition, in the
/// version's own shared definitions. Refused as unknown for an event that
/// the judge does not read.
pub(crate) fn definition_checker(name: &str) -> Result<weir_instance::Checker, Refused> {
    let unknown = || Refused::Unknown {
        name: name.to_owned(),
    };
    let definition = definition_of(name).ok_or_else(unknown)?;
    let (version, event) = name.split_once('.').ok_or_else(unknown)?;
    let version = SCHEMAS
        .iter()
        .find(|schema| version == format!("v{}", schema.number))
        .ok_or_else(unknown)?;
    let reference = serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$ref": format!("shared.schema.json#/$defs/{definition}"),
    })
    .to_string();
    let entry = weir_instance::Version {
        number: version.number,
        shared: version.shared,
        files: &[(event, reference.as_str())],
    };
    weir_instance::checker(&[entry], name)
}

/// The place of each field of the signed part `signed` that the definition
/// of the event `name`'s entry does not name, at any depth, as a JSON
/// Pointer, ordered, for the check of what boom writes, since the judge
/// reads past each one. A place is weir's, which names a field whose own
/// name holds a secret by its object, and an empty one is the signed part
/// itself. None for any other fault, which the judge refuses.
pub fn fields_not_known(name: &str, signed: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(signed) else {
        return Vec::new();
    };
    match crate::checkers::definitions()
        .checker(name)
        .and_then(|checker| checker.write(&value))
    {
        Err(Refused::Lacking { fields, .. }) => fields,
        _ => Vec::new(),
    }
}

/// A file that an event lists: its fingerprint, the SHA-256 of its
/// bytes, and its size. Its bytes lie beside the store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// Its fingerprint.
    pub fingerprint: String,
    /// Its size in bytes.
    pub size: u64,
}

impl File {
    /// The file of `bytes`, named by their SHA-256.
    pub fn of(bytes: &[u8]) -> File {
        File {
            fingerprint: crate::sha256_hex(bytes),
            size: bytes.len() as u64,
        }
    }
}

/// An entry's event: its name, `v<N>.<Name>` for its act, the entry's
/// signed part exactly as boom wrote it, its signature, the bodies it
/// carries and the files it lists
/// (booms-event-holds-the-signed-part-as-written-and-its-new-blobs). It
/// names no place in the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The event's name.
    pub name: String,
    /// The entry's signed part, as written.
    pub signed: String,
    /// Its armored signature, where it has one.
    pub signature: Option<String>,
    /// The blobs it carries, each once: the bodies that its entry names
    /// first, or, in an older boom's event, each blob that it names first.
    pub blobs: Vec<Blob>,
    /// The files it lists, each once, or none in an event that an older
    /// boom wrote, which carries its files in `blobs`
    /// (an-event-with-no-files-is-an-older-booms-and-carries-each-blob).
    pub files: Option<Vec<File>>,
}

/// The arguments of each event, as weir writes them from the schema.
#[derive(Serialize)]
struct Args<'a> {
    signed: &'a str,
    signature: Option<&'a str>,
    blobs: Vec<BlobArg>,
    #[serde(skip_serializing_if = "Option::is_none")]
    files: Option<&'a [File]>,
}

#[derive(Serialize, Deserialize)]
struct BlobArg {
    fingerprint: String,
    bytes: String,
}

impl Event {
    /// The event of the entry whose signed part is `signed`, with its
    /// signature and `blobs`, the bodies it names that no event before it
    /// carries, each once, listing no file: [`Event::listing`] gives its
    /// files.
    pub fn of(signed: &str, signature: Option<&str>, blobs: &[Blob]) -> Event {
        let value = serde_json::from_str::<serde_json::Value>(signed).ok();
        let act = value
            .as_ref()
            .and_then(|value| value.get("act")?.as_str().map(str::to_owned))
            .unwrap_or_default();
        // A relationship, a version of a context that gives a tier and a
        // version that lists the claims it supersedes are a `v8.Proposed`,
        // any other version with a correlation id a `v7.Proposed`, any other
        // that names its intents a `v5.Proposed`, and any other a
        // `v1.Proposed`.
        let claim = value.as_ref().and_then(|value| value.get("claim"));
        let relates = claim
            .and_then(|claim| claim.get("kind")?.as_str())
            .is_some_and(|kind| kind == Kind::Relationship.as_str());
        let gives_a_tier = [TestingTier::FIELD, PlanningTier::FIELD]
            .iter()
            .any(|field| claim.is_some_and(|claim| claim[*field].is_string()));
        let lists = |field: &str| {
            claim
                .and_then(|claim| claim.get(field)?.as_array())
                .is_some_and(|list| !list.is_empty())
        };
        let correlated = value
            .as_ref()
            .is_some_and(|value| value.get("correlation").is_some());
        let name = if act == "proposed" && (relates || gives_a_tier || lists("supersedes")) {
            v8::Proposed::NAME
        } else if act == "proposed" && correlated {
            v7::Proposed::NAME
        } else if act == "proposed" && lists("intents") {
            v5::Proposed::NAME
        } else {
            event_name(&act)
        };
        let mut carried: Vec<Blob> = Vec::new();
        for blob in blobs {
            if !carried
                .iter()
                .any(|kept| kept.fingerprint == blob.fingerprint)
            {
                carried.push(blob.clone());
            }
        }
        Event {
            name: name.to_owned(),
            signed: signed.to_owned(),
            signature: signature.map(str::to_owned),
            blobs: carried,
            files: Some(Vec::new()),
        }
    }

    /// The event, listing `files`, the files its entry names that no
    /// event before it names, each once.
    pub fn listing(mut self, files: &[File]) -> Event {
        let mut listed: Vec<File> = Vec::new();
        for file in files {
            if !listed
                .iter()
                .any(|kept| kept.fingerprint == file.fingerprint)
            {
                listed.push(file.clone());
            }
        }
        self.files = Some(listed);
        self
    }

    /// The event's arguments: `signed`, `signature`, `blobs`, each
    /// blob's bytes in base64, and `files` where it lists them.
    pub fn args(&self) -> serde_json::Value {
        use base64::Engine as _;
        serde_json::to_value(Args {
            signed: &self.signed,
            signature: self.signature.as_deref(),
            blobs: self
                .blobs
                .iter()
                .map(|blob| BlobArg {
                    fingerprint: blob.fingerprint.clone(),
                    bytes: base64::engine::general_purpose::STANDARD.encode(&blob.bytes),
                })
                .collect(),
            files: self.files.as_deref(),
        })
        .expect("an event's arguments are JSON")
    }

    /// The event as LiveStore commits it, through the Rust that weir
    /// writes from the schema: refused, saying why, where it does not
    /// hold to its schema, by the checkers that `checkers` hold.
    pub fn input(&self, checkers: &dyn Checkers) -> Result<livestore_schema::EventInput, String> {
        let args = self.args();
        held_to_schema(&self.name, &args, checkers)?;
        (reading_of(&self.name)?.input)(args)
    }

    /// Reads the event `name` back from its arguments `args`, without each
    /// property that its schema lacks, at any depth
    /// (a-reader-ignores-properties-its-pinned-set-lacks), the rest held to
    /// the schema by the checkers that `checkers` hold, through the Rust that
    /// weir writes from it: refused, saying why, where the event is not one
    /// of the schema's, or the rest does not hold to it. A commit holds the
    /// arguments whole to the schema first ([`held_to_schema`]).
    pub fn read(
        name: &str,
        args: &serde_json::Value,
        checkers: &dyn Checkers,
    ) -> Result<Event, String> {
        let args = checkers
            .checker(name)
            .and_then(|checker| checker.read(args.clone()))
            .map_err(|refused| not_held(name, &refused))?;
        let reading = reading_of(name)?;
        let unread = |error: serde_json::Error| {
            format!("its event {name} does not hold to its schema: {error}")
        };
        let signed = Event::signed_of(&args);
        let signature = args["signature"].as_str().map(str::to_owned);
        let blobs = Vec::<BlobArg>::deserialize(&args["blobs"]).map_err(unread)?;
        let files = args
            .get("files")
            .map(Vec::<File>::deserialize)
            .transpose()
            .map_err(unread)?;
        // The type takes the arguments last, so they are copied once.
        (reading.read)(args)?;
        let blobs = blobs
            .into_iter()
            .map(|blob| {
                use base64::Engine as _;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(&blob.bytes)
                    .map_err(|error| {
                        format!("its blob {} is not base64: {error}", blob.fingerprint)
                    })?;
                Ok(Blob {
                    fingerprint: blob.fingerprint,
                    bytes,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Event {
            name: name.to_owned(),
            signed,
            signature,
            blobs,
            files,
        })
    }

    /// The signed part that the arguments `args` of an event hold, where
    /// they hold one as text, whether or not the event holds to its
    /// schema.
    pub fn signed_of(args: &serde_json::Value) -> String {
        args.get("signed")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    /// Checks the event against the entry its signed part gives: its
    /// name is one of the entry's act's, a relationship, a version that
    /// gives a tier or one that lists the claims it supersedes a
    /// `v8.Proposed`, a
    /// version with a correlation id a `v7.Proposed` or a `v8.Proposed`, a
    /// version that names its intents no `v1.Proposed`, each blob it carries
    /// hashes to its fingerprint, and, where it lists its files, each blob is a
    /// body of its version of [`LARGEST_BODY`] bytes or less and each
    /// file it lists is one its entry names, listed once. An event that
    /// fails any of these counts for nothing.
    pub fn check(&self, entry: &Entry) -> Result<(), String> {
        let named = events_of(entry.act.name());
        if !named.contains(&self.name.as_str()) {
            return Err(format!(
                "its event's name, {}, is not its act's: the act {} is the event {}",
                self.name,
                entry.act.name(),
                named.join(" or ")
            ));
        }
        if let Act::Proposed {
            claim, correlation, ..
        } = &entry.act
        {
            if self.name != v8::Proposed::NAME && claim.kind == Kind::Relationship {
                return Err(format!(
                    "it is a {} of a relationship: a relationship is a {}",
                    self.name,
                    v8::Proposed::NAME
                ));
            }
            if self.name != v8::Proposed::NAME && claim.gives_a_tier() {
                return Err(format!(
                    "it is a {} whose claim gives a tier: a version that gives a tier is a {}",
                    self.name,
                    v8::Proposed::NAME
                ));
            }
            match &claim.supersedes {
                Some(Supersedes::List(_)) if self.name != v8::Proposed::NAME => {
                    return Err(format!(
                        "it is a {} whose claim lists the claims it supersedes: a version that lists them is a {}",
                        self.name,
                        v8::Proposed::NAME
                    ));
                }
                Some(Supersedes::One(_)) if self.name == v8::Proposed::NAME => {
                    return Err(format!(
                        "it is a {} whose claim names one superseded claim outside a list: version 8 lists them",
                        self.name
                    ));
                }
                _ => {}
            }
            if correlation.is_some()
                && ![v7::Proposed::NAME, v8::Proposed::NAME].contains(&self.name.as_str())
            {
                return Err(format!(
                    "it is a {} that names a correlation id: a version with a correlation id is a {} or a {}",
                    self.name,
                    v7::Proposed::NAME,
                    v8::Proposed::NAME
                ));
            }
            if self.name == v1::Proposed::NAME && !claim.intents.is_empty() {
                return Err(
                    "it is a v1.Proposed whose claim names intents: a version that names its intents is a v5.Proposed"
                        .to_owned(),
                );
            }
        }
        for blob in &self.blobs {
            if crate::sha256_hex(&blob.bytes) != blob.fingerprint {
                return Err(format!(
                    "its blob {} does not hash to its fingerprint",
                    blob.fingerprint
                ));
            }
        }
        let Some(files) = &self.files else {
            return Ok(());
        };
        // An event that lists its files carries the bodies of its
        // versions alone, and one that carries more counts for nothing.
        let bodies = entry.bodies_named();
        for blob in &self.blobs {
            if !bodies.contains(&blob.fingerprint) {
                return Err(format!(
                    "its event carries the blob {}, which is not the body of its version",
                    blob.fingerprint
                ));
            }
            if blob.bytes.len() > LARGEST_BODY {
                return Err(format!(
                    "its body {} is {} bytes: a body is {} bytes or less",
                    blob.fingerprint,
                    crate::grouped(blob.bytes.len()),
                    crate::grouped(LARGEST_BODY)
                ));
            }
        }
        let named = entry.files_named();
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for file in files {
            if !seen.insert(&file.fingerprint) {
                return Err(format!(
                    "its event lists the file {} twice",
                    file.fingerprint
                ));
            }
            if !named.contains(&file.fingerprint) {
                return Err(format!(
                    "its event lists the file {}, which its entry does not name",
                    file.fingerprint
                ));
            }
        }
        Ok(())
    }
}

impl Entry {
    /// The fingerprints of the blobs the entry names, each once, in
    /// order: its bodies and then its files.
    pub fn blobs_named(&self) -> Vec<String> {
        let mut named = self.bodies_named();
        for file in self.files_named() {
            if !named.contains(&file) {
                named.push(file);
            }
        }
        named
    }

    /// The fingerprint of each body that the entry names: a proposal's, a
    /// version of an intent's, or each of a split's intents', where it
    /// names one.
    pub fn bodies_named(&self) -> Vec<String> {
        match &self.act {
            Act::Proposed { claim, .. } => claim.body.iter().cloned().collect(),
            Act::IntentProposed { intent } => intent.body.iter().cloned().collect(),
            Act::IntentAnswered { into, .. } => {
                let mut named: Vec<String> = Vec::new();
                for body in into.iter().filter_map(|intent| intent.body.as_ref()) {
                    if !named.contains(body) {
                        named.push(body.clone());
                    }
                }
                named
            }
            _ => Vec::new(),
        }
    }

    /// The fingerprints of the files the entry names, each once, in
    /// order: the files of a proposal's origin and the images of a
    /// narrative, and the files of a change record's version. A file
    /// that is the entry's body too is its body alone.
    pub fn files_named(&self) -> Vec<String> {
        let bodies = self.bodies_named();
        let mut named: Vec<String> = Vec::new();
        let mut name = |fingerprint: &str| {
            if !bodies.iter().any(|body| body == fingerprint)
                && !named.iter().any(|kept| kept == fingerprint)
            {
                named.push(fingerprint.to_owned());
            }
        };
        match &self.act {
            Act::Proposed { claim, .. } => {
                for origin in &claim.origin {
                    if let crate::claim::Origin::File { fingerprint, .. } = origin {
                        name(fingerprint);
                    }
                }
                for image in &claim.images {
                    name(image);
                }
            }
            Act::Recorded { change, .. } => {
                for file in &change.files {
                    name(&file.sha256);
                }
            }
            _ => {}
        }
        named
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registration() -> Entry {
        Entry {
            at: 1_763_424_000,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Registered {
                person: "ada".to_owned(),
                key: "sk-ssh-ed25519@openssh.com AAAA".to_owned(),
                owner: true,
            },
        }
    }

    fn proposal() -> Entry {
        attached(None)
    }

    fn attached(attach: Option<Attach>) -> Entry {
        Entry {
            at: 1_763_424_100,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(Proposal::new(
                    Kind::Invariant,
                    "refund-within-payment",
                    "A refund never exceeds what the order was paid.",
                    vec!["Given an order paid 40.00, a refund of 45.00 is refused.".to_owned()],
                    None,
                    None,
                    None,
                )),
                imported: None,
                attach,
                correlation: None,
            },
        }
    }

    fn imported_proposal() -> Entry {
        let mut entry = proposal();
        if let Act::Proposed { imported, .. } = &mut entry.act {
            *imported = Some(Box::new(Imported {
                repository: "shop".to_owned(),
                from: "0003-amounts-in-cents.md".to_owned(),
                form: Form::Madr,
                legacy: Some("0003".to_owned()),
                status: Some("accepted".to_owned()),
                date: Some("2026-01-04".to_owned()),
                deciders: vec!["ada".to_owned(), "bo".to_owned()],
                section: None,
                drafted: true,
            }));
        }
        entry
    }

    fn keys(signed: &str) -> Vec<String> {
        // The keys of the object in the order the text writes them.
        let mut keys = Vec::new();
        let mut depth = 0;
        let mut chars = signed.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            match c {
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                '"' => {
                    let start = at + 1;
                    let mut end = start;
                    for (i, c) in chars.by_ref() {
                        if c == '"' {
                            end = i;
                            break;
                        }
                    }
                    if depth == 1 && chars.peek().map(|(_, c)| *c) == Some(':') {
                        keys.push(signed[start..end].to_owned());
                    }
                }
                _ => {}
            }
        }
        keys
    }

    #[test]
    fn an_entrys_hash_chains_the_one_before() {
        let first = registration().signed_part();
        let second = proposal().signed_part();
        let first_hash = hash(GENESIS, &first, Some("SIGNATURE"));
        let second_hash = hash(&first_hash, &second, None);
        assert_eq!(
            second_hash,
            crate::sha256_hex(format!("{first_hash}\n{second}\n").as_bytes())
        );
        assert_eq!(
            first_hash,
            crate::sha256_hex(format!("{GENESIS}\n{first}\nSIGNATURE").as_bytes())
        );
        let other_prev = hash(GENESIS, &first, Some("ANOTHER"));
        assert_ne!(hash(&other_prev, &second, None), second_hash);
    }

    #[test]
    fn the_first_entry_chains_the_hash_of_nothing() {
        assert_eq!(GENESIS, crate::sha256_hex(b""));
    }

    #[test]
    fn the_signed_part_holds_no_number_chain_or_signature() {
        let registered = registration().signed_part();
        assert_eq!(
            keys(&registered),
            ["format", "act", "at", "rules", "actor", "person", "key", "owner"]
        );
        let proposed = proposal().signed_part();
        assert_eq!(
            keys(&proposed),
            ["format", "act", "at", "rules", "actor", "claim"]
        );
        for signed in [&registered, &proposed] {
            for absent in ["seq", "number", "prev", "hash", "signature"] {
                assert!(!keys(signed).iter().any(|key| key == absent), "{signed}");
            }
            assert!(signed.starts_with(r#"{"format":"boom-entry/1","act":"#));
        }
        assert_eq!(Entry::parse(&registered), Ok(registration()));
        assert_eq!(Entry::parse(&proposed), Ok(proposal()));
    }

    #[test]
    fn an_entry_of_rule_set_0_names_no_rule_set() {
        let mut old = proposal();
        old.rules = 0;
        let signed = old.signed_part();
        assert_eq!(keys(&signed), ["format", "act", "at", "actor", "claim"]);
        assert_eq!(Entry::parse(&signed), Ok(old.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
        let now = proposal().signed_part();
        assert!(
            now.contains(&format!(r#""rules":{},"actor""#, crate::judge::RULES)),
            "{now}"
        );
        assert_eq!(Entry::parse(&now).unwrap().rules, crate::judge::RULES);
    }

    #[test]
    fn an_attachment_follows_the_claim_and_reads_past_its_paths() {
        let attach = Attach {
            repositories: vec!["ledger".to_owned(), "shop".to_owned()],
            contexts: Vec::new(),
        };
        let entry = attached(Some(attach));
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "claim", "attach"]
        );
        assert!(
            signed.ends_with(r#","attach":{"repositories":["ledger","shop"]}}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        let unknown = signed.replace(r#"{"repositories":"#, r#"{"paths":[],"repositories":"#);
        assert_ne!(unknown, signed);
        assert_eq!(Entry::parse(&unknown), Ok(entry));
    }

    #[test]
    fn a_binding_to_a_context_follows_the_repositories() {
        let both = attached(Some(Attach {
            repositories: vec!["flume".to_owned()],
            contexts: vec!["sluice-overview@aaaaaaaaaaaa".to_owned()],
        }));
        let signed = both.signed_part();
        assert!(
            signed.ends_with(
                r#","attach":{"repositories":["flume"],"contexts":["sluice-overview@aaaaaaaaaaaa"]}}"#
            ),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(both));
        let only = attached(Some(Attach {
            repositories: Vec::new(),
            contexts: vec!["sluice-overview@aaaaaaaaaaaa".to_owned()],
        }));
        let signed = only.signed_part();
        assert!(
            signed.ends_with(r#","attach":{"contexts":["sluice-overview@aaaaaaaaaaaa"]}}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(only));
    }

    #[test]
    fn a_proposal_with_no_attachment_is_written_as_before() {
        // As before rule sets: an entry of rule set 0.
        let mut entry = proposal();
        entry.rules = 0;
        let Act::Proposed { claim, .. } = &entry.act else {
            unreachable!("a proposal");
        };
        let before = format!(
            r#"{{"format":"boom-entry/1","act":"proposed","at":1763424100,"actor":{{"agent":{{"provenance":"run-1"}}}},"claim":{}}}"#,
            serde_json::to_string(claim).unwrap()
        );
        assert_eq!(entry.signed_part().as_bytes(), before.as_bytes());
        assert!(!entry.signed_part().contains("attach"));
        assert_eq!(Entry::parse(&before), Ok(entry));
    }

    fn named(names: &[&str]) -> Vec<Named> {
        names
            .iter()
            .map(|name| Named {
                name: (*name).to_owned(),
                version: "aaaaaaaaaaaa".to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_reject_of_one_version_keeps_its_form() {
        let one = Entry {
            at: 1_763_424_200,
            rules: 1,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Rejected {
                versions: named(&["a"]),
                reason: "stray".to_owned(),
                round: None,
            },
        };
        let signed = one.signed_part();
        assert_eq!(
            signed,
            r#"{"format":"boom-entry/1","act":"rejected","at":1763424200,"rules":1,"actor":{"person":"ada"},"name":"a","version":"aaaaaaaaaaaa","reason":"stray"}"#
        );
        assert_eq!(Entry::parse(&signed), Ok(one));
    }

    #[test]
    fn a_reject_of_several_names_them_in_versions() {
        let several = Entry {
            at: 1_763_424_200,
            rules: 1,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Rejected {
                versions: named(&["a", "b"]),
                reason: "stray".to_owned(),
                round: None,
            },
        };
        let signed = several.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "versions", "reason"]
        );
        assert_eq!(Entry::parse(&signed), Ok(several));
        let one_in_versions = r#"{"format":"boom-entry/1","act":"rejected","at":1,"actor":{"person":"ada"},"versions":[{"name":"a","version":"aaaaaaaaaaaa"}],"reason":"stray"}"#;
        let refused = Entry::parse(one_in_versions).unwrap_err();
        assert!(refused.contains("by `name` and `version`"), "{refused}");
    }

    fn rejected(round: Option<Round>, reason: &str) -> Entry {
        Entry {
            at: 1_763_424_200,
            rules: crate::judge::ROUNDS,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Rejected {
                versions: named(&["a"]),
                reason: reason.to_owned(),
                round,
            },
        }
    }

    #[test]
    fn a_send_back_a_drop_and_a_reject_that_says_neither_read_back() {
        let send_back = rejected(
            Some(Round::SendBack {
                notes: vec!["1a2b3c4d5e6f".to_owned(), "0f0f0f0f0f0f".to_owned()],
            }),
            "",
        );
        let signed = send_back.signed_part();
        assert_eq!(
            signed,
            r#"{"format":"boom-entry/1","act":"rejected","at":1763424200,"rules":4,"actor":{"person":"ada"},"name":"a","version":"aaaaaaaaaaaa","reason":"","round":"send_back","notes":["1a2b3c4d5e6f","0f0f0f0f0f0f"]}"#
        );
        assert_eq!(Entry::parse(&signed), Ok(send_back));

        let drop = rejected(Some(Round::Drop), "Not now.");
        let signed = drop.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "name", "version", "reason", "round"]
        );
        assert_eq!(Entry::parse(&signed), Ok(drop));

        let neither = rejected(None, "stray");
        let signed = neither.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "name", "version", "reason"]
        );
        assert_eq!(Entry::parse(&signed), Ok(neither));
    }

    #[test]
    fn a_reject_names_notes_only_where_it_sends_back() {
        for written in [
            r#"{"format":"boom-entry/1","act":"rejected","at":1,"rules":4,"actor":{"person":"ada"},"name":"a","version":"aaaaaaaaaaaa","reason":"","round":"drop","notes":["1a2b3c4d5e6f"]}"#,
            r#"{"format":"boom-entry/1","act":"rejected","at":1,"rules":4,"actor":{"person":"ada"},"name":"a","version":"aaaaaaaaaaaa","reason":"stray","notes":["1a2b3c4d5e6f"]}"#,
        ] {
            let refused = Entry::parse(written).unwrap_err();
            assert!(
                refused.contains("notes only where its round is send_back"),
                "{refused}"
            );
        }
        let later = r#"{"format":"boom-entry/1","act":"rejected","at":1,"rules":4,"actor":{"person":"ada"},"name":"a","version":"aaaaaaaaaaaa","reason":"","round":"later"}"#;
        let refused = Entry::parse(later).unwrap_err();
        assert!(refused.contains("unknown variant `later`"), "{refused}");
    }

    #[test]
    fn a_withdrawal_names_its_versions_and_its_reason() {
        let withdrawn = Entry {
            at: 1_763_424_300,
            rules: 1,
            read: None,
            actor: Actor::Agent {
                provenance: "run-2".to_owned(),
            },
            act: Act::Withdrawn {
                versions: named(&["a"]),
                reason: "a duplicate".to_owned(),
            },
        };
        let signed = withdrawn.signed_part();
        assert_eq!(
            signed,
            r#"{"format":"boom-entry/1","act":"withdrawn","at":1763424300,"rules":1,"actor":{"agent":{"provenance":"run-2"}},"versions":[{"name":"a","version":"aaaaaaaaaaaa"}],"reason":"a duplicate"}"#
        );
        assert_eq!(Entry::parse(&signed), Ok(withdrawn));
    }

    #[test]
    fn a_deprecation_names_its_versions_and_its_reason() {
        let deprecated = Entry {
            at: 1_763_424_300,
            rules: crate::judge::DEPRECATIONS,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Deprecated {
                versions: named(&["a", "b"]),
                reason: "Nobody works by them any more.".to_owned(),
            },
        };
        let signed = deprecated.signed_part();
        assert!(
            signed.starts_with(
                r#"{"format":"boom-entry/1","act":"deprecated","at":1763424300,"rules":16,"actor":{"person":"ada"},"versions":[{"name":"a","#
            ),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed).as_ref(), Ok(&deprecated));
        let event = Event::of(&signed, None, &[]);
        assert_eq!(event.name, "v8.Deprecated");
        assert_eq!(event.check(&deprecated), Ok(()));
        assert_eq!(definition_of(&event.name), Some("deprecated_entry"));
        assert!(fields_not_known(&event.name, &signed).is_empty());
    }

    fn noted(selected: Option<Selected>) -> Entry {
        Entry {
            at: 1_763_424_400,
            rules: 5,
            read: None,
            actor: Actor::Person("chuck".to_owned()),
            act: Act::Noted {
                name: "status-read-from-events".to_owned(),
                version: "aaaaaaaaaaaa".to_owned(),
                paragraph: 0,
                fingerprint: "bbbbbbbbbbbb".to_owned(),
                words: "Which status?".to_owned(),
                selected,
            },
        }
    }

    #[test]
    fn a_note_with_selected_words_reads_past_their_place_and_one_with_none() {
        let on_words = noted(Some(Selected {
            words: "status".to_owned(),
            before: "A record never holds its ".to_owned(),
            after: ".".to_owned(),
        }));
        let signed = on_words.signed_part();
        assert!(
            signed.ends_with(r#""words":"Which status?","selected":{"words":"status","before":"A record never holds its ","after":"."}}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(on_words.clone()));
        let more = signed.replace(r#""after":"."}"#, r#""after":".","at":3}"#);
        assert_ne!(more, signed);
        assert_eq!(Entry::parse(&more), Ok(on_words));

        let whole = noted(None);
        let signed = whole.signed_part();
        assert!(!signed.contains("selected"), "{signed}");
        assert_eq!(Entry::parse(&signed), Ok(whole));
    }

    fn sent() -> Entry {
        Entry {
            at: 1_763_424_500,
            rules: 6,
            read: None,
            actor: Actor::Person("chuck".to_owned()),
            act: Act::Sent {
                notes: vec!["1a2b3c4d5e6f".to_owned(), "0f0f0f0f0f0f".to_owned()],
            },
        }
    }

    #[test]
    fn a_send_of_two_notes_reads_back_from_its_signed_part() {
        let send = sent();
        let signed = send.signed_part();
        assert_eq!(
            signed,
            r#"{"format":"boom-entry/1","act":"sent","at":1763424500,"rules":6,"actor":{"person":"chuck"},"notes":["1a2b3c4d5e6f","0f0f0f0f0f0f"]}"#
        );
        assert_eq!(Entry::parse(&signed), Ok(send.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
        assert_eq!(send.act.name(), "sent");
        assert!(send.act.targets().is_empty());
        assert!(send.act.links().is_empty());
    }

    #[test]
    fn a_send_with_a_reason_reads_as_the_send() {
        let signed = sent()
            .signed_part()
            .replace(r#""notes":"#, r#""reason":"done reading","notes":"#);
        assert!(signed.contains("done reading"), "{signed}");
        assert_eq!(Entry::parse(&signed), Ok(sent()));
    }

    /// Ada's add of bo's passkey's key, or its removal, signed after she
    /// read entry 3.
    fn key_act(added: bool) -> Entry {
        let person = "bo".to_owned();
        let key = "sk-ecdsa-sha2-nistp256@openssh.com AAAA".to_owned();
        Entry {
            at: 1_763_424_600,
            rules: crate::judge::RULES,
            read: Some(Read {
                read_up_to: ReadUpTo {
                    number: 3,
                    head: GENESIS.to_owned(),
                },
                signers_last_act: Some(GENESIS.to_owned()),
            }),
            actor: Actor::Person("ada".to_owned()),
            act: if added {
                Act::KeyAdded { person, key }
            } else {
                Act::KeyRemoved { person, key }
            },
        }
    }

    #[test]
    fn a_keys_add_and_its_removal_read_back_from_their_signed_part() {
        for (added, name, event) in [
            (true, "key_added", "v2.KeyAdded"),
            (false, "key_removed", "v2.KeyRemoved"),
        ] {
            let entry = key_act(added);
            let signed = entry.signed_part();
            assert_eq!(
                keys(&signed),
                [
                    "format",
                    "act",
                    "at",
                    "rules",
                    "actor",
                    "read_up_to",
                    "signers_last_act",
                    "person",
                    "key"
                ],
                "{signed}"
            );
            assert!(
                signed.starts_with(&format!(r#"{{"format":"boom-entry/1","act":"{name}","#)),
                "{signed}"
            );
            assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
            assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
            assert_eq!(entry.act.name(), name);
            assert_eq!(event_name(name), event);
            assert!(entry.act.targets().is_empty());
            assert!(entry.act.links().is_empty());
        }
    }

    /// The judge holds each event to the files of each version that the
    /// Rust that weir writes holds, and to no other version
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn the_judges_versions_are_the_generated_versions() {
        let numbers: Vec<u32> = SCHEMAS.iter().map(|version| version.number).collect();
        assert_eq!(numbers, crate::events::VERSIONS);
        let mut keys: Vec<String> = SCHEMAS
            .iter()
            .flat_map(|version| {
                let number = version.number;
                let files = version.files.iter();
                files.map(move |(name, _)| format!("v{number}.{name}"))
            })
            .collect();
        keys.sort_unstable();
        let mut names = crate::events::NAMES.to_vec();
        names.sort_unstable();
        assert_eq!(keys, names);
    }

    /// Each event of the Rust that weir writes has one class, and the
    /// events that stop the tables are these four, so an event that a
    /// later set adds fails here until someone decides its reading
    /// (a-reader-names-each-event-by-its-stores-generated-definition,
    /// a-gate-check-fails-what-it-cannot-read).
    #[test]
    fn the_events_that_stop_the_tables() {
        let of = |class: Class| -> Vec<&str> {
            crate::events::NAMES
                .iter()
                .copied()
                .filter(|name| class_of(name) == class)
                .collect()
        };
        assert_eq!(
            of(Class::Stop),
            [
                crate::events::v3::Recorded::NAME,
                v6::IntentAnswered::NAME,
                v7::RepositorySet::NAME,
                v8::RepositorySet::NAME,
            ]
        );
        assert!(of(Class::Skip).is_empty());
        let mut read = EVENT_NAMES.to_vec();
        read.sort_unstable();
        let mut classed = of(Class::Read);
        classed.sort_unstable();
        assert_eq!(classed, read);
    }

    #[test]
    fn an_event_that_a_set_marks_skippable() {
        let class = |name| class_among(name, &["v1.Proposed", "v1.Sent"], &["v9.Seen", "v1.Sent"]);
        assert_eq!(class("v9.Seen"), Class::Skip);
        assert_eq!(class("v1.Proposed"), Class::Read);
        // The judge reads an event that it can, whatever its mark.
        assert_eq!(class("v1.Sent"), Class::Read);
        assert_eq!(class("v9.Other"), Class::Stop);
    }

    #[test]
    fn an_event_that_the_pinned_set_lacks() {
        assert_eq!(class_of("v99.Example"), Class::Stop);
        assert_eq!(permission_of("v99.Example"), None);
        assert!(may_commit("v99.Example", "{}")
            .unwrap_err()
            .contains("v99.Example"));
    }

    /// The rule set of a signed part, where it is later than the judge's:
    /// a whole number alone names one, whatever else the part holds.
    #[test]
    fn a_later_rule_set() {
        for (signed, later) in [
            (r#"{"rules":12}"#, Some(12)),
            (r#"{"rules":5000000000}"#, Some(5_000_000_000)),
            (
                r#"{"format":"boom-entry/1","act":"unheard_of","rules":12,"more":{}}"#,
                Some(12),
            ),
            (r#"{"rules":10}"#, None),
            (r#"{"rules":0}"#, None),
            (r#"{"rules":null}"#, None),
            (r#"{"rules":-12}"#, None),
            (r#"{"rules":"12"}"#, None),
            (r#"{"claim":{"rules":12}}"#, None),
            ("{}", None),
            ("rules 12", None),
        ] {
            assert_eq!(later_rule_set(signed, 11), later, "{signed}");
        }
    }

    /// boom commits no entry of a rule set later than its own, which would
    /// stop its own tables.
    #[test]
    fn an_entry_of_a_later_rule_set_that_boom_does_not_commit() {
        let of = |rules: u32| format!(r#"{{"rules":{rules}}}"#);
        assert_eq!(may_commit("v1.Proposed", &of(crate::judge::RULES)), Ok(()));
        let later = crate::judge::RULES + 1;
        let why = may_commit("v1.Proposed", &of(later)).unwrap_err();
        assert!(why.contains(&format!("rule set {later}")), "{why}");
    }

    /// boom commits each event that it reads and a host reports, and no
    /// other of the set.
    #[test]
    fn the_events_that_boom_commits() {
        for name in crate::events::NAMES {
            let members = [v2::Accepted::NAME, v2::Rejected::NAME].contains(name);
            assert_eq!(
                permission_of(name),
                Some(if members {
                    "boomdrive.record.accept"
                } else {
                    HOST_REPORT
                }),
                "{name}"
            );
            match may_commit(name, "{}") {
                Ok(()) => assert!(!members && class_of(name) == Class::Read, "{name}"),
                Err(why) => {
                    assert!(members || class_of(name) == Class::Stop, "{name}");
                    assert!(why.contains(name), "{why}");
                    assert_eq!(why.contains("boomdrive.record.accept"), members, "{why}");
                }
            }
        }
    }

    /// Each act's events: boom writes an accept and a reject as version
    /// 1, the cloud writes a member's as version 2, and an entry of
    /// either counts as its act, while an event of another act's name
    /// counts for nothing.
    #[test]
    fn each_acts_event_is_one_of_its_events() {
        assert_eq!(EVENT_NAMES.len(), 24);
        for (act, written, events, definition) in [
            (
                "accepted",
                "v1.Accepted",
                &["v1.Accepted", "v2.Accepted"][..],
                "accepted_entry",
            ),
            (
                "rejected",
                "v1.Rejected",
                &["v1.Rejected", "v2.Rejected"],
                "rejected_entry",
            ),
            (
                "proposed",
                "v1.Proposed",
                &["v1.Proposed", "v5.Proposed", "v7.Proposed", "v8.Proposed"],
                "proposed_entry",
            ),
        ] {
            assert_eq!(event_name(act), written);
            assert_eq!(events_of(act), events);
            for event in events {
                assert!(EVENT_NAMES.contains(event), "{event}");
                assert_eq!(definition_of(event), Some(definition));
            }
        }
        for act in [
            "registered",
            "key_added",
            "deprecated",
            "noted",
            "sent",
            "intent_proposed",
            "intent_answered",
            "intent_marked_done",
            "intent_reopened",
            "intent_canceled",
        ] {
            assert_eq!(events_of(act), [event_name(act)]);
        }
        assert_eq!(events_of("sluice.landed"), ["v1.Appended"]);

        let accept = Entry {
            at: 1_763_424_200,
            rules: 1,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Accepted {
                versions: named(&["a"]),
            },
        };
        let event = Event::of(&accept.signed_part(), None, &[]);
        assert_eq!(event.name, "v1.Accepted");
        for name in ["v1.Accepted", "v2.Accepted"] {
            let event = Event {
                name: name.to_owned(),
                ..event.clone()
            };
            assert_eq!(event.check(&accept), Ok(()), "{name}");
        }
        for name in ["v1.Rejected", "v2.Rejected", "v2.KeyAdded"] {
            let event = Event {
                name: name.to_owned(),
                ..event.clone()
            };
            let refused = event.check(&accept).unwrap_err();
            assert_eq!(
                refused,
                format!("its event's name, {name}, is not its act's: the act accepted is the event v1.Accepted or v2.Accepted")
            );
        }
    }

    #[test]
    fn a_keys_removal_with_a_reason_reads_as_the_removal() {
        let signed = key_act(false)
            .signed_part()
            .replace(r#""person":"bo""#, r#""reason":"lost","person":"bo""#);
        assert!(signed.contains("lost"), "{signed}");
        assert_eq!(Entry::parse(&signed), Ok(key_act(false)));
    }

    /// Each entry reads as it does without the fields that the judge does
    /// not know, beside an enum's one key and within it too; and an actor
    /// that names neither, both or a null one is refused whatever else it
    /// holds (a-reader-ignores-properties-its-pinned-set-lacks).
    #[test]
    fn an_entry_reads_past_a_field_that_it_does_not_know() {
        let accept = Entry {
            act: Act::accepted("a", "aaaaaaaaaaaa"),
            ..registration()
        };
        let answer = on_an_intent(
            true,
            Act::IntentAnswered {
                name: "a".to_owned(),
                version: "aaaaaaaaaaaa".to_owned(),
                answer: IntentAnswer::Accept,
                starts: None,
                into: Vec::new(),
            },
        );
        let coming_from = |origin: crate::claim::Origin| {
            let mut entry = proposal();
            if let Act::Proposed { claim, .. } = &mut entry.act {
                claim.origin = vec![origin];
            }
            entry
        };
        let file = coming_from(crate::claim::Origin::File {
            name: "mockup.svg".to_owned(),
            fingerprint: "c".repeat(64),
        });
        let git = coming_from(crate::claim::Origin::Git {
            repository: "boom".to_owned(),
            commit: "c".repeat(40),
            path: "design.md".to_owned(),
        });
        let elaboration = coming_from(crate::claim::Origin::Elaboration {
            repository: "boom".to_owned(),
            name: "contexts".to_owned(),
        });
        for (what, entry, from, to) in [
            (
                "an accept",
                &accept,
                r#""name":"a""#,
                r#""seen_on":"a page","name":"a""#,
            ),
            (
                "an answer to an intent",
                &answer,
                r#""answer":"accept""#,
                r#""answer":"accept","seen_on":{"page":1}"#,
            ),
            (
                "an actor with a second key",
                &accept,
                r#"{"person":"ada"}"#,
                r#"{"device":"a phone","person":"ada"}"#,
            ),
            (
                "an actor's agent",
                &proposal(),
                r#"{"provenance":"run-1"}"#,
                r#"{"provenance":"run-1","model":null}"#,
            ),
            (
                "a file with a second key",
                &file,
                r#"{"file":{"#,
                r#"{"seen":1,"file":{"#,
            ),
            (
                "a file with an inner field",
                &file,
                r#"{"file":{"#,
                r#"{"file":{"size":3,"#,
            ),
            (
                "a commit with a second key",
                &git,
                r#"{"git":{"#,
                r#"{"seen":1,"git":{"#,
            ),
            (
                "a commit with an inner field",
                &git,
                r#"{"git":{"#,
                r#"{"git":{"line":3,"#,
            ),
            (
                "an elaboration with a second key",
                &elaboration,
                r#"{"elaboration":{"#,
                r#"{"seen":1,"elaboration":{"#,
            ),
            (
                "an elaboration with an inner field",
                &elaboration,
                r#"{"elaboration":{"#,
                r#"{"elaboration":{"round":3,"#,
            ),
        ] {
            let signed = entry.signed_part();
            let more = signed.replace(from, to);
            assert_ne!(more, signed, "{what}");
            assert_eq!(Entry::parse(&more).as_ref(), Ok(entry), "{what}: {more}");
        }
        for (actor, why) in [
            (r#"{"device":"a phone"}"#, "names neither"),
            (
                r#"{"person":"ada","agent":{"provenance":"run-1"}}"#,
                "names both",
            ),
            (r#"{"person":null}"#, "invalid type: null"),
            (
                r#"{"person":null,"agent":{"provenance":"run-1"}}"#,
                "invalid type: null",
            ),
            (r#"["ada"]"#, "invalid type: sequence"),
        ] {
            let signed = accept.signed_part().replace(r#"{"person":"ada"}"#, actor);
            let refused = Entry::parse(&signed).unwrap_err();
            assert!(refused.contains(why), "{actor}: {refused}");
        }
    }

    /// The places of the fields that a definition lacks, and none for a
    /// field that another tool's content holds, for a signed part with
    /// another fault, or for one that boom writes.
    #[test]
    fn the_fields_that_an_entrys_definition_lacks() {
        let withdrawn = Entry {
            act: Act::Withdrawn {
                versions: named(&["a"]),
                reason: "a duplicate".to_owned(),
            },
            ..proposal()
        };
        let signed = withdrawn.signed_part();
        let at_root = signed.replacen('{', r#"{"colour":"blue","#, 1);
        assert_eq!(fields_not_known("v1.Withdrawn", &at_root), ["/colour"]);
        let in_a_version = signed.replace(r#"[{"#, r#"[{"colour":"blue","#);
        assert_eq!(
            fields_not_known("v1.Withdrawn", &in_a_version),
            ["/versions/0/colour"]
        );
        let lacking = signed.replace(r#","reason":"a duplicate""#, "");
        assert_ne!(lacking, signed);
        assert!(held_to_definition("v1.Withdrawn", &lacking).is_err());
        assert!(fields_not_known("v1.Withdrawn", &lacking).is_empty());
        assert!(fields_not_known("v1.Withdrawn", "no JSON").is_empty());

        let person = |act: Act| Entry {
            act,
            ..registration()
        };
        for entry in [
            landing(r#"{"revision":"abc","colour":{"of":["a bird"]}}"#),
            registration(),
            proposal(),
            imported_proposal(),
            attached(Some(Attach {
                repositories: vec!["shop".to_owned()],
                contexts: vec!["sluice-overview@aaaaaaaaaaaa".to_owned()],
            })),
            person(Act::accepted("a", "aaaaaaaaaaaa")),
            person(Act::Accepted {
                versions: named(&["a", "b"]),
            }),
            rejected(None, "stray"),
            rejected(Some(Round::Drop), ""),
            rejected(
                Some(Round::SendBack {
                    notes: vec!["1a2b3c4d5e6f".to_owned()],
                }),
                "",
            ),
            withdrawn,
            noted(None),
            noted(Some(Selected {
                words: "status".to_owned(),
                before: String::new(),
                after: ".".to_owned(),
            })),
            sent(),
            key_act(true),
            key_act(false),
            person(Act::Approved {
                plan: "9".repeat(64),
                links: vec!["a".repeat(64)],
                outputs: vec![format!("git:boom@{}:design/narrative.md", "c".repeat(40))],
                covers: vec!["status-read-from-events@97d0559deafa".to_owned()],
            }),
            Entry {
                act: Act::Recorded {
                    change: Box::new(change()),
                    origin: Some(format!("git:boom@{}:openspec", "c".repeat(40))),
                },
                ..proposal()
            },
        ] {
            let signed = entry.signed_part();
            for event in events_of(entry.act.name()) {
                let none: [&str; 0] = [];
                assert_eq!(fields_not_known(event, &signed), none, "{event}: {signed}");
            }
        }
    }

    #[test]
    fn an_imported_proposal_keeps_its_origin() {
        let entry = imported_proposal();
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "claim", "imported"]
        );
        assert!(
            signed.contains(r#""imported":{"repository":"shop","from":"0003-amounts-in-cents.md","form":"madr","legacy":"0003","status":"accepted","date":"2026-01-04","deciders":["ada","bo"],"section":null,"drafted":true}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
        let Act::Proposed {
            claim,
            imported: Some(imported),
            ..
        } = &entry.act
        else {
            panic!("an imported proposal");
        };
        assert_eq!(
            imported.source(),
            ("shop", "0003-amounts-in-cents.md", Some("0003"))
        );
        let Act::Proposed { claim: plain, .. } = &proposal().act else {
            panic!("a proposal");
        };
        assert_eq!(claim.version, plain.version);
    }

    #[test]
    fn an_imported_proposal_is_attached_after_imported() {
        let mut entry = imported_proposal();
        if let Act::Proposed { attach, .. } = &mut entry.act {
            *attach = Some(Attach {
                repositories: vec!["shop".to_owned()],
                contexts: Vec::new(),
            });
        }
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "claim", "imported", "attach"]
        );
        assert!(
            signed.ends_with(r#","attach":{"repositories":["shop"]}}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
    }

    fn landing(content: &str) -> Entry {
        Entry {
            at: 1_763_424_200,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "sluice host deneb".to_owned(),
            },
            act: Act::Other {
                act: "sluice.landed".to_owned(),
                links: vec!["a".repeat(64)],
                content: content.to_owned(),
            },
        }
    }

    #[test]
    fn another_tools_entry_holds_its_links_and_its_content_as_written() {
        let entry = landing(r#"{"revision": "abc", "a": 1}"#);
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "links", "content"]
        );
        assert!(
            signed.ends_with(r#""content":{"revision": "abc", "a": 1}}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
        assert_eq!(entry.act.name(), "sluice.landed");
        assert_eq!(entry.act.links(), ["a".repeat(64)]);
        assert!(entry.act.targets().is_empty());
    }

    #[test]
    fn an_approval_holds_its_plan_links_outputs_and_covers_in_order() {
        let entry = Entry {
            at: 1_763_424_300,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Person("ada".to_owned()),
            act: Act::Approved {
                plan: "9".repeat(64),
                links: vec!["a".repeat(64)],
                outputs: vec![format!("git:boom@{}:design/narrative.md", "c".repeat(40))],
                covers: vec!["status-read-from-events@97d0559deafa".to_owned()],
            },
        };
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "plan", "links", "outputs", "covers"]
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        assert_eq!(entry.act.name(), "approved");
        assert_eq!(entry.act.links(), ["a".repeat(64)]);
    }

    fn change() -> Change {
        let mut change = Change {
            repository: "boom".to_owned(),
            name: "contexts-own-paths".to_owned(),
            version: String::new(),
            base: None,
            approval: "a".repeat(64),
            unit: "contexts".to_owned(),
            bolt: "b-12".to_owned(),
            covers: vec!["status-read-from-events@97d0559deafa".to_owned()],
            files: vec![ChangeFile {
                path: "proposal.md".to_owned(),
                sha256: "b".repeat(64),
            }],
        };
        change.version = change.fingerprint();
        change
    }

    #[test]
    fn a_recorded_version_links_its_approval_and_keeps_its_origin_out() {
        let entry = Entry {
            at: 1_763_424_400,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Recorded {
                change: Box::new(change()),
                origin: Some(format!(
                    "git:boom@{}:openspec/changes/contexts-own-paths",
                    "c".repeat(40)
                )),
            },
        };
        let signed = entry.signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "change", "origin"]
        );
        assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
        assert_eq!(entry.act.links(), ["a".repeat(64)]);
        let mut moved = change();
        moved.unit = "other".to_owned();
        assert_ne!(moved.fingerprint(), change().version);
        assert_eq!(change().fingerprint(), change().version);
        assert_eq!(change().version.len(), 12);
    }

    #[test]
    fn the_act_hash_is_the_sha256_of_the_signed_part() {
        let signed = landing("{}").signed_part();
        assert_eq!(act_hash(&signed), crate::sha256_hex(signed.as_bytes()));
        assert_eq!(act_hash(&signed).len(), 64);
        let chained = hash(GENESIS, &signed, None);
        assert_ne!(act_hash(&signed), chained);
        assert_eq!(act_hash(&signed), act_hash(&landing("{}").signed_part()));
        assert!(proposal().act.links().is_empty());
    }

    #[test]
    fn a_proposal_with_nothing_imported_writes_no_imported_field() {
        let signed = proposal().signed_part();
        assert_eq!(
            keys(&signed),
            ["format", "act", "at", "rules", "actor", "claim"]
        );
        assert!(!signed.contains("imported"), "{signed}");
        assert_eq!(Entry::parse(&signed), Ok(proposal()));
    }

    /// An act on an intent by `actor`, of rule set 10, a person's naming
    /// how far they had read.
    fn on_an_intent(person: bool, act: Act) -> Entry {
        Entry {
            at: 1_763_424_600,
            rules: 10,
            read: person.then(|| Read {
                read_up_to: ReadUpTo {
                    number: 4,
                    head: "ab".repeat(32),
                },
                signers_last_act: None,
            }),
            actor: if person {
                Actor::Person("ada".to_owned())
            } else {
                Actor::Agent {
                    provenance: "run-1".to_owned(),
                }
            },
            act,
        }
    }

    /// Each act on an intent writes its signed part in the order of its
    /// event's entry, holds to the definition of that entry, is its act's
    /// event, of version 7 for an answer and of version 6 for each other
    /// act, and reads back as it was; a split holds its two intents in
    /// `into`, each naming the version it was split from, and an accept
    /// names no `into`.
    #[test]
    fn each_act_on_an_intent_reads_back_from_its_signed_part() {
        let first = crate::intent::version(
            "checkout-in-under-a-minute",
            None,
            "Users complete checkout in under a minute.",
            Some("c".repeat(64)),
            None,
        );
        let from = Named {
            name: first.name.clone(),
            version: first.version.clone(),
        };
        let into = vec![
            crate::intent::version(
                "card-checkout-in-under-a-minute",
                None,
                "A card payment completes checkout in under a minute.",
                None,
                Some(from.clone()),
            ),
            crate::intent::version(
                "wallet-checkout-in-under-a-minute",
                None,
                "A wallet payment completes checkout in under a minute.",
                None,
                Some(from.clone()),
            ),
        ];
        let named = || (first.name.clone(), first.version.clone());
        let entries = [
            (
                on_an_intent(
                    false,
                    Act::IntentProposed {
                        intent: Box::new(first.clone()),
                    },
                ),
                "v6.IntentProposed",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentAnswered {
                        name: named().0,
                        version: named().1,
                        answer: IntentAnswer::Accept,
                        starts: None,
                        into: Vec::new(),
                    },
                ),
                "v7.IntentAnswered",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentAnswered {
                        name: named().0,
                        version: named().1,
                        answer: IntentAnswer::Split,
                        starts: None,
                        into: into.clone(),
                    },
                ),
                "v7.IntentAnswered",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentMarkedDone {
                        name: named().0,
                        version: named().1,
                    },
                ),
                "v6.IntentMarkedDone",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentReopened {
                        name: named().0,
                        version: named().1,
                    },
                ),
                "v6.IntentReopened",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentCanceled {
                        name: named().0,
                        version: named().1,
                    },
                ),
                "v6.IntentCanceled",
            ),
            (
                on_an_intent(
                    true,
                    Act::IntentAnswered {
                        name: named().0,
                        version: named().1,
                        answer: IntentAnswer::Accept,
                        starts: Some("9a".repeat(32)),
                        into: Vec::new(),
                    },
                ),
                "v7.IntentAnswered",
            ),
        ];
        for (entry, event) in &entries {
            let signed = entry.signed_part();
            assert_eq!(Entry::parse(&signed).as_ref(), Ok(entry), "{signed}");
            assert_eq!(event_name(entry.act.name()), *event);
            assert_eq!(Event::of(&signed, None, &[]).name, *event);
            assert_eq!(held_to_definition(event, &signed), Ok(()), "{signed}");
            assert!(fields_not_known(event, &signed).is_empty(), "{signed}");
            assert_eq!(
                entry.act.intent_target(),
                Some((first.name.as_str(), first.version.as_str()))
            );
            assert!(entry.act.targets().is_empty());
        }
        assert_eq!(
            entries[0].0.signed_part(),
            format!(
                r#"{{"format":"boom-entry/1","act":"intent_proposed","at":1763424600,"rules":10,"actor":{{"agent":{{"provenance":"run-1"}}}},"intent":{{"name":"checkout-in-under-a-minute","version":"{}","base":null,"subject":"Users complete checkout in under a minute.","body":"{}"}}}}"#,
                first.version,
                "c".repeat(64)
            )
        );
        assert_eq!(entries[0].0.bodies_named(), ["c".repeat(64)]);
        let accept = entries[1].0.signed_part();
        assert!(
            accept.ends_with(&format!(
                r#""signers_last_act":null,"name":"checkout-in-under-a-minute","version":"{}","answer":"accept"}}"#,
                first.version
            )),
            "{accept}"
        );
        let starting = entries[6].0.signed_part();
        assert!(
            starting.ends_with(&format!(
                r#""answer":"accept","starts":"{}"}}"#,
                "9a".repeat(32)
            )),
            "{starting}"
        );
        let split = entries[2].0.signed_part();
        assert!(
            split.ends_with(&format!(
                r#""answer":"split","into":[{{"name":"card-checkout-in-under-a-minute","version":"{}","base":null,"subject":"A card payment completes checkout in under a minute.","body":null,"split_from":{{"name":"checkout-in-under-a-minute","version":"{v}"}}}},{{"name":"wallet-checkout-in-under-a-minute","version":"{}","base":null,"subject":"A wallet payment completes checkout in under a minute.","body":null,"split_from":{{"name":"checkout-in-under-a-minute","version":"{v}"}}}}]}}"#,
                into[0].version,
                into[1].version,
                v = first.version
            )),
            "{split}"
        );
        let Act::IntentAnswered { into: read, .. } = Entry::parse(&split).unwrap().act else {
            panic!("a split reads as an answer");
        };
        assert_eq!(read, into);
        let done = entries[3].0.signed_part();
        assert!(
            done.ends_with(&format!(
                r#""name":"checkout-in-under-a-minute","version":"{}"}}"#,
                first.version
            )),
            "{done}"
        );
    }

    /// An answer reads past a `starts` that is no digest, that stands twice
    /// or that is beside another answer than an accept, as a boom that does
    /// not know the field reads past it; the check of a new entry refuses
    /// each, with no part of the value.
    #[test]
    fn an_answer_reads_past_a_starts_out_of_its_form() {
        let digest = "9a".repeat(32);
        let answered = |answer, starts| {
            on_an_intent(
                true,
                Act::IntentAnswered {
                    name: "a".to_owned(),
                    version: "aaaaaaaaaaaa".to_owned(),
                    answer,
                    starts,
                    into: Vec::new(),
                },
            )
        };
        let no_digest = "an accept names what it starts by its digest, 64 lowercase hexadecimal characters: starts is not";
        let no_accept = "only an accept names what it starts: this answer is no accept";
        let accept = IntentAnswer::Accept;
        for (answer, starts, why) in [
            (accept, format!("{:?}", digest.to_uppercase()), no_digest),
            (accept, format!("{:?}", &digest[1..]), no_digest),
            (accept, format!("{:?}", ""), no_digest),
            (accept, "7".to_owned(), no_digest),
            (accept, "null".to_owned(), no_digest),
            (accept, format!(r#"{{"digest":"{digest}"}}"#), no_digest),
            (IntentAnswer::Reject, format!("{digest:?}"), no_accept),
            (IntentAnswer::Split, format!("{digest:?}"), no_accept),
        ] {
            let entry = answered(answer, None);
            let signed = entry.signed_part();
            let more = signed.replacen('{', &format!(r#"{{"starts":{starts},"#), 1);
            assert_eq!(Entry::parse(&more), Ok(entry), "{more}");
            assert_eq!(
                crate::intent::check_new(&more),
                Err(why.to_owned()),
                "{more}"
            );
        }
        let starting = answered(accept, Some(digest.clone()));
        let signed = starting.signed_part();
        assert_eq!(crate::intent::check_new(&signed), Ok(()));
        let twice = signed.replacen('{', r#"{"starts":7,"#, 1);
        assert_eq!(Entry::parse(&twice), Ok(starting));
        for held in [
            answered(accept, None).signed_part(),
            answered(IntentAnswer::Reject, None).signed_part(),
            proposal().signed_part(),
            "no JSON".to_owned(),
        ] {
            assert_eq!(crate::intent::check_new(&held), Ok(()), "{held}");
        }
    }

    /// A version of a claim that names its intents is a `v5.Proposed`, and
    /// one that names none a `v1.Proposed`; a `v1.Proposed` whose claim
    /// names intents does not hold, and a relationship in version 5's form
    /// says which event a relationship is.
    #[test]
    fn a_version_that_names_its_intents_is_a_v5_proposed() {
        let mut named = proposal();
        named.rules = 10;
        let Act::Proposed { claim, .. } = &mut named.act else {
            panic!("a proposal");
        };
        claim.intents = vec!["orders-ship-in-a-day@0123456789ab".to_owned()];
        claim.version = claim.fingerprint(None);
        let signed = named.signed_part();
        let event = Event::of(&signed, None, &[]);
        assert_eq!(event.name, "v5.Proposed");
        assert_eq!(event.check(&named), Ok(()));
        assert_eq!(held_to_definition("v5.Proposed", &signed), Ok(()));
        assert_eq!(
            Event::of(&proposal().signed_part(), None, &[]).name,
            "v1.Proposed"
        );
        let in_version_1 = Event {
            name: "v1.Proposed".to_owned(),
            ..event
        };
        assert_eq!(
            in_version_1.check(&named),
            Err("it is a v1.Proposed whose claim names intents: a version that names its intents is a v5.Proposed".to_owned())
        );
        let relationship = signed.replace(r#""kind":"invariant""#, r#""kind":"relationship""#);
        assert_eq!(
            Entry::parse(&relationship),
            Err("a relationship is a v8.Proposed, whose claim holds `relationship`: this one holds none".to_owned())
        );
    }

    /// A relationship is a `v8.Proposed`, with its intents or none, and an
    /// event of version 1, 5 or 7 of one does not hold.
    #[test]
    fn a_relationship_is_a_v8_proposed() {
        let mut entry = attached(Some(Attach {
            repositories: vec!["shop".to_owned()],
            contexts: Vec::new(),
        }));
        let Act::Proposed { claim, .. } = &mut entry.act else {
            panic!("a proposal");
        };
        claim.kind = Kind::Relationship;
        claim.scenarios = Vec::new();
        claim.relationship = Some(
            serde_json::from_str(
                r#"{"pattern":"shared_kernel","contexts":["checkout@bbbbbbbbbbbb","core-utils@cccccccccccc"]}"#,
            )
            .unwrap(),
        );
        for intents in [
            Vec::new(),
            vec!["orders-ship-in-a-day@0123456789ab".to_owned()],
        ] {
            let mut entry = entry.clone();
            let Act::Proposed { claim, .. } = &mut entry.act else {
                panic!("a proposal");
            };
            claim.intents = intents;
            claim.version = claim.fingerprint(None);
            let signed = entry.signed_part();
            assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
            let event = Event::of(&signed, None, &[]);
            assert_eq!(event.name, "v8.Proposed");
            assert_eq!(event.check(&entry), Ok(()));
            assert_eq!(held_to_definition("v8.Proposed", &signed), Ok(()));
            for name in ["v1.Proposed", "v5.Proposed", "v7.Proposed"] {
                let other = Event {
                    name: name.to_owned(),
                    ..event.clone()
                };
                assert_eq!(
                    other.check(&entry),
                    Err(format!(
                        "it is a {name} of a relationship: a relationship is a v8.Proposed"
                    ))
                );
            }
        }
    }

    /// What version 8 holds and this boom does not is refused by its name.
    #[test]
    fn a_part_of_version_8_that_boom_does_not_read() {
        let signed = proposal().signed_part();
        let example = signed.replacen(r#""kind":"invariant""#, r#""kind":"example""#, 1);
        let why = Entry::parse(&example).unwrap_err();
        assert!(why.contains("this boom holds no example"), "{why}");
    }

    /// A proposal with a correlation id.
    fn correlated(entry: Entry, id: &str) -> Entry {
        let mut entry = entry;
        let Act::Proposed { correlation, .. } = &mut entry.act else {
            panic!("a proposal");
        };
        *correlation = Some(id.to_owned());
        entry
    }

    /// An entry with a correlation id and one with none read back byte for
    /// byte, the id last, and each part that boom does not read is refused
    /// beside an id as without one.
    #[test]
    fn a_correlation_id_reads_back() {
        let plain = proposal().signed_part();
        assert!(!plain.contains("correlation"), "{plain}");
        assert_eq!(Entry::parse(&plain).unwrap().signed_part(), plain);

        let with = correlated(
            attached(Some(Attach {
                repositories: vec!["shop".to_owned()],
                contexts: Vec::new(),
            })),
            "Refunds, round 2",
        );
        let signed = with.signed_part();
        assert_eq!(
            keys(&signed),
            [
                "format",
                "act",
                "at",
                "rules",
                "actor",
                "claim",
                "attach",
                "correlation"
            ]
        );
        assert!(
            signed.ends_with(r#","correlation":"Refunds, round 2"}"#),
            "{signed}"
        );
        assert_eq!(Entry::parse(&signed), Ok(with.clone()));
        assert_eq!(Entry::parse(&signed).unwrap().signed_part(), signed);
        // An id that is there and null is no id.
        let null = signed.replace(r#""Refunds, round 2""#, "null");
        assert!(Entry::parse(&null).is_err());

        for (from, to, words) in [
            (
                r#""kind":"invariant""#,
                r#""kind":"example""#,
                "this boom holds no example",
            ),
            (
                r#""kind":"invariant""#,
                r#""kind":"relationship""#,
                "a relationship is a v8.Proposed",
            ),
        ] {
            let why = Entry::parse(&signed.replacen(from, to, 1)).unwrap_err();
            assert!(why.contains(words), "{words}: {why}");
        }
    }

    /// A proposal of each kind that needs no other claim, with intents where
    /// `intents` says so.
    fn of_kind(kind: Kind, intents: bool) -> Entry {
        let mut entry = attached(Some(Attach {
            repositories: vec!["shop".to_owned()],
            contexts: Vec::new(),
        }));
        let Act::Proposed { claim, .. } = &mut entry.act else {
            panic!("a proposal");
        };
        claim.kind = kind;
        claim.scenarios = Vec::new();
        if kind == Kind::Relationship {
            claim.relationship = Some(
                serde_json::from_str(
                    r#"{"pattern":"shared_kernel","contexts":["checkout@bbbbbbbbbbbb","core-utils@cccccccccccc"]}"#,
                )
                .unwrap(),
            );
        }
        if intents {
            claim.intents = vec!["orders-ship-in-a-day@0123456789ab".to_owned()];
        }
        claim.version = claim.fingerprint(None);
        entry
    }

    /// The event of a version of each kind, with an id and with none, with
    /// intents and with none.
    #[test]
    fn a_version_with_a_correlation_id_is_a_v7_proposed_or_a_v8_proposed() {
        for kind in [
            Kind::Invariant,
            Kind::Decision,
            Kind::Assumption,
            Kind::Term,
            Kind::Context,
            Kind::Narrative,
            Kind::Outline,
            Kind::Relationship,
        ] {
            for intents in [false, true] {
                let without = of_kind(kind, intents);
                let with = correlated(without.clone(), "run-a");
                let relates = kind == Kind::Relationship;
                let expected = match (relates, intents) {
                    (true, _) => "v8.Proposed",
                    (false, true) => "v5.Proposed",
                    (false, false) => "v1.Proposed",
                };
                let event = Event::of(&without.signed_part(), None, &[]);
                assert_eq!(event.name, expected, "{kind:?}");
                assert_eq!(event.check(&without), Ok(()), "{kind:?}");
                let event = Event::of(&with.signed_part(), None, &[]);
                let expected = if relates {
                    "v8.Proposed"
                } else {
                    "v7.Proposed"
                };
                assert_eq!(event.name, expected, "{kind:?}");
                assert_eq!(event.check(&with), Ok(()), "{kind:?}");
            }
        }
        let signed = correlated(proposal(), "run-a").signed_part();
        for event in ["v7.Proposed", "v8.Proposed"] {
            assert_eq!(held_to_definition(event, &signed), Ok(()), "{event}");
        }
        for event in ["v1.Proposed", "v5.Proposed"] {
            assert_eq!(
                fields_not_known(event, &signed),
                ["/correlation"],
                "{event}"
            );
        }
        // A version 7 event may name no id.
        let plain = proposal();
        let event = Event {
            name: "v7.Proposed".to_owned(),
            ..Event::of(&plain.signed_part(), None, &[])
        };
        assert_eq!(event.check(&plain), Ok(()));
    }

    /// An id in an event of version 1 or 5 does not hold.
    #[test]
    fn a_version_with_a_correlation_id_is_no_event_of_version_1_or_5() {
        for intents in [false, true] {
            let entry = correlated(of_kind(Kind::Invariant, intents), "run-a");
            let event = Event::of(&entry.signed_part(), None, &[]);
            for name in ["v1.Proposed", "v5.Proposed"] {
                let other = Event {
                    name: name.to_owned(),
                    ..event.clone()
                };
                assert_eq!(
                    other.check(&entry),
                    Err(format!(
                        "it is a {name} that names a correlation id: a version with a correlation id is a v7.Proposed or a v8.Proposed"
                    ))
                );
            }
        }
    }

    /// A relationship in an event of version 7 does not hold, with an id
    /// and with none.
    #[test]
    fn a_version_with_a_correlation_id_of_a_relationship_is_no_v7_proposed() {
        let without = of_kind(Kind::Relationship, false);
        for entry in [without.clone(), correlated(without, "run-a")] {
            let event = Event {
                name: "v7.Proposed".to_owned(),
                ..Event::of(&entry.signed_part(), None, &[])
            };
            assert_eq!(
                event.check(&entry),
                Err(
                    "it is a v7.Proposed of a relationship: a relationship is a v8.Proposed"
                        .to_owned()
                )
            );
        }
    }

    /// A version that lists the claims it supersedes is a `v8.Proposed`,
    /// whether it names its intents or not, and no other event; one that
    /// names one claim outside a list, as an older boom wrote it, is none.
    #[test]
    fn a_version_that_supersedes_is_a_v8_proposed() {
        for intents in [
            Vec::new(),
            vec!["orders-ship-in-a-day@0123456789ab".to_owned()],
        ] {
            let mut entry = proposal();
            entry.rules = crate::judge::SUPERSESSIONS;
            let Act::Proposed { claim, .. } = &mut entry.act else {
                panic!("a proposal");
            };
            let one = crate::claim::Supersession {
                claim: "no-refund-over-the-total@c9eb54c4520d".to_owned(),
                reason: Some("It follows.".to_owned()),
            };
            claim.intents = intents;
            claim.supersedes = Some(Supersedes::List(vec![one.clone()]));
            claim.version = claim.fingerprint(None);
            let signed = entry.signed_part();
            let event = Event::of(&signed, None, &[]);
            assert_eq!(event.name, "v8.Proposed");
            assert_eq!(event.check(&entry), Ok(()));
            assert_eq!(held_to_definition("v8.Proposed", &signed), Ok(()));
            assert_eq!(Entry::parse(&signed), Ok(entry.clone()));
            for name in ["v1.Proposed", "v5.Proposed", "v7.Proposed"] {
                let other = Event {
                    name: name.to_owned(),
                    ..event.clone()
                };
                let why = other.check(&entry).unwrap_err();
                assert!(
                    why.ends_with("a version that lists them is a v8.Proposed"),
                    "{why}"
                );
            }
            let Act::Proposed { claim, .. } = &mut entry.act else {
                panic!("a proposal");
            };
            claim.supersedes = Some(Supersedes::One(one));
            claim.version = claim.fingerprint(None);
            let older = Event::of(&entry.signed_part(), None, &[]);
            assert_ne!(older.name, "v8.Proposed");
            assert_eq!(older.check(&entry), Ok(()));
            let in_version_8 = Event {
                name: "v8.Proposed".to_owned(),
                ..older
            };
            let why = in_version_8.check(&entry).unwrap_err();
            assert!(why.contains("outside a list"), "{why}");
        }
    }
}
