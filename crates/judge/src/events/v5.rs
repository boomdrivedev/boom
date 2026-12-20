// Written by `weir schema gen` from version 5 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agent: ::std::option::Option<ActorAgent>,
    ///The person, by the name the store registers, kebab case.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub person: ::std::option::Option<::std::string::String>,
}
///An agent, by the session or run that it names.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ActorAgent {
    ///The session or run.
    pub provenance: ::std::string::String,
}
///A note that a version of a claim answers, and its answer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    ///The note's name, 12 hexadecimal characters.
    pub note: ::std::string::String,
    ///The answer, one line.
    pub words: ::std::string::String,
}
///What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
    ///The files, the commits and the elaborations it came from, in the order given.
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
///A term that crosses a relationship, by its version, and the side that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
///Where a version came from: a file that boom keeps by its fingerprint, a file in a commit of a repository, or the elaboration that made it. It names one of `file`, `git` and `elaboration`, and no other.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub elaboration: ::std::option::Option<OriginElaboration>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file: ::std::option::Option<OriginFile>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git: ::std::option::Option<OriginGit>,
}
///The elaboration that the version came from, `elaboration:<repository>/<name>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginElaboration {
    ///The elaboration's name in its repository.
    pub name: ::std::string::String,
    ///The repository, as boom names repositories.
    pub repository: ::std::string::String,
}
///A file that boom keeps by the fingerprint of its bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginFile {
    ///The SHA-256 of its bytes, 64 hexadecimal characters.
    pub fingerprint: ::std::string::String,
    ///The file's name, with no folder.
    pub name: ::std::string::String,
}
///A file in a commit, `git:<repository>@<commit>:<path>`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct OriginGit {
    ///The commit's full name, 40 hexadecimal characters.
    pub commit: ::std::string::String,
    ///The file's path in the commit, relative.
    pub path: ::std::string::String,
    ///The repository, as boom names repositories.
    pub repository: ::std::string::String,
}
///An agent or a person proposed a version of a claim of any kind, a relationship among them. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.Proposed")]
#[serde(deny_unknown_fields)]
pub struct Proposed {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v5.Proposed` event: a version of a claim proposed, where it came in from and what it binds.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
pub struct ReadUpTo {
    ///The tree's head at that event.
    pub head: ::std::string::String,
    ///The event's number, 0 for a log of no event.
    pub number: i64,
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
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v5.Proposed`.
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
#[serde(deny_unknown_fields)]
pub struct Supersession {
    ///The version it supersedes, `<name>@<version>`.
    pub claim: ::std::string::String,
    ///Why, one line; written only where given.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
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
impl ::livestore_schema::SchemaType for Origin {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "elaboration",
                <::std::option::Option<
                    OriginElaboration,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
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
impl ::livestore_schema::SchemaType for OriginElaboration {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 5,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 5's event shares: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, and the signed part of a version of a claim. Version 5 holds a version of a claim of any kind, a relationship among them, which version 1's `Proposed` does not hold.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v5.Proposed`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"supersession\": {\n      \"description\": \"The accepted version of another claim that a version supersedes, and why.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"claim\"],\n      \"properties\": {\n        \"claim\": {\n          \"description\": \"The version it supersedes, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"reason\": {\n          \"description\": \"Why, one line; written only where given.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"answer\": {\n      \"description\": \"A note that a version of a claim answers, and its answer.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"note\", \"words\"],\n      \"properties\": {\n        \"note\": {\n          \"description\": \"The note's name, 12 hexadecimal characters.\",\n          \"type\": \"string\"\n        },\n        \"words\": {\n          \"description\": \"The answer, one line.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"history\": {\n      \"description\": \"What an imported record's file said of it where it no longer holds, and the claim that succeeded it. A version with a history is accepted as history and never stands.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"status\"],\n      \"properties\": {\n        \"status\": {\n          \"description\": \"Superseded, deprecated or rejected.\",\n          \"type\": \"string\",\n          \"enum\": [\"superseded\", \"deprecated\", \"rejected\"]\n        },\n        \"by\": {\n          \"description\": \"The successor's name, or null.\",\n          \"type\": [\"string\", \"null\"]\n        }\n      }\n    },\n    \"origin\": {\n      \"description\": \"Where a version came from: a file that boom keeps by its fingerprint, a file in a commit of a repository, or the elaboration that made it. It names one of `file`, `git` and `elaboration`, and no other.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"file\": {\n          \"description\": \"A file that boom keeps by the fingerprint of its bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"name\", \"fingerprint\"],\n          \"properties\": {\n            \"name\": {\n              \"description\": \"The file's name, with no folder.\",\n              \"type\": \"string\"\n            },\n            \"fingerprint\": {\n              \"description\": \"The SHA-256 of its bytes, 64 hexadecimal characters.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"git\": {\n          \"description\": \"A file in a commit, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"commit\", \"path\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"commit\": {\n              \"description\": \"The commit's full name, 40 hexadecimal characters.\",\n              \"type\": \"string\"\n            },\n            \"path\": {\n              \"description\": \"The file's path in the commit, relative.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"elaboration\": {\n          \"description\": \"The elaboration that the version came from, `elaboration:<repository>/<name>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"name\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"name\": {\n              \"description\": \"The elaboration's name in its repository.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"claim\": {\n      \"description\": \"A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"kind\", \"version\", \"statement\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"kind\": {\n          \"description\": \"The claim's kind, fixed with its name at its first proposal.\",\n          \"type\": \"string\",\n          \"enum\": [\"invariant\", \"decision\", \"assumption\", \"term\", \"context\", \"narrative\", \"outline\", \"relationship\"]\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"statement\": {\n          \"description\": \"The claim in one line; a narrative's or an outline's title; for a relationship, why its two contexts relate so.\",\n          \"type\": \"string\"\n        },\n        \"scenarios\": {\n          \"description\": \"Its scenarios: a version in the old form has one at least, and a version in the new form has none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"images\": {\n          \"description\": \"For a narrative, the fingerprint of each image of its body, in the order of the body, each one time.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"replaces\": {\n          \"description\": \"For a term, the old words that it replaces, each one time, in lowercase.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"paths\": {\n          \"description\": \"For a context, the globs that it owns, each `<repository>:<pattern>`, sorted.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"history\": {\n          \"description\": \"Its history, where it comes in as history.\",\n          \"$ref\": \"#/$defs/history\"\n        },\n        \"source\": {\n          \"description\": \"The claims it rests on, each `<name>@<version>`, in the order given; for a relationship, the claims that hold it.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"changes\": {\n          \"description\": \"For a decision, the claims it changes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"origin\": {\n          \"description\": \"The files, the commits and the elaborations it came from, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/origin\"\n          }\n        },\n        \"intents\": {\n          \"description\": \"The intent versions it came from, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"includes\": {\n          \"description\": \"For a narrative, the claims it includes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"answers\": {\n          \"description\": \"The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/answer\"\n          }\n        },\n        \"view\": {\n          \"description\": \"For an outline, the view that it computes.\",\n          \"type\": \"string\"\n        },\n        \"narratives\": {\n          \"description\": \"For an outline, the narratives it holds, each `<name>@<version>`, in order.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"cause\": {\n          \"description\": \"The version of another claim that forced this one, `<name>@<version>`, which a revision names.\",\n          \"type\": \"string\"\n        },\n        \"supersedes\": {\n          \"description\": \"The accepted version of another claim that this version supersedes, with its reason.\",\n          \"$ref\": \"#/$defs/supersession\"\n        },\n        \"upstream\": {\n          \"description\": \"For a relationship, its upstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\"\n        },\n        \"downstream\": {\n          \"description\": \"For a relationship, its downstream context, `<name>@<version>` of the version of the context that it meant (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\"\n        },\n        \"pattern\": {\n          \"description\": \"For a relationship, how its two contexts relate (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"string\",\n          \"enum\": [\"partnership\", \"shared_kernel\", \"customer_supplier\", \"conformist\", \"anticorruption_layer\", \"open_host_service\", \"published_language\"]\n        },\n        \"terms\": {\n          \"description\": \"For a relationship, the terms that cross it, each with the side that defines it, in the order given (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/crossing\"\n          }\n        }\n      }\n    },\n    \"crossing\": {\n      \"description\": \"A term that crosses a relationship, by its version, and the side that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"term\", \"side\"],\n      \"properties\": {\n        \"term\": {\n          \"description\": \"The term's version, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"side\": {\n          \"description\": \"The side of the relationship that defines the term.\",\n          \"type\": \"string\",\n          \"enum\": [\"upstream\", \"downstream\"]\n        }\n      }\n    },\n    \"imported\": {\n      \"description\": \"Where an imported version came from: the repository, the file and what the file said of it. It is no part of the version's fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"from\", \"form\", \"deciders\", \"drafted\"],\n      \"properties\": {\n        \"repository\": {\n          \"description\": \"The repository that the import names.\",\n          \"type\": \"string\"\n        },\n        \"from\": {\n          \"description\": \"The file's name, `0003-amounts-in-cents.md` or `core.md`.\",\n          \"type\": \"string\"\n        },\n        \"form\": {\n          \"description\": \"The file's form: a MADR decision record, or a rules page.\",\n          \"type\": \"string\",\n          \"enum\": [\"madr\", \"rules\"]\n        },\n        \"legacy\": {\n          \"description\": \"The record's number, `0003`, or the rule's id, `core.1`; null or absent for an unnumbered record.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"status\": {\n          \"description\": \"The file's status as written, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"date\": {\n          \"description\": \"The file's date, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"deciders\": {\n          \"description\": \"The file's decision-makers.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"section\": {\n          \"description\": \"A rule's `###` heading, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"drafted\": {\n          \"description\": \"Whether an agent drafted its scenarios at import: true only of an old entry.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"attach\": {\n      \"description\": \"What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"repositories\": {\n          \"description\": \"The repositories, each kebab case, sorted and each once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"contexts\": {\n          \"description\": \"The contexts, each `<name>@<version>` of the version of the context that the binding meant, sorted by name and each name once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"proposed_entry\": {\n      \"description\": \"The signed part of a `v5.Proposed` event: a version of a claim proposed, where it came in from and what it binds.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"claim\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"proposed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"claim\": {\n          \"description\": \"The version proposed.\",\n          \"$ref\": \"#/$defs/claim\"\n        },\n        \"imported\": {\n          \"description\": \"Where it came in from, for a version that an import proposes.\",\n          \"$ref\": \"#/$defs/imported\"\n        },\n        \"attach\": {\n          \"description\": \"What it binds; absent where it binds the whole system.\",\n          \"$ref\": \"#/$defs/attach\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Proposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A version proposed, of any kind\",\n  \"description\": \"An agent or a person proposed a version of a claim of any kind, a relationship among them. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1765584000,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-5\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"checkout-is-a-customer-of-payments\\\",\\\"kind\\\":\\\"relationship\\\",\\\"version\\\":\\\"6d2a9c41e7b5\\\",\\\"base\\\":null,\\\"statement\\\":\\\"Payments serves the payments that checkout asks for, and plans each change of them with checkout.\\\",\\\"body\\\":null,\\\"source\\\":[\\\"each-payment-is-taken-once@3b8e1f0c6a27\\\"],\\\"upstream\\\":\\\"payments@9c4e2a7b1d03\\\",\\\"downstream\\\":\\\"checkout@51f7d3e8a2c6\\\",\\\"pattern\\\":\\\"customer_supplier\\\",\\\"terms\\\":[{\\\"term\\\":\\\"payment@e4a09b6c3f18\\\",\\\"side\\\":\\\"upstream\\\"}]},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
