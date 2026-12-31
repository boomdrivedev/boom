// Written by `weir schema gen` from version 7 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Actor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agent: ::std::option::Option<ActorAgent>,
    ///The person, by the name the store registers, kebab case.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub person: ::std::option::Option<::std::string::String>,
}
///An agent, by the session or run that it names.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ActorAgent {
    ///The session or run.
    pub provenance: ::std::string::String,
}
///A note that a version of a claim answers, and its answer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Answer {
    ///The note's name, 12 hexadecimal characters.
    pub note: ::std::string::String,
    ///The answer, one line.
    pub words: ::std::string::String,
}
///What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Attach {
    ///The contexts, each `<name>@<version>` of the version of the context that the binding meant, sorted by name and each name once.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub contexts: ::std::vec::Vec<::std::string::String>,
    ///The repositories, each kebab case, sorted and each once.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub repositories: ::std::vec::Vec<::std::string::String>,
}
///A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Blob {
    ///The blob's bytes in base64.
    pub bytes: ::std::string::String,
    ///The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.
    pub fingerprint: ::std::string::String,
}
///The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Blobs(pub ::std::vec::Vec<Blob>);
impl ::std::ops::Deref for Blobs {
    type Target = ::std::vec::Vec<Blob>;
    fn deref(&self) -> &::std::vec::Vec<Blob> {
        &self.0
    }
}
impl ::std::convert::From<Blobs> for ::std::vec::Vec<Blob> {
    fn from(value: Blobs) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<Blob>> for Blobs {
    fn from(value: ::std::vec::Vec<Blob>) -> Self {
        Self(value)
    }
}
///A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Claim {
    ///The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub answers: ::std::vec::Vec<Answer>,
    ///The version it amends, or null or absent for a first version.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base: ::std::option::Option<::std::string::String>,
    ///The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<::std::string::String>,
    ///The version of another claim that forced this one, `<name>@<version>`, which a revision names.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cause: ::std::option::Option<::std::string::String>,
    ///For a decision, the claims it changes, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub changes: ::std::vec::Vec<::std::string::String>,
    ///For a relationship, its downstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub downstream: ::std::option::Option<::std::string::String>,
    ///Its history, where it comes in as history.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history: ::std::option::Option<History>,
    ///For a narrative, the fingerprint of each image of its body, in the order of the body, each one time.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub images: ::std::vec::Vec<::std::string::String>,
    ///For a narrative, the claims it includes, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub includes: ::std::vec::Vec<::std::string::String>,
    ///The intent versions it came from, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub intents: ::std::vec::Vec<::std::string::String>,
    ///The claim's kind, fixed with its name at its first proposal.
    pub kind: ClaimKind,
    ///The claim's name, kebab case.
    pub name: ::std::string::String,
    ///For an outline, the narratives it holds, each `<name>@<version>`, in order.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub narratives: ::std::vec::Vec<::std::string::String>,
    ///The files and the commits it came from, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub origin: ::std::vec::Vec<Origin>,
    ///For a context, the globs that it owns, each `<repository>:<pattern>`, sorted.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub paths: ::std::vec::Vec<::std::string::String>,
    ///For a relationship, how its two contexts relate (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pattern: ::std::option::Option<ClaimPattern>,
    ///For a term, the old words that it replaces, each one time, in lowercase.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub replaces: ::std::vec::Vec<::std::string::String>,
    ///Its scenarios: a version in the old form has one at least, and a version in the new form has none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub scenarios: ::std::vec::Vec<::std::string::String>,
    ///The claims it rests on, each `<name>@<version>`, in the order given; for a relationship, the claims that hold it.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub source: ::std::vec::Vec<::std::string::String>,
    ///The claim in one line; a narrative's or an outline's title; for a relationship, why its two contexts relate so.
    pub statement: ::std::string::String,
    ///The accepted version of another claim that this version supersedes, with its reason.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub supersedes: ::std::option::Option<Supersession>,
    ///For a relationship, the terms that cross it, each with the side that defines it, in the order given (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub terms: ::std::vec::Vec<Crossing>,
    ///For a relationship, its upstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub upstream: ::std::option::Option<::std::string::String>,
    ///The version: the fingerprint of the rest.
    pub version: ::std::string::String,
    ///For an outline, the view that it computes.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub view: ::std::option::Option<::std::string::String>,
}
///The claim's kind, fixed with its name at its first proposal.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClaimKind {
    #[serde(rename = "invariant")]
    Invariant,
    #[serde(rename = "decision")]
    Decision,
    #[serde(rename = "assumption")]
    Assumption,
    #[serde(rename = "term")]
    Term,
    #[serde(rename = "context")]
    Context,
    #[serde(rename = "narrative")]
    Narrative,
    #[serde(rename = "outline")]
    Outline,
    #[serde(rename = "relationship")]
    Relationship,
}
///For a relationship, how its two contexts relate (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClaimPattern {
    #[serde(rename = "partnership")]
    Partnership,
    #[serde(rename = "shared_kernel")]
    SharedKernel,
    #[serde(rename = "customer_supplier")]
    CustomerSupplier,
    #[serde(rename = "conformist")]
    Conformist,
    #[serde(rename = "anticorruption_layer")]
    AnticorruptionLayer,
    #[serde(rename = "open_host_service")]
    OpenHostService,
    #[serde(rename = "published_language")]
    PublishedLanguage,
}
///The correlation id of the run of work that proposed a version: one opaque value, which flume makes when it launches a place, apart from the version's origin. Two versions with one value were proposed by one run of work, and nothing else is read from it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Correlation(pub ::std::string::String);
impl ::std::ops::Deref for Correlation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Correlation> for ::std::string::String {
    fn from(value: Correlation) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Correlation {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A term that crosses a relationship, by its version, and the side that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Crossing {
    ///The side of the relationship that defines the term.
    pub side: CrossingSide,
    ///The term's version, `<name>@<version>`.
    pub term: ::std::string::String,
}
///The side of the relationship that defines the term.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CrossingSide {
    #[serde(rename = "upstream")]
    Upstream,
    #[serde(rename = "downstream")]
    Downstream,
}
///A file that an entry names, by its fingerprint, and its size.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct File {
    ///The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.
    pub fingerprint: ::std::string::String,
    ///The file's size in bytes.
    pub size: i64,
}
///Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Files(pub ::std::vec::Vec<File>);
impl ::std::ops::Deref for Files {
    type Target = ::std::vec::Vec<File>;
    fn deref(&self) -> &::std::vec::Vec<File> {
        &self.0
    }
}
impl ::std::convert::From<Files> for ::std::vec::Vec<File> {
    fn from(value: Files) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<File>> for Files {
    fn from(value: ::std::vec::Vec<File>) -> Self {
        Self(value)
    }
}
///What an imported record's file said of it where it no longer holds, and the claim that succeeded it. A version with a history is accepted as history and never stands.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct History {
    ///The successor's name, or null.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<::std::string::String>,
    ///Superseded, deprecated or rejected.
    pub status: HistoryStatus,
}
///Superseded, deprecated or rejected.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HistoryStatus {
    #[serde(rename = "superseded")]
    Superseded,
    #[serde(rename = "deprecated")]
    Deprecated,
    #[serde(rename = "rejected")]
    Rejected,
}
///Where an imported version came from: the repository, the file and what the file said of it. It is no part of the version's fingerprint.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Imported {
    ///The file's date, or null or absent.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub date: ::std::option::Option<::std::string::String>,
    ///The file's decision-makers.
    pub deciders: ::std::vec::Vec<::std::string::String>,
    ///Whether an agent drafted its scenarios at import: true only of an old entry.
    pub drafted: bool,
    ///The file's form: a MADR decision record, or a rules page.
    pub form: ImportedForm,
    ///The file's name, `0003-amounts-in-cents.md` or `core.md`.
    pub from: ::std::string::String,
    ///The record's number, `0003`, or the rule's id, `core.1`; null or absent for an unnumbered record.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub legacy: ::std::option::Option<::std::string::String>,
    ///The repository that the import names.
    pub repository: ::std::string::String,
    ///A rule's `###` heading, or null or absent.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub section: ::std::option::Option<::std::string::String>,
    ///The file's status as written, or null or absent.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
}
///The file's form: a MADR decision record, or a rules page.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ImportedForm {
    #[serde(rename = "madr")]
    Madr,
    #[serde(rename = "rules")]
    Rules,
}
///A version of an intent: its name, its version, the version it amends, its subject and the fingerprint of the rest of its words, and, for a first version that a split made, the intent version it was split from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Intent {
    ///The version it amends, or null or absent for a first version.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base: ::std::option::Option<::std::string::String>,
    ///The fingerprint of the rest of its words, which an event carries in `blobs`, or null or absent where it has none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<::std::string::String>,
    ///The intent's name for life, kebab case, made from its first words. No later version of it changes it.
    pub name: ::std::string::String,
    ///For a first version that a split made, the intent version it was split from; absent otherwise.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub split_from: ::std::option::Option<Named>,
    ///The intent in one line: the state of the world that the drive works towards, and the name that each surface shows of it.
    pub subject: ::std::string::String,
    ///The version: the fingerprint of the rest, which Boom computes.
    pub version: ::std::string::String,
}
///A member answered a proposed version of an intent with an accept, a reject or a split, by one act signed by their key. A split carries the bodies of the two intents that it makes that no event before it carries. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_answered_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.IntentAnswered")]
pub struct IntentAnswered {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v7.IntentAnswered` event: a person's answer to a proposed version of an intent, signed by their key: an accept, a reject, or a split, which holds the two intents that replace the one it splits. `into` comes only with `answer` `split`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IntentAnsweredEntry {
    ///The act.
    pub act: IntentAnsweredEntryAct,
    ///Who made it: the person whose act it is.
    pub actor: Actor,
    ///The answer: an accept, a reject, or a split into the two intents of `into`.
    pub answer: IntentAnsweredEntryAnswer,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: IntentAnsweredEntryFormat,
    ///The two intents that replace the one it splits, each a first version whose `split_from` names the version answered, in the order given; only with `answer` `split`.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub into: ::std::vec::Vec<Intent>,
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///How far its signer had read, which a person's signed act names.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///What the yes starts: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of the object that holds `subject`, `intents`, `kind` and `repository`, `questions` and `answers` where the card had questions, and `note` where the member wrote one. Left out where the answer starts nothing. `subject` is the elaboration's name, as the card shows it. `intents` is a list of each intent that it covers, `<name>@<version>`, in the order of the elaboration's own `intents`, also where there is one. `kind` has its source and its version, such as `boomdrive/research@4`, and `repository` is `<owner>/<name>`. `questions` is the SHA-256, written the same way, of the canonical JSON of the questions' `set`, and `answers` their `answers`, both as version 1 of `formats/questions` gives them. Where the member left every question empty, `answers` is an empty object. `note` is what the member wrote to the agent with their yes, as they wrote it, left out only where they wrote nothing. Where one yes accepts several intents, each accept holds the same digest. A reader takes no notice of it beside another answer than `accept`. For example, `{"intents":["checkout-in-under-a-minute@7c41d0e2a9b3"],"kind":"boomdrive/research@4","repository":"acme/shop","subject":"A faster checkout"}` gives `9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6`, `{"answers":{"who":{"options":["second-person"]}},"intents":["refunds-reach-the-buyer@51f7d3e8a2c6","checkout-in-under-a-minute@7c41d0e2a9b3"],"kind":"boomdrive/ruling@7","questions":"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877","repository":"acme/shop","subject":"Who checks a refund"}` gives `378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957`, `{"answers":{},"intents":["refunds-reach-the-buyer@51f7d3e8a2c6"],"kind":"boomdrive/ruling@7","questions":"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877","repository":"acme/shop","subject":"Who checks a refund"}` gives `4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4`, and `{"intents":["the-shop-has-one-rule-on-phone-orders@9e02c4b7d1f3"],"kind":"boomdrive/ruling@7","note":"Tell the baker first.","repository":"acme/shop","subject":"Orders by phone"}` gives `b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub starts: ::std::option::Option<::std::string::String>,
    ///The proposed version it answers.
    pub version: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryAct {
    #[serde(rename = "intent_answered")]
    IntentAnswered,
}
///The answer: an accept, a reject, or a split into the two intents of `into`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryAnswer {
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "reject")]
    Reject,
    #[serde(rename = "split")]
    Split,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A version of an intent, by its name and its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Named {
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///The version.
    pub version: ::std::string::String,
}
///Where a version came from: a file that boom keeps by its fingerprint, or a file in a commit of a repository. It names one of `file` and `git`, and no other. The run of work that made a version is its entry's `correlation`, apart from its origin.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Origin {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file: ::std::option::Option<OriginFile>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git: ::std::option::Option<OriginGit>,
}
///A file that boom keeps by the fingerprint of its bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OriginFile {
    ///The SHA-256 of its bytes, 64 hexadecimal characters.
    pub fingerprint: ::std::string::String,
    ///The file's name, with no folder.
    pub name: ::std::string::String,
}
///A file in a commit, `git:<repository>@<commit>:<path>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OriginGit {
    ///The commit's full name, 40 hexadecimal characters.
    pub commit: ::std::string::String,
    ///The file's path in the commit, relative.
    pub path: ::std::string::String,
    ///The repository, as boom names repositories.
    pub repository: ::std::string::String,
}
///An agent or a person proposed a version of a claim of any kind, a relationship among them. Where a flume place proposed it, its entry carries the place's correlation id in `correlation`, one opaque value, apart from its origin. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.Proposed")]
pub struct Proposed {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v7.Proposed` event: a version of a claim proposed, where it came in from, what it binds, and its correlation id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProposedEntry {
    ///The act.
    pub act: ProposedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///What it binds; absent where it binds the whole system.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub attach: ::std::option::Option<Attach>,
    ///The version proposed.
    pub claim: Claim,
    ///The correlation id of the run of work that proposed it; absent where none did, as for a version that a person proposes.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub correlation: ::std::option::Option<Correlation>,
    ///The format of every entry.
    pub format: ProposedEntryFormat,
    ///Where it came in from, for a version that an import proposes.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub imported: ::std::option::Option<Imported>,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposedEntryAct {
    #[serde(rename = "proposed")]
    Proposed,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReadUpTo {
    ///The tree's head at that event.
    pub head: ::std::string::String,
    ///The event's number, 0 for a log of no event.
    pub number: i64,
}
///An owner registered a repository, or set its settings: its name, its remote, whether a session gets its claims when it starts, and the teams whose members accept its claims, or none. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.RepositorySet")]
pub struct RepositorySet {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v7.RepositorySet` event: a repository's settings, set by an owner.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RepositorySetEntry {
    ///The act.
    pub act: RepositorySetEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///The teams whose members accept the repository's claims, each `@<name>`, or empty where it names none, so that each member whose role carries the accept permission accepts them.
    pub approvers: ::std::vec::Vec<Team>,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: RepositorySetEntryFormat,
    ///The repository's name, kebab case.
    pub name: ::std::string::String,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///Its remote in one form, its host and its path.
    pub remote: ::std::string::String,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///Whether a session in it gets its claims when it starts.
    pub session: bool,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RepositorySetEntryAct {
    #[serde(rename = "repository")]
    Repository,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RepositorySetEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signature(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for Signature {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Signature> for ::std::option::Option<::std::string::String> {
    fn from(value: Signature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for Signature {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `intent_answered_entry` for `v7.IntentAnswered`, `repository_set_entry` for `v7.RepositorySet` and `proposed_entry` for `v7.Proposed`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signed(pub ::std::string::String);
impl ::std::ops::Deref for Signed {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signed> for ::std::string::String {
    fn from(value: Signed) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signed {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The accepted version of another claim that a version supersedes, and why.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Supersession {
    ///The version it supersedes, `<name>@<version>`.
    pub claim: ::std::string::String,
    ///Why, one line; written only where given.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
///A team of the account: `@` and its name as the account's ledger writes it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Team(pub ::std::string::String);
impl ::std::ops::Deref for Team {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Team> for ::std::string::String {
    fn from(value: Team) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Team {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Actor {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "agent",
                <::std::option::Option<
                    ActorAgent,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "person",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ActorAgent {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "provenance",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Answer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "note",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Attach {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "contexts",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repositories",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Blob {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "bytes",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "fingerprint",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Blobs {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<Blob> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Claim {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "answers",
                <::std::vec::Vec<Answer> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "body",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "cause",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "changes",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "downstream",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "history",
                <::std::option::Option<
                    History,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "images",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "includes",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "intents",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("kind", <ClaimKind as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "narratives",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "origin",
                <::std::vec::Vec<Origin> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "paths",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "pattern",
                <::std::option::Option<
                    ClaimPattern,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "replaces",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "scenarios",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "source",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "statement",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "supersedes",
                <::std::option::Option<
                    Supersession,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "terms",
                <::std::vec::Vec<Crossing> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "upstream",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "view",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ClaimKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "invariant",
            "decision",
            "assumption",
            "term",
            "context",
            "narrative",
            "outline",
            "relationship",
        ])
    }
}
impl ::livestore_schema::SchemaType for ClaimPattern {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "partnership",
            "shared_kernel",
            "customer_supplier",
            "conformist",
            "anticorruption_layer",
            "open_host_service",
            "published_language",
        ])
    }
}
impl ::livestore_schema::SchemaType for Correlation {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Crossing {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("side", <CrossingSide as ::livestore_schema::SchemaType>::schema()),
            ("term", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for CrossingSide {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["upstream", "downstream"])
    }
}
impl ::livestore_schema::SchemaType for File {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "fingerprint",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("size", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Files {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<File> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for History {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("status", <HistoryStatus as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for HistoryStatus {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "superseded",
            "deprecated",
            "rejected",
        ])
    }
}
impl ::livestore_schema::SchemaType for Imported {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "date",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "deciders",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("drafted", <bool as ::livestore_schema::SchemaType>::schema()),
            ("form", <ImportedForm as ::livestore_schema::SchemaType>::schema()),
            (
                "from",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "legacy",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "section",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "status",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ImportedForm {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["madr", "rules"])
    }
}
impl ::livestore_schema::SchemaType for Intent {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "base",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "body",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "split_from",
                <::std::option::Option<
                    Named,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "subject",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentAnsweredEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <IntentAnsweredEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            (
                "answer",
                <IntentAnsweredEntryAnswer as ::livestore_schema::SchemaType>::schema(),
            ),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <IntentAnsweredEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "into",
                <::std::vec::Vec<Intent> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("read_up_to", <ReadUpTo as ::livestore_schema::SchemaType>::schema()),
            ("rules", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "signers_last_act",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "starts",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentAnsweredEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["intent_answered"])
    }
}
impl ::livestore_schema::SchemaType for IntentAnsweredEntryAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["accept", "reject", "split"])
    }
}
impl ::livestore_schema::SchemaType for IntentAnsweredEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for Named {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Origin {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "file",
                <::std::option::Option<
                    OriginFile,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "git",
                <::std::option::Option<
                    OriginGit,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for OriginFile {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "fingerprint",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for OriginGit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "commit",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "path",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProposedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <ProposedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "attach",
                <::std::option::Option<
                    Attach,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("claim", <Claim as ::livestore_schema::SchemaType>::schema()),
            (
                "correlation",
                <::std::option::Option<
                    Correlation,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "format",
                <ProposedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "imported",
                <::std::option::Option<
                    Imported,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "read_up_to",
                <::std::option::Option<
                    ReadUpTo,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "rules",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "signers_last_act",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProposedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["proposed"])
    }
}
impl ::livestore_schema::SchemaType for ProposedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for ReadUpTo {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "head",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RepositorySetEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <RepositorySetEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            (
                "approvers",
                <::std::vec::Vec<Team> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <RepositorySetEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "read_up_to",
                <::std::option::Option<
                    ReadUpTo,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "remote",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "rules",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("session", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "signers_last_act",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for RepositorySetEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["repository"])
    }
}
impl ::livestore_schema::SchemaType for RepositorySetEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for Signature {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Signed {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Supersession {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claim",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "reason",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Team {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 7,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 7's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, a version of an intent, the signed part of a member's answer to a proposed version of an intent, the signed part of a repository's settings, a team, and the signed part of a version of a claim and its correlation. Version 7 holds a member's answer to a proposed version of an intent, an accept, a reject or a split, the words of a claim's version, and a repository's settings, which name the teams whose members accept its claims. It also holds a version of a claim of any kind, whose entry carries its correlation id, apart from its origin, which names no elaboration; version 5's `Proposed` keeps its own entry. An intent's versions, and a member's mark done, reopen and cancel of one, are version 6's.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `intent_answered_entry` for `v7.IntentAnswered`, `repository_set_entry` for `v7.RepositorySet` and `proposed_entry` for `v7.Proposed`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"named\": {\n      \"description\": \"A version of an intent, by its name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"intent\": {\n      \"description\": \"A version of an intent: its name, its version, the version it amends, its subject and the fingerprint of the rest of its words, and, for a first version that a split made, the intent version it was split from.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\", \"subject\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The intent's name for life, kebab case, made from its first words. No later version of it changes it.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest, which Boom computes.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"subject\": {\n          \"description\": \"The intent in one line: the state of the world that the drive works towards, and the name that each surface shows of it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of the rest of its words, which an event carries in `blobs`, or null or absent where it has none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"split_from\": {\n          \"description\": \"For a first version that a split made, the intent version it was split from; absent otherwise.\",\n          \"$ref\": \"#/$defs/named\"\n        }\n      }\n    },\n    \"intent_answered_entry\": {\n      \"description\": \"The signed part of a `v7.IntentAnswered` event: a person's answer to a proposed version of an intent, signed by their key: an accept, a reject, or a split, which holds the two intents that replace the one it splits. `into` comes only with `answer` `split`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\",\n        \"version\",\n        \"answer\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_answered\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose act it is.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read, which a person's signed act names.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The proposed version it answers.\",\n          \"type\": \"string\"\n        },\n        \"answer\": {\n          \"description\": \"The answer: an accept, a reject, or a split into the two intents of `into`.\",\n          \"type\": \"string\",\n          \"enum\": [\"accept\", \"reject\", \"split\"]\n        },\n        \"starts\": {\n          \"description\": \"What the yes starts: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of the object that holds `subject`, `intents`, `kind` and `repository`, `questions` and `answers` where the card had questions, and `note` where the member wrote one. Left out where the answer starts nothing. `subject` is the elaboration's name, as the card shows it. `intents` is a list of each intent that it covers, `<name>@<version>`, in the order of the elaboration's own `intents`, also where there is one. `kind` has its source and its version, such as `boomdrive/research@4`, and `repository` is `<owner>/<name>`. `questions` is the SHA-256, written the same way, of the canonical JSON of the questions' `set`, and `answers` their `answers`, both as version 1 of `formats/questions` gives them. Where the member left every question empty, `answers` is an empty object. `note` is what the member wrote to the agent with their yes, as they wrote it, left out only where they wrote nothing. Where one yes accepts several intents, each accept holds the same digest. A reader takes no notice of it beside another answer than `accept`. For example, `{\\\"intents\\\":[\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\"],\\\"kind\\\":\\\"boomdrive/research@4\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"A faster checkout\\\"}` gives `9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6`, `{\\\"answers\\\":{\\\"who\\\":{\\\"options\\\":[\\\"second-person\\\"]}},\\\"intents\\\":[\\\"refunds-reach-the-buyer@51f7d3e8a2c6\\\",\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"questions\\\":\\\"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Who checks a refund\\\"}` gives `378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957`, `{\\\"answers\\\":{},\\\"intents\\\":[\\\"refunds-reach-the-buyer@51f7d3e8a2c6\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"questions\\\":\\\"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Who checks a refund\\\"}` gives `4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4`, and `{\\\"intents\\\":[\\\"the-shop-has-one-rule-on-phone-orders@9e02c4b7d1f3\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"note\\\":\\\"Tell the baker first.\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Orders by phone\\\"}` gives `b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\",\n          \"examples\": [\n            \"9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6\",\n            \"378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957\",\n            \"4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4\",\n            \"b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090\"\n          ]\n        },\n        \"into\": {\n          \"description\": \"The two intents that replace the one it splits, each a first version whose `split_from` names the version answered, in the order given; only with `answer` `split`.\",\n          \"type\": \"array\",\n          \"minItems\": 2,\n          \"maxItems\": 2,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        }\n      }\n    },\n    \"repository_set_entry\": {\n      \"description\": \"The signed part of a `v7.RepositorySet` event: a repository's settings, set by an owner.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"actor\",\n        \"name\",\n        \"remote\",\n        \"session\",\n        \"approvers\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"repository\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The repository's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"remote\": {\n          \"description\": \"Its remote in one form, its host and its path.\",\n          \"type\": \"string\"\n        },\n        \"session\": {\n          \"description\": \"Whether a session in it gets its claims when it starts.\",\n          \"type\": \"boolean\"\n        },\n        \"approvers\": {\n          \"description\": \"The teams whose members accept the repository's claims, each `@<name>`, or empty where it names none, so that each member whose role carries the accept permission accepts them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/team\"\n          }\n        }\n      }\n    },\n    \"team\": {\n      \"description\": \"A team of the account: `@` and its name as the account's ledger writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^@[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"supersession\": {\n      \"description\": \"The accepted version of another claim that a version supersedes, and why.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"claim\"],\n      \"properties\": {\n        \"claim\": {\n          \"description\": \"The version it supersedes, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"reason\": {\n          \"description\": \"Why, one line; written only where given.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"answer\": {\n      \"description\": \"A note that a version of a claim answers, and its answer.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"note\", \"words\"],\n      \"properties\": {\n        \"note\": {\n          \"description\": \"The note's name, 12 hexadecimal characters.\",\n          \"type\": \"string\"\n        },\n        \"words\": {\n          \"description\": \"The answer, one line.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"history\": {\n      \"description\": \"What an imported record's file said of it where it no longer holds, and the claim that succeeded it. A version with a history is accepted as history and never stands.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"status\"],\n      \"properties\": {\n        \"status\": {\n          \"description\": \"Superseded, deprecated or rejected.\",\n          \"type\": \"string\",\n          \"enum\": [\"superseded\", \"deprecated\", \"rejected\"]\n        },\n        \"by\": {\n          \"description\": \"The successor's name, or null.\",\n          \"type\": [\"string\", \"null\"]\n        }\n      }\n    },\n    \"origin\": {\n      \"description\": \"Where a version came from: a file that boom keeps by its fingerprint, or a file in a commit of a repository. It names one of `file` and `git`, and no other. The run of work that made a version is its entry's `correlation`, apart from its origin.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"file\": {\n          \"description\": \"A file that boom keeps by the fingerprint of its bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"name\", \"fingerprint\"],\n          \"properties\": {\n            \"name\": {\n              \"description\": \"The file's name, with no folder.\",\n              \"type\": \"string\"\n            },\n            \"fingerprint\": {\n              \"description\": \"The SHA-256 of its bytes, 64 hexadecimal characters.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"git\": {\n          \"description\": \"A file in a commit, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"commit\", \"path\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"commit\": {\n              \"description\": \"The commit's full name, 40 hexadecimal characters.\",\n              \"type\": \"string\"\n            },\n            \"path\": {\n              \"description\": \"The file's path in the commit, relative.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"claim\": {\n      \"description\": \"A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"kind\", \"version\", \"statement\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"kind\": {\n          \"description\": \"The claim's kind, fixed with its name at its first proposal.\",\n          \"type\": \"string\",\n          \"enum\": [\"invariant\", \"decision\", \"assumption\", \"term\", \"context\", \"narrative\", \"outline\", \"relationship\"]\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"statement\": {\n          \"description\": \"The claim in one line; a narrative's or an outline's title; for a relationship, why its two contexts relate so.\",\n          \"type\": \"string\"\n        },\n        \"scenarios\": {\n          \"description\": \"Its scenarios: a version in the old form has one at least, and a version in the new form has none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"images\": {\n          \"description\": \"For a narrative, the fingerprint of each image of its body, in the order of the body, each one time.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"replaces\": {\n          \"description\": \"For a term, the old words that it replaces, each one time, in lowercase.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"paths\": {\n          \"description\": \"For a context, the globs that it owns, each `<repository>:<pattern>`, sorted.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"history\": {\n          \"description\": \"Its history, where it comes in as history.\",\n          \"$ref\": \"#/$defs/history\"\n        },\n        \"source\": {\n          \"description\": \"The claims it rests on, each `<name>@<version>`, in the order given; for a relationship, the claims that hold it.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"changes\": {\n          \"description\": \"For a decision, the claims it changes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"origin\": {\n          \"description\": \"The files and the commits it came from, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/origin\"\n          }\n        },\n        \"intents\": {\n          \"description\": \"The intent versions it came from, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"includes\": {\n          \"description\": \"For a narrative, the claims it includes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"answers\": {\n          \"description\": \"The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/answer\"\n          }\n        },\n        \"view\": {\n          \"description\": \"For an outline, the view that it computes.\",\n          \"type\": \"string\"\n        },\n        \"narratives\": {\n          \"description\": \"For an outline, the narratives it holds, each `<name>@<version>`, in order.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"cause\": {\n          \"description\": \"The version of another claim that forced this one, `<name>@<version>`, which a revision names.\",\n          \"type\": \"string\"\n        },\n        \"supersedes\": {\n          \"description\": \"The accepted version of another claim that this version supersedes, with its reason.\",\n          \"$ref\": \"#/$defs/supersession\"\n        },\n        \"upstream\": {\n          \"description\": \"For a relationship, its upstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\"\n        },\n        \"downstream\": {\n          \"description\": \"For a relationship, its downstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\"\n        },\n        \"pattern\": {\n          \"description\": \"For a relationship, how its two contexts relate (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\",\n          \"enum\": [\"partnership\", \"shared_kernel\", \"customer_supplier\", \"conformist\", \"anticorruption_layer\", \"open_host_service\", \"published_language\"]\n        },\n        \"terms\": {\n          \"description\": \"For a relationship, the terms that cross it, each with the side that defines it, in the order given (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/crossing\"\n          }\n        }\n      }\n    },\n    \"crossing\": {\n      \"description\": \"A term that crosses a relationship, by its version, and the side that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"term\", \"side\"],\n      \"properties\": {\n        \"term\": {\n          \"description\": \"The term's version, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"side\": {\n          \"description\": \"The side of the relationship that defines the term.\",\n          \"type\": \"string\",\n          \"enum\": [\"upstream\", \"downstream\"]\n        }\n      }\n    },\n    \"imported\": {\n      \"description\": \"Where an imported version came from: the repository, the file and what the file said of it. It is no part of the version's fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"from\", \"form\", \"deciders\", \"drafted\"],\n      \"properties\": {\n        \"repository\": {\n          \"description\": \"The repository that the import names.\",\n          \"type\": \"string\"\n        },\n        \"from\": {\n          \"description\": \"The file's name, `0003-amounts-in-cents.md` or `core.md`.\",\n          \"type\": \"string\"\n        },\n        \"form\": {\n          \"description\": \"The file's form: a MADR decision record, or a rules page.\",\n          \"type\": \"string\",\n          \"enum\": [\"madr\", \"rules\"]\n        },\n        \"legacy\": {\n          \"description\": \"The record's number, `0003`, or the rule's id, `core.1`; null or absent for an unnumbered record.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"status\": {\n          \"description\": \"The file's status as written, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"date\": {\n          \"description\": \"The file's date, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"deciders\": {\n          \"description\": \"The file's decision-makers.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"section\": {\n          \"description\": \"A rule's `###` heading, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"drafted\": {\n          \"description\": \"Whether an agent drafted its scenarios at import: true only of an old entry.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"attach\": {\n      \"description\": \"What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"repositories\": {\n          \"description\": \"The repositories, each kebab case, sorted and each once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"contexts\": {\n          \"description\": \"The contexts, each `<name>@<version>` of the version of the context that the binding meant, sorted by name and each name once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"proposed_entry\": {\n      \"description\": \"The signed part of a `v7.Proposed` event: a version of a claim proposed, where it came in from, what it binds, and its correlation id.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"claim\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"proposed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"claim\": {\n          \"description\": \"The version proposed.\",\n          \"$ref\": \"#/$defs/claim\"\n        },\n        \"imported\": {\n          \"description\": \"Where it came in from, for a version that an import proposes.\",\n          \"$ref\": \"#/$defs/imported\"\n        },\n        \"attach\": {\n          \"description\": \"What it binds; absent where it binds the whole system.\",\n          \"$ref\": \"#/$defs/attach\"\n        },\n        \"correlation\": {\n          \"description\": \"The correlation id of the run of work that proposed it; absent where none did, as for a version that a person proposes.\",\n          \"$ref\": \"#/$defs/correlation\"\n        }\n      }\n    },\n    \"correlation\": {\n      \"description\": \"The correlation id of the run of work that proposed a version: one opaque value, which flume makes when it launches a place, apart from the version's origin. Two versions with one value were proposed by one run of work, and nothing else is read from it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "IntentAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposed intent answered\",\n  \"description\": \"A member answered a proposed version of an intent with an accept, a reject or a split, by one act signed by their key. A split carries the bodies of the two intents that it makes that no event before it carries. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_answered_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_answered\\\",\\\"at\\\":1765411260,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":null,\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"answer\\\":\\\"accept\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgHMtp8ivSZHsMM/HIN+h0e9oEM+\\nRlO/ZNC8Jp0lk1OC4AAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEAyzq8hbIRP+grTgW9rAj0lXMA8j8Z+7ivVJ0jwAaApIDPypZcD3FGDkeoG018QZw\\nOuI85zh15DbnRHqMYcqUwN\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_answered\\\",\\\"at\\\":1765411290,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":null,\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"answer\\\":\\\"reject\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgHMtp8ivSZHsMM/HIN+h0e9oEM+\\nRlO/ZNC8Jp0lk1OC4AAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEBAVVfrxPkxocoqjqb56S0QiuZz4GK99wTeWchhYOepLtcuApRWg1G8Wo5FaEYQel\\nI4o21ixQ/X4qm9l+0DcSMB\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_answered\\\",\\\"at\\\":1765411320,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"answer\\\":\\\"split\\\",\\\"into\\\":[{\\\"name\\\":\\\"card-checkout-in-under-a-minute\\\",\\\"version\\\":\\\"3e8a1f5c7d20\\\",\\\"base\\\":null,\\\"subject\\\":\\\"A card payment completes checkout in under a minute.\\\",\\\"body\\\":null,\\\"split_from\\\":{\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}},{\\\"name\\\":\\\"wallet-checkout-in-under-a-minute\\\",\\\"version\\\":\\\"9b6d2c4e1a73\\\",\\\"base\\\":null,\\\"subject\\\":\\\"A wallet payment completes checkout in under a minute.\\\",\\\"body\\\":null,\\\"split_from\\\":{\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}}]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgHMtp8ivSZHsMM/HIN+h0e9oEM+\\nRlO/ZNC8Jp0lk1OC4AAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEBJHiUB69adZAz6Edxs7NDmS+Kvp01q23fLBUHyc50OF/j+6GObxE5/BZ4+qzZy5M\\nHdZw03B3cJwWrVmV4kQDoG\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Proposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A version proposed, with its correlation id\",\n  \"description\": \"An agent or a person proposed a version of a claim of any kind, a relationship among them. Where a flume place proposed it, its entry carries the place's correlation id in `correlation`, one opaque value, apart from its origin. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766275200,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"flume place elaboration--the-agent-lifecycle, propose stage, session 9f2c41d0\\\"}},\\\"correlation\\\":\\\"5e0c3b1f9a2d47c8b6e1d0a4f7c92b35\\\",\\\"claim\\\":{\\\"name\\\":\\\"an-agent-lives-until-its-machine-sends-its-exit\\\",\\\"kind\\\":\\\"decision\\\",\\\"version\\\":\\\"8f3a6d2c0b19\\\",\\\"base\\\":null,\\\"statement\\\":\\\"An agent lives until its machine sends its exit.\\\",\\\"body\\\":null,\\\"origin\\\":[{\\\"git\\\":{\\\"repository\\\":\\\"flume\\\",\\\"commit\\\":\\\"3d9e1a7c5b2f4e6d8a0c1b3e5f7a9d2c4e6b8f01\\\",\\\"path\\\":\\\"design/lifecycle-model.html\\\"}}]},\\\"attach\\\":{\\\"repositories\\\":[\\\"flume\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1765584000,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-5\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"checkout-is-a-customer-of-payments\\\",\\\"kind\\\":\\\"relationship\\\",\\\"version\\\":\\\"6d2a9c41e7b5\\\",\\\"base\\\":null,\\\"statement\\\":\\\"Payments serves the payments that checkout asks for, and plans each change of them with checkout.\\\",\\\"body\\\":null,\\\"source\\\":[\\\"each-payment-is-taken-once@3b8e1f0c6a27\\\"],\\\"upstream\\\":\\\"payments@9c4e2a7b1d03\\\",\\\"downstream\\\":\\\"checkout@51f7d3e8a2c6\\\",\\\"pattern\\\":\\\"customer_supplier\\\",\\\"terms\\\":[{\\\"term\\\":\\\"payment@e4a09b6c3f18\\\",\\\"side\\\":\\\"upstream\\\"}]},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "RepositorySet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A repository set\",\n  \"description\": \"An owner registered a repository, or set its settings: its name, its remote, whether a session gets its claims when it starts, and the teams whose members accept its claims, or none. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"repository\\\",\\\"at\\\":1765411320,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":1,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"shop\\\",\\\"remote\\\":\\\"github.com/example/shop\\\",\\\"session\\\":true,\\\"approvers\\\":[\\\"@design\\\"]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgzgIOLle/NqbqKPX5aPlwomnv0v\\nEzMUsgQQkBzQQBhAMAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEAj4ZYh3iYgsfXLnJ5jRx//DvBccBsG6bdsOC+W/VO5oF4GgKqi7INbcCKXgSHOR2\\nDATCJ+UWm7vr9oP+6u27YG\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"repository\\\",\\\"at\\\":1765411380,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":1,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"shop\\\",\\\"remote\\\":\\\"github.com/example/shop\\\",\\\"session\\\":true,\\\"approvers\\\":[]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgzgIOLle/NqbqKPX5aPlwomnv0v\\nEzMUsgQQkBzQQBhAMAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEAEFCkMhDfBHd5DcZy7unfqgGSlLef4TRgJyYB8cGh6OLK6uvelam5MQla6/iGkvy\\njlmxdh+owJVF489an5AbQO\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
