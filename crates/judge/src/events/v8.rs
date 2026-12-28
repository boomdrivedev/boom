// Written by `weir schema gen` from version 8 of the store's schema. Do not edit it by hand.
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
///A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present. A claim of the kind `context` may hold its `testing_tier` and its `planning_tier`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Claim {
    ///The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub answers: ::std::vec::Vec<Answer>,
    ///The version it amends, or null or absent for a first version.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base: ::std::option::Option<::std::string::String>,
    ///The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none. An example's body holds one fenced block, which is the example.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<::std::string::String>,
    ///The version of another claim that forced this one, `<name>@<version>`, which a revision names.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cause: ::std::option::Option<::std::string::String>,
    ///For a decision, the claims it changes, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub changes: ::std::vec::Vec<::std::string::String>,
    ///Its history, where it comes in as history.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history: ::std::option::Option<History>,
    ///For a narrative, the fingerprint of each image of its body, in the order of the body, each one time. For an example, the fingerprint of the picture that Boom drew from its diagram's text. No version of another kind names images.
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
    ///For a context, its planning tier, which decides whether a plan comes before a build, and whether a person reads it: `none` is no plan, `auto` a plan that no person has to read, and `manual` a plan that a person reads first. It is set by itself, and never comes from the testing tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest planning tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a planning tier.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub planning_tier: ::std::option::Option<ClaimPlanningTier>,
    ///For a relationship, how its two contexts relate: its pattern, its two equals or its two sides, and the terms that cross it. Boom writes it for each claim of the kind `relationship` and for no other, and holds both (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub relationship: ::std::option::Option<Relationship>,
    ///For a term, the old words that it replaces, each one time, in lowercase.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub replaces: ::std::vec::Vec<::std::string::String>,
    ///Its scenarios: a version in the old form has one at least, and a version in the new form has none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub scenarios: ::std::vec::Vec<::std::string::String>,
    ///The claims it rests on, each `<name>@<version>`, in the order given; for a relationship, the claims that hold it.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub source: ::std::vec::Vec<::std::string::String>,
    ///The claim in one line; a narrative's or an outline's title; for a relationship, why its two contexts relate so; for an example, what it shows.
    pub statement: ::std::string::String,
    ///The accepted versions of other claims that this version supersedes, each with its reason, in the order given. An invariant, a decision or an assumption supersedes claims of any of those three kinds. Absent where it supersedes none. It names no claim twice, which Boom holds, and the accept of this version takes each of them out of force or none (`boom-supersede-retires-an-accepted-claim`).
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub supersedes: ::std::vec::Vec<Supersession>,
    ///For a context, its testing tier, which decides what each gate asks. It is set by itself, and never comes from the planning tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest testing tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a testing tier.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub testing_tier: ::std::option::Option<ClaimTestingTier>,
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
    #[serde(rename = "example")]
    Example,
}
///For a context, its planning tier, which decides whether a plan comes before a build, and whether a person reads it: `none` is no plan, `auto` a plan that no person has to read, and `manual` a plan that a person reads first. It is set by itself, and never comes from the testing tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest planning tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a planning tier.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClaimPlanningTier {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}
///For a context, its testing tier, which decides what each gate asks. It is set by itself, and never comes from the planning tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest testing tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a testing tier.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ClaimTestingTier {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "critical")]
    Critical,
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
///A term that crosses a relationship, by its version, and the context that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Crossing {
    ///The context that defines the term, `<name>@<version>`. Boom holds that it is one of the relationship's two contexts.
    pub context: ::std::string::String,
    ///The term's version, `<name>@<version>`.
    pub term: ::std::string::String,
}
///The terms that cross a relationship, each with the context that defines it, in the order given; written only where one crosses (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Crossings(pub ::std::vec::Vec<Crossing>);
impl ::std::ops::Deref for Crossings {
    type Target = ::std::vec::Vec<Crossing>;
    fn deref(&self) -> &::std::vec::Vec<Crossing> {
        &self.0
    }
}
impl ::std::convert::From<Crossings> for ::std::vec::Vec<Crossing> {
    fn from(value: Crossings) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<Crossing>> for Crossings {
    fn from(value: ::std::vec::Vec<Crossing>) -> Self {
        Self(value)
    }
}
///A person took one or more accepted versions of claims of any kind out of force by one signed act, all of them or none, with a reason and nothing in their place. A person's key signs it. Its `signed` holds the entry that `shared.schema.json#/$defs/deprecated_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.Deprecated")]
pub struct Deprecated {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v8.Deprecated` event: a person's act that takes one or more accepted versions of claims out of force, with one reason and nothing in their place.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeprecatedEntry {
    ///The act.
    pub act: DeprecatedEntryAct,
    pub actor: DeprecatedEntryActor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: DeprecatedEntryFormat,
    ///How far its signer had read.
    pub read_up_to: ReadUpTo,
    ///Why, one line.
    pub reason: ::std::string::String,
    ///The rule set it was written under, by which boom judges it.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none before.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The accepted versions that the act takes out of force, of claims of any kind, in the order the person named them. It takes each of them or none, and names none twice, which Boom holds. Nothing takes their place.
    pub versions: ::std::vec::Vec<Named>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeprecatedEntryAct {
    #[serde(rename = "deprecated")]
    Deprecated,
}
///The person who made it. No agent deprecates a claim.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeprecatedEntryActor {
    ///The person's name.
    pub person: ::std::string::String,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeprecatedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///The downstream side of a relationship: the context that the changes reach, and its roles (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DownstreamSide {
    ///The context, `<name>@<version>` of the version of the context that it meant.
    pub context: ::std::string::String,
    ///How the side takes what reaches it, one role at least: `customer` has its needs planned for, `conformist` takes the upstream model as it is, and `anticorruption_layer` translates it into its own. Boom holds that no role repeats, that a pattern of this side is among its roles, and that a customer and supplier names `customer`.
    pub roles: ::std::vec::Vec<DownstreamSideRolesItem>,
}
///`DownstreamSideRolesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DownstreamSideRolesItem {
    #[serde(rename = "customer")]
    Customer,
    #[serde(rename = "conformist")]
    Conformist,
    #[serde(rename = "anticorruption_layer")]
    AnticorruptionLayer,
}
///The two contexts of a partnership or a shared kernel, which join as equals with no direction, each `<name>@<version>` of the version of the context that it meant. Boom sorts them by name, and holds that they differ (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Equals(pub ::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for Equals {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Equals> for ::std::vec::Vec<::std::string::String> {
    fn from(value: Equals) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for Equals {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self(value)
    }
}
///A file that an entry names, by its fingerprint, and its size.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct File {
    ///The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.
    pub fingerprint: ::std::string::String,
    ///The file's size in bytes.
    pub size: i64,
}
///Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image, an example's picture, the file of a repository's own library of mockups or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.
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
///A version, by its claim's name and its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Named {
    ///The claim's name, kebab case.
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
///An agent or a person proposed a version of a claim of any kind. A claim of the kind `relationship` names two equals, or an upstream and a downstream side with the roles of each, and the terms that cross it with the context that defines each, in `relationship`. A claim of the kind `example` shows one thing, and may name its picture in `images`. A claim of the kind `context` may hold its `testing_tier` and its `planning_tier`. A claim may supersede one or more accepted claims, each with its reason, in `supersedes`. Where a flume place proposed the version, its entry carries the place's correlation id in `correlation`, one opaque value, apart from its origin. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.Proposed")]
pub struct Proposed {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v8.Proposed` event: a version of a claim proposed, where it came in from, what it binds, and its correlation id.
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
///How two contexts relate, by one pattern of domain-driven design. A partnership or a shared kernel names two equals in `contexts`, and each other pattern an `upstream` and a `downstream` side with the roles of each. Boom holds that the two contexts differ and stand, and that the relationship binds the repositories of both (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "pattern")]
pub enum Relationship {
    #[serde(rename = "partnership")]
    Partnership {
        ///The two contexts, as equals.
        contexts: Equals,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
    },
    #[serde(rename = "shared_kernel")]
    SharedKernel {
        ///The two contexts, as equals.
        contexts: Equals,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
    },
    #[serde(rename = "customer_supplier")]
    CustomerSupplier {
        ///The side that the changes reach.
        downstream: DownstreamSide,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
        ///The side whose changes reach the other.
        upstream: UpstreamSide,
    },
    #[serde(rename = "conformist")]
    Conformist {
        ///The side that the changes reach.
        downstream: DownstreamSide,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
        ///The side whose changes reach the other.
        upstream: UpstreamSide,
    },
    #[serde(rename = "anticorruption_layer")]
    AnticorruptionLayer {
        ///The side that the changes reach.
        downstream: DownstreamSide,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
        ///The side whose changes reach the other.
        upstream: UpstreamSide,
    },
    #[serde(rename = "open_host_service")]
    OpenHostService {
        ///The side that the changes reach.
        downstream: DownstreamSide,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
        ///The side whose changes reach the other.
        upstream: UpstreamSide,
    },
    #[serde(rename = "published_language")]
    PublishedLanguage {
        ///The side that the changes reach.
        downstream: DownstreamSide,
        ///The terms that cross it; absent where none does.
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        terms: ::std::option::Option<Crossings>,
        ///The side whose changes reach the other.
        upstream: UpstreamSide,
    },
}
///An owner registered a repository, or set its settings: its name, its remote, whether a session gets its claims when it starts, the teams whose members accept its claims, or none, and the library that draws the repository's mockups, where the owner set one. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v8.RepositorySet")]
pub struct RepositorySet {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v8.RepositorySet` event: a repository's settings, set by an owner, with the library that draws its mockups.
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
    ///The library that draws the repository's mockups: the name of one that Boom ships, such as `kumo` or `shadcn`, or the fingerprint of the repository's own file, the SHA-256 of its bytes. Absent where the owner set none, and Kumo then draws them.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mockups: ::std::option::Option<::std::string::String>,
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
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v8.Proposed`, a claim of the kind `example` among them, `repository_set_entry` for `v8.RepositorySet`, and `deprecated_entry` for `v8.Deprecated`.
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
    ///Why, one line.
    pub reason: ::std::string::String,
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
///The upstream side of a relationship: the context whose changes reach the other, and its roles (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UpstreamSide {
    ///The context, `<name>@<version>` of the version of the context that it meant.
    pub context: ::std::string::String,
    ///What the side does for the other: `supplier` plans for its customer, `open_host_service` is one way in for each context downstream, and `published_language` is the words that cross. It is empty where the side offers none of them. Boom holds that no role repeats, that a pattern of this side is among its roles, and that a customer and supplier names `supplier`.
    pub roles: ::std::vec::Vec<UpstreamSideRolesItem>,
}
///`UpstreamSideRolesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum UpstreamSideRolesItem {
    #[serde(rename = "supplier")]
    Supplier,
    #[serde(rename = "open_host_service")]
    OpenHostService,
    #[serde(rename = "published_language")]
    PublishedLanguage,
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
                "planning_tier",
                <::std::option::Option<
                    ClaimPlanningTier,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "relationship",
                <::std::option::Option<
                    Relationship,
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
                <::std::vec::Vec<
                    Supersession,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "testing_tier",
                <::std::option::Option<
                    ClaimTestingTier,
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
            "example",
        ])
    }
}
impl ::livestore_schema::SchemaType for ClaimPlanningTier {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["none", "auto", "manual"])
    }
}
impl ::livestore_schema::SchemaType for ClaimTestingTier {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["low", "standard", "critical"])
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
            (
                "context",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("term", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Crossings {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<Crossing> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for DeprecatedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <DeprecatedEntryAct as ::livestore_schema::SchemaType>::schema()),
            (
                "actor",
                <DeprecatedEntryActor as ::livestore_schema::SchemaType>::schema(),
            ),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <DeprecatedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            ("read_up_to", <ReadUpTo as ::livestore_schema::SchemaType>::schema()),
            (
                "reason",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("rules", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "signers_last_act",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "versions",
                <::std::vec::Vec<Named> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeprecatedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["deprecated"])
    }
}
impl ::livestore_schema::SchemaType for DeprecatedEntryActor {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "person",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DeprecatedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for DownstreamSide {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "context",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "roles",
                <::std::vec::Vec<
                    DownstreamSideRolesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for DownstreamSideRolesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "customer",
            "conformist",
            "anticorruption_layer",
        ])
    }
}
impl ::livestore_schema::SchemaType for Equals {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Relationship {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("pattern", ::livestore_schema::value_schema::literal("partnership")),
                ("contexts", <Equals as ::livestore_schema::SchemaType>::schema()),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("pattern", ::livestore_schema::value_schema::literal("shared_kernel")),
                ("contexts", <Equals as ::livestore_schema::SchemaType>::schema()),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                (
                    "pattern",
                    ::livestore_schema::value_schema::literal("customer_supplier"),
                ),
                (
                    "downstream",
                    <DownstreamSide as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("upstream", <UpstreamSide as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("pattern", ::livestore_schema::value_schema::literal("conformist")),
                (
                    "downstream",
                    <DownstreamSide as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("upstream", <UpstreamSide as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                (
                    "pattern",
                    ::livestore_schema::value_schema::literal("anticorruption_layer"),
                ),
                (
                    "downstream",
                    <DownstreamSide as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("upstream", <UpstreamSide as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                (
                    "pattern",
                    ::livestore_schema::value_schema::literal("open_host_service"),
                ),
                (
                    "downstream",
                    <DownstreamSide as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("upstream", <UpstreamSide as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                (
                    "pattern",
                    ::livestore_schema::value_schema::literal("published_language"),
                ),
                (
                    "downstream",
                    <DownstreamSide as ::livestore_schema::SchemaType>::schema(),
                ),
                (
                    "terms",
                    <::std::option::Option<
                        Crossings,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("upstream", <UpstreamSide as ::livestore_schema::SchemaType>::schema()),
            ]),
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
                "mockups",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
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
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Team {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for UpstreamSide {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "context",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "roles",
                <::std::vec::Vec<
                    UpstreamSideRolesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for UpstreamSideRolesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "supplier",
            "open_host_service",
            "published_language",
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 8,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 8's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, the signed part of a version of a claim, with its relationship and its correlation, the signed part of a repository's settings, with a team, and the signed part of a deprecation, with a version by its claim's name. Version 8 holds a version of a claim of any kind, `v8.Proposed`: one of the kind `relationship` names two equals, or an upstream and a downstream side with the roles of each, and each term that crosses with the context that defines it, and one of the kind `example` shows one thing, and may name its picture. One of the kind `context` may hold its testing tier and its planning tier. It also holds a repository's settings, `v8.RepositorySet`, whose signed part `repository_set_entry` describes, with the library that draws the repository's mockups, and a person's deprecation of accepted claims, `v8.Deprecated`, whose signed part `deprecated_entry` describes, with nothing in their place. Every other event of the store is an earlier version's.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v8.Proposed`, a claim of the kind `example` among them, `repository_set_entry` for `v8.RepositorySet`, and `deprecated_entry` for `v8.Deprecated`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image, an example's picture, the file of a repository's own library of mockups or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"supersession\": {\n      \"description\": \"The accepted version of another claim that a version supersedes, and why.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"claim\", \"reason\"],\n      \"properties\": {\n        \"claim\": {\n          \"description\": \"The version it supersedes, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"reason\": {\n          \"description\": \"Why, one line.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"answer\": {\n      \"description\": \"A note that a version of a claim answers, and its answer.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"note\", \"words\"],\n      \"properties\": {\n        \"note\": {\n          \"description\": \"The note's name, 12 hexadecimal characters.\",\n          \"type\": \"string\"\n        },\n        \"words\": {\n          \"description\": \"The answer, one line.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"history\": {\n      \"description\": \"What an imported record's file said of it where it no longer holds, and the claim that succeeded it. A version with a history is accepted as history and never stands.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"status\"],\n      \"properties\": {\n        \"status\": {\n          \"description\": \"Superseded, deprecated or rejected.\",\n          \"type\": \"string\",\n          \"enum\": [\"superseded\", \"deprecated\", \"rejected\"]\n        },\n        \"by\": {\n          \"description\": \"The successor's name, or null.\",\n          \"type\": [\"string\", \"null\"]\n        }\n      }\n    },\n    \"origin\": {\n      \"description\": \"Where a version came from: a file that boom keeps by its fingerprint, or a file in a commit of a repository. It names one of `file` and `git`, and no other. The run of work that made a version is its entry's `correlation`, apart from its origin.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"file\": {\n          \"description\": \"A file that boom keeps by the fingerprint of its bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"name\", \"fingerprint\"],\n          \"properties\": {\n            \"name\": {\n              \"description\": \"The file's name, with no folder.\",\n              \"type\": \"string\"\n            },\n            \"fingerprint\": {\n              \"description\": \"The SHA-256 of its bytes, 64 hexadecimal characters.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"git\": {\n          \"description\": \"A file in a commit, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"commit\", \"path\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"commit\": {\n              \"description\": \"The commit's full name, 40 hexadecimal characters.\",\n              \"type\": \"string\"\n            },\n            \"path\": {\n              \"description\": \"The file's path in the commit, relative.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"claim\": {\n      \"description\": \"A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present. A claim of the kind `context` may hold its `testing_tier` and its `planning_tier`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"kind\", \"version\", \"statement\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"kind\": {\n          \"description\": \"The claim's kind, fixed with its name at its first proposal.\",\n          \"type\": \"string\",\n          \"enum\": [\"invariant\", \"decision\", \"assumption\", \"term\", \"context\", \"narrative\", \"outline\", \"relationship\", \"example\"]\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"statement\": {\n          \"description\": \"The claim in one line; a narrative's or an outline's title; for a relationship, why its two contexts relate so; for an example, what it shows.\",\n          \"type\": \"string\"\n        },\n        \"scenarios\": {\n          \"description\": \"Its scenarios: a version in the old form has one at least, and a version in the new form has none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none. An example's body holds one fenced block, which is the example.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"images\": {\n          \"description\": \"For a narrative, the fingerprint of each image of its body, in the order of the body, each one time. For an example, the fingerprint of the picture that Boom drew from its diagram's text. No version of another kind names images.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"replaces\": {\n          \"description\": \"For a term, the old words that it replaces, each one time, in lowercase.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"paths\": {\n          \"description\": \"For a context, the globs that it owns, each `<repository>:<pattern>`, sorted.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"history\": {\n          \"description\": \"Its history, where it comes in as history.\",\n          \"$ref\": \"#/$defs/history\"\n        },\n        \"source\": {\n          \"description\": \"The claims it rests on, each `<name>@<version>`, in the order given; for a relationship, the claims that hold it.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"changes\": {\n          \"description\": \"For a decision, the claims it changes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"origin\": {\n          \"description\": \"The files and the commits it came from, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/origin\"\n          }\n        },\n        \"intents\": {\n          \"description\": \"The intent versions it came from, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"includes\": {\n          \"description\": \"For a narrative, the claims it includes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"answers\": {\n          \"description\": \"The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/answer\"\n          }\n        },\n        \"view\": {\n          \"description\": \"For an outline, the view that it computes.\",\n          \"type\": \"string\"\n        },\n        \"narratives\": {\n          \"description\": \"For an outline, the narratives it holds, each `<name>@<version>`, in order.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"cause\": {\n          \"description\": \"The version of another claim that forced this one, `<name>@<version>`, which a revision names.\",\n          \"type\": \"string\"\n        },\n        \"supersedes\": {\n          \"description\": \"The accepted versions of other claims that this version supersedes, each with its reason, in the order given. An invariant, a decision or an assumption supersedes claims of any of those three kinds. Absent where it supersedes none. It names no claim twice, which Boom holds, and the accept of this version takes each of them out of force or none (`boom-supersede-retires-an-accepted-claim`).\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/supersession\"\n          }\n        },\n        \"relationship\": {\n          \"description\": \"For a relationship, how its two contexts relate: its pattern, its two equals or its two sides, and the terms that cross it. Boom writes it for each claim of the kind `relationship` and for no other, and holds both (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n          \"$ref\": \"#/$defs/relationship\"\n        },\n        \"testing_tier\": {\n          \"description\": \"For a context, its testing tier, which decides what each gate asks. It is set by itself, and never comes from the planning tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest testing tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a testing tier.\",\n          \"type\": \"string\",\n          \"enum\": [\"low\", \"standard\", \"critical\"]\n        },\n        \"planning_tier\": {\n          \"description\": \"For a context, its planning tier, which decides whether a plan comes before a build, and whether a person reads it: `none` is no plan, `auto` a plan that no person has to read, and `manual` a plan that a person reads first. It is set by itself, and never comes from the testing tier. Absent where the context gives none, and the policy file's tier for the path then counts for that context: the strictest of the file's patterns that match the path, or else its default. A path takes the strictest planning tier that its contexts and the file's patterns that match it give (`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`). No version of another kind names a planning tier.\",\n          \"type\": \"string\",\n          \"enum\": [\"none\", \"auto\", \"manual\"]\n        }\n      }\n    },\n    \"relationship\": {\n      \"description\": \"How two contexts relate, by one pattern of domain-driven design. A partnership or a shared kernel names two equals in `contexts`, and each other pattern an `upstream` and a `downstream` side with the roles of each. Boom holds that the two contexts differ and stand, and that the relationship binds the repositories of both (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"contexts\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"Two equals whose teams plan their changes together.\",\n              \"type\": \"string\",\n              \"const\": \"partnership\"\n            },\n            \"contexts\": {\n              \"description\": \"The two contexts, as equals.\",\n              \"$ref\": \"#/$defs/equals\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"contexts\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"Two equals that own a part of the model together and change it only together.\",\n              \"type\": \"string\",\n              \"const\": \"shared_kernel\"\n            },\n            \"contexts\": {\n              \"description\": \"The two contexts, as equals.\",\n              \"$ref\": \"#/$defs/equals\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"upstream\", \"downstream\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"The upstream team plans for the needs of the downstream team.\",\n              \"type\": \"string\",\n              \"const\": \"customer_supplier\"\n            },\n            \"upstream\": {\n              \"description\": \"The side whose changes reach the other.\",\n              \"$ref\": \"#/$defs/upstream_side\"\n            },\n            \"downstream\": {\n              \"description\": \"The side that the changes reach.\",\n              \"$ref\": \"#/$defs/downstream_side\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"upstream\", \"downstream\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"The downstream side takes the upstream model as it is.\",\n              \"type\": \"string\",\n              \"const\": \"conformist\"\n            },\n            \"upstream\": {\n              \"description\": \"The side whose changes reach the other.\",\n              \"$ref\": \"#/$defs/upstream_side\"\n            },\n            \"downstream\": {\n              \"description\": \"The side that the changes reach.\",\n              \"$ref\": \"#/$defs/downstream_side\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"upstream\", \"downstream\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"The downstream side translates the upstream model into its own.\",\n              \"type\": \"string\",\n              \"const\": \"anticorruption_layer\"\n            },\n            \"upstream\": {\n              \"description\": \"The side whose changes reach the other.\",\n              \"$ref\": \"#/$defs/upstream_side\"\n            },\n            \"downstream\": {\n              \"description\": \"The side that the changes reach.\",\n              \"$ref\": \"#/$defs/downstream_side\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"upstream\", \"downstream\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"The upstream side offers one way in for each context downstream.\",\n              \"type\": \"string\",\n              \"const\": \"open_host_service\"\n            },\n            \"upstream\": {\n              \"description\": \"The side whose changes reach the other.\",\n              \"$ref\": \"#/$defs/upstream_side\"\n            },\n            \"downstream\": {\n              \"description\": \"The side that the changes reach.\",\n              \"$ref\": \"#/$defs/downstream_side\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"pattern\", \"upstream\", \"downstream\"],\n          \"properties\": {\n            \"pattern\": {\n              \"description\": \"The upstream side publishes the words that cross.\",\n              \"type\": \"string\",\n              \"const\": \"published_language\"\n            },\n            \"upstream\": {\n              \"description\": \"The side whose changes reach the other.\",\n              \"$ref\": \"#/$defs/upstream_side\"\n            },\n            \"downstream\": {\n              \"description\": \"The side that the changes reach.\",\n              \"$ref\": \"#/$defs/downstream_side\"\n            },\n            \"terms\": {\n              \"description\": \"The terms that cross it; absent where none does.\",\n              \"$ref\": \"#/$defs/crossings\"\n            }\n          }\n        }\n      ]\n    },\n    \"equals\": {\n      \"description\": \"The two contexts of a partnership or a shared kernel, which join as equals with no direction, each `<name>@<version>` of the version of the context that it meant. Boom sorts them by name, and holds that they differ (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"array\",\n      \"minItems\": 2,\n      \"maxItems\": 2,\n      \"items\": {\n        \"type\": \"string\"\n      }\n    },\n    \"upstream_side\": {\n      \"description\": \"The upstream side of a relationship: the context whose changes reach the other, and its roles (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"context\", \"roles\"],\n      \"properties\": {\n        \"context\": {\n          \"description\": \"The context, `<name>@<version>` of the version of the context that it meant.\",\n          \"type\": \"string\"\n        },\n        \"roles\": {\n          \"description\": \"What the side does for the other: `supplier` plans for its customer, `open_host_service` is one way in for each context downstream, and `published_language` is the words that cross. It is empty where the side offers none of them. Boom holds that no role repeats, that a pattern of this side is among its roles, and that a customer and supplier names `supplier`.\",\n          \"type\": \"array\",\n          \"maxItems\": 3,\n          \"items\": {\n            \"type\": \"string\",\n            \"enum\": [\"supplier\", \"open_host_service\", \"published_language\"]\n          }\n        }\n      }\n    },\n    \"downstream_side\": {\n      \"description\": \"The downstream side of a relationship: the context that the changes reach, and its roles (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"context\", \"roles\"],\n      \"properties\": {\n        \"context\": {\n          \"description\": \"The context, `<name>@<version>` of the version of the context that it meant.\",\n          \"type\": \"string\"\n        },\n        \"roles\": {\n          \"description\": \"How the side takes what reaches it, one role at least: `customer` has its needs planned for, `conformist` takes the upstream model as it is, and `anticorruption_layer` translates it into its own. Boom holds that no role repeats, that a pattern of this side is among its roles, and that a customer and supplier names `customer`.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"maxItems\": 3,\n          \"items\": {\n            \"type\": \"string\",\n            \"enum\": [\"customer\", \"conformist\", \"anticorruption_layer\"]\n          }\n        }\n      }\n    },\n    \"crossings\": {\n      \"description\": \"The terms that cross a relationship, each with the context that defines it, in the order given; written only where one crosses (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"#/$defs/crossing\"\n      }\n    },\n    \"crossing\": {\n      \"description\": \"A term that crosses a relationship, by its version, and the context that defines it (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"term\", \"context\"],\n      \"properties\": {\n        \"term\": {\n          \"description\": \"The term's version, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"context\": {\n          \"description\": \"The context that defines the term, `<name>@<version>`. Boom holds that it is one of the relationship's two contexts.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"imported\": {\n      \"description\": \"Where an imported version came from: the repository, the file and what the file said of it. It is no part of the version's fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"from\", \"form\", \"deciders\", \"drafted\"],\n      \"properties\": {\n        \"repository\": {\n          \"description\": \"The repository that the import names.\",\n          \"type\": \"string\"\n        },\n        \"from\": {\n          \"description\": \"The file's name, `0003-amounts-in-cents.md` or `core.md`.\",\n          \"type\": \"string\"\n        },\n        \"form\": {\n          \"description\": \"The file's form: a MADR decision record, or a rules page.\",\n          \"type\": \"string\",\n          \"enum\": [\"madr\", \"rules\"]\n        },\n        \"legacy\": {\n          \"description\": \"The record's number, `0003`, or the rule's id, `core.1`; null or absent for an unnumbered record.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"status\": {\n          \"description\": \"The file's status as written, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"date\": {\n          \"description\": \"The file's date, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"deciders\": {\n          \"description\": \"The file's decision-makers.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"section\": {\n          \"description\": \"A rule's `###` heading, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"drafted\": {\n          \"description\": \"Whether an agent drafted its scenarios at import: true only of an old entry.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"attach\": {\n      \"description\": \"What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"repositories\": {\n          \"description\": \"The repositories, each kebab case, sorted and each once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"contexts\": {\n          \"description\": \"The contexts, each `<name>@<version>` of the version of the context that the binding meant, sorted by name and each name once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"correlation\": {\n      \"description\": \"The correlation id of the run of work that proposed a version: one opaque value, which flume makes when it launches a place, apart from the version's origin. Two versions with one value were proposed by one run of work, and nothing else is read from it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 128\n    },\n    \"proposed_entry\": {\n      \"description\": \"The signed part of a `v8.Proposed` event: a version of a claim proposed, where it came in from, what it binds, and its correlation id.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"claim\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"proposed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"claim\": {\n          \"description\": \"The version proposed.\",\n          \"$ref\": \"#/$defs/claim\"\n        },\n        \"imported\": {\n          \"description\": \"Where it came in from, for a version that an import proposes.\",\n          \"$ref\": \"#/$defs/imported\"\n        },\n        \"attach\": {\n          \"description\": \"What it binds; absent where it binds the whole system.\",\n          \"$ref\": \"#/$defs/attach\"\n        },\n        \"correlation\": {\n          \"description\": \"The correlation id of the run of work that proposed it; absent where none did, as for a version that a person proposes.\",\n          \"$ref\": \"#/$defs/correlation\"\n        }\n      }\n    },\n    \"team\": {\n      \"description\": \"A team of the account: `@` and its name as the account's ledger writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^@[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"repository_set_entry\": {\n      \"description\": \"The signed part of a `v8.RepositorySet` event: a repository's settings, set by an owner, with the library that draws its mockups.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"actor\",\n        \"name\",\n        \"remote\",\n        \"session\",\n        \"approvers\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"repository\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The repository's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"remote\": {\n          \"description\": \"Its remote in one form, its host and its path.\",\n          \"type\": \"string\"\n        },\n        \"session\": {\n          \"description\": \"Whether a session in it gets its claims when it starts.\",\n          \"type\": \"boolean\"\n        },\n        \"approvers\": {\n          \"description\": \"The teams whose members accept the repository's claims, each `@<name>`, or empty where it names none, so that each member whose role carries the accept permission accepts them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/team\"\n          }\n        },\n        \"mockups\": {\n          \"description\": \"The library that draws the repository's mockups: the name of one that Boom ships, such as `kumo` or `shadcn`, or the fingerprint of the repository's own file, the SHA-256 of its bytes. Absent where the owner set none, and Kumo then draws them.\",\n          \"type\": \"string\",\n          \"pattern\": \"^([a-z][a-z0-9-]{0,47}|[0-9a-f]{64})$\"\n        }\n      }\n    },\n    \"named\": {\n      \"description\": \"A version, by its claim's name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"deprecated_entry\": {\n      \"description\": \"The signed part of a `v8.Deprecated` event: a person's act that takes one or more accepted versions of claims out of force, with one reason and nothing in their place.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"versions\",\n        \"reason\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"deprecated\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"The person who made it. No agent deprecates a claim.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"person\"],\n          \"properties\": {\n            \"person\": {\n              \"description\": \"The person's name.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none before.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"versions\": {\n          \"description\": \"The accepted versions that the act takes out of force, of claims of any kind, in the order the person named them. It takes each of them or none, and names none twice, which Boom holds. Nothing takes their place.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        },\n        \"reason\": {\n          \"description\": \"Why, one line.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Deprecated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions deprecated\",\n  \"description\": \"A person took one or more accepted versions of claims of any kind out of force by one signed act, all of them or none, with a reason and nothing in their place. A person's key signs it. Its `signed` holds the entry that `shared.schema.json#/$defs/deprecated_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"deprecated\\\",\\\"at\\\":1766361960,\\\"rules\\\":11,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"versions\\\":[{\\\"name\\\":\\\"checkout-and-the-shop-kernel-share-money\\\",\\\"version\\\":\\\"b05e7d3a9c42\\\"}],\\\"reason\\\":\\\"The two teams became one.\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgrNhG94BoenObRS0wFt1dSqht2c\\nOpHp5d4yP/fPiAvGUAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEDTj+AXt4jaYhAOqxVkbPN6YU3u0yG18H92Cj9BqAmiA9UKpxL48/wt7OY5+i2two\\nLKKjicrdMy023Nb2OwEVgB\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"deprecated\\\",\\\"at\\\":1766362020,\\\"rules\\\":11,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"versions\\\":[{\\\"name\\\":\\\"catalog\\\",\\\"version\\\":\\\"2f6a8c0e4b17\\\"},{\\\"name\\\":\\\"price\\\",\\\"version\\\":\\\"c81d4f6a0e35\\\"},{\\\"name\\\":\\\"checkout-conforms-to-catalogs-prices\\\",\\\"version\\\":\\\"4e9b0d7c2a16\\\"}],\\\"reason\\\":\\\"The shop buys its catalog from a supplier now.\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgrNhG94BoenObRS0wFt1dSqht2c\\nOpHp5d4yP/fPiAvGUAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEDTj+AXt4jaYhAOqxVkbPN6YU3u0yG18H92Cj9BqAmiA9UKpxL48/wt7OY5+i2two\\nLKKjicrdMy023Nb2OwEVgB\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Proposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A version proposed, with its relationship's equals or sides\",\n  \"description\": \"An agent or a person proposed a version of a claim of any kind. A claim of the kind `relationship` names two equals, or an upstream and a downstream side with the roles of each, and the terms that cross it with the context that defines each, in `relationship`. A claim of the kind `example` shows one thing, and may name its picture in `images`. A claim of the kind `context` may hold its `testing_tier` and its `planning_tier`. A claim may supersede one or more accepted claims, each with its reason, in `supersedes`. Where a flume place proposed the version, its entry carries the place's correlation id in `correlation`, one opaque value, apart from its origin. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361600,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"flume place elaboration--the-shops-contexts, propose stage, session 4b7d20e6\\\"}},\\\"correlation\\\":\\\"8c1f5a9e3b7d42069e4c7a1b5d8f0e36\\\",\\\"claim\\\":{\\\"name\\\":\\\"checkout-conforms-to-catalogs-prices\\\",\\\"kind\\\":\\\"relationship\\\",\\\"version\\\":\\\"4e9b0d7c2a16\\\",\\\"base\\\":null,\\\"statement\\\":\\\"Catalog publishes each price in one way for every context, and checkout charges it as published.\\\",\\\"body\\\":null,\\\"source\\\":[\\\"checkout-charges-the-published-price@7a3c5e1f9b20\\\"],\\\"relationship\\\":{\\\"pattern\\\":\\\"open_host_service\\\",\\\"upstream\\\":{\\\"context\\\":\\\"catalog@2f6a8c0e4b17\\\",\\\"roles\\\":[\\\"open_host_service\\\",\\\"published_language\\\"]},\\\"downstream\\\":{\\\"context\\\":\\\"checkout@51f7d3e8a2c6\\\",\\\"roles\\\":[\\\"conformist\\\"]},\\\"terms\\\":[{\\\"term\\\":\\\"price@c81d4f6a0e35\\\",\\\"context\\\":\\\"catalog@2f6a8c0e4b17\\\"}]}},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361660,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-8\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"checkout-and-the-shop-kernel-share-money\\\",\\\"kind\\\":\\\"relationship\\\",\\\"version\\\":\\\"b05e7d3a9c42\\\",\\\"base\\\":null,\\\"statement\\\":\\\"Checkout and the shop kernel own the words for money and customers together, and change them only together.\\\",\\\"body\\\":null,\\\"relationship\\\":{\\\"pattern\\\":\\\"shared_kernel\\\",\\\"contexts\\\":[\\\"checkout@51f7d3e8a2c6\\\",\\\"shop-kernel@0d9e6b3f7a58\\\"],\\\"terms\\\":[{\\\"term\\\":\\\"money@a2f70c5e8d14\\\",\\\"context\\\":\\\"shop-kernel@0d9e6b3f7a58\\\"},{\\\"term\\\":\\\"customer@6e1b9d4c3f07\\\",\\\"context\\\":\\\"shop-kernel@0d9e6b3f7a58\\\"}]}},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361720,\\\"rules\\\":10,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-8\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"a-price-is-held-in-cents\\\",\\\"kind\\\":\\\"decision\\\",\\\"version\\\":\\\"f3c8a1d6e950\\\",\\\"base\\\":null,\\\"statement\\\":\\\"A price is held as a whole number of cents.\\\",\\\"body\\\":null,\\\"origin\\\":[{\\\"git\\\":{\\\"repository\\\":\\\"shop\\\",\\\"commit\\\":\\\"3d9e1a7c5b2f4e6d8a0c1b3e5f7a9d2c4e6b8f01\\\",\\\"path\\\":\\\"design/prices.md\\\"}}]},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361780,\\\"rules\\\":11,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-8\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"a-refund-goes-back-through-payments\\\",\\\"kind\\\":\\\"example\\\",\\\"version\\\":\\\"9d40c7e2b815\\\",\\\"base\\\":null,\\\"statement\\\":\\\"How a charge and its refund pass between orders and payments.\\\",\\\"body\\\":\\\"89161192b1f2c49e5914b5fae2c470ff60cf97d9b6b60593c2018dc3a84577e1\\\",\\\"images\\\":[\\\"2346383793aba1ba8473e53b24dd530b0417a310b4d2e2710fa362a9a176d92b\\\"]},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [\n        {\n          \"fingerprint\": \"89161192b1f2c49e5914b5fae2c470ff60cf97d9b6b60593c2018dc3a84577e1\",\n          \"bytes\": \"YGBgZDIKb3JkZXJzOiBPcmRlcnMKcGF5bWVudHM6IFBheW1lbnRzCm9yZGVycyAtPiBwYXltZW50czogY2hhcmdlCnBheW1lbnRzIC0+IG9yZGVyczogcmVmdW5kCmBgYAo=\"\n        }\n      ],\n      \"files\": [\n        {\n          \"fingerprint\": \"2346383793aba1ba8473e53b24dd530b0417a310b4d2e2710fa362a9a176d92b\",\n          \"size\": 4096\n        }\n      ]\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361840,\\\"rules\\\":11,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-8\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"payments\\\",\\\"kind\\\":\\\"context\\\",\\\"version\\\":\\\"009eda12381d\\\",\\\"base\\\":null,\\\"statement\\\":\\\"Payments charges a customer's card and refunds it.\\\",\\\"body\\\":null,\\\"paths\\\":[\\\"shop:src/payments/**\\\"],\\\"testing_tier\\\":\\\"critical\\\",\\\"planning_tier\\\":\\\"manual\\\"},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1766361900,\\\"rules\\\":11,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-8\\\"}},\\\"claim\\\":{\\\"name\\\":\\\"refund-within-payment\\\",\\\"kind\\\":\\\"invariant\\\",\\\"version\\\":\\\"2191cdb625f6\\\",\\\"base\\\":\\\"5d1c3b2a9f8e\\\",\\\"statement\\\":\\\"A refund is never more than what is left of its payment.\\\",\\\"body\\\":null,\\\"supersedes\\\":[{\\\"claim\\\":\\\"no-refund-over-the-total@c9eb54c4520d\\\",\\\"reason\\\":\\\"It follows from this one.\\\"},{\\\"claim\\\":\\\"a-refund-names-its-payment@3f2a9c1d7e4b\\\",\\\"reason\\\":\\\"The payment bounds the refund, so each refund names it.\\\"}]},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"]}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "RepositorySet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A repository set\",\n  \"description\": \"An owner registered a repository, or set its settings: its name, its remote, whether a session gets its claims when it starts, the teams whose members accept its claims, or none, and the library that draws the repository's mockups, where the owner set one. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"repository\\\",\\\"at\\\":1765411320,\\\"rules\\\":11,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":1,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"shop\\\",\\\"remote\\\":\\\"github.com/example/shop\\\",\\\"session\\\":true,\\\"approvers\\\":[\\\"@design\\\"],\\\"mockups\\\":\\\"shadcn\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgrNhG94BoenObRS0wFt1dSqht2c\\nOpHp5d4yP/fPiAvGUAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEDTj+AXt4jaYhAOqxVkbPN6YU3u0yG18H92Cj9BqAmiA9UKpxL48/wt7OY5+i2two\\nLKKjicrdMy023Nb2OwEVgB\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"repository\\\",\\\"at\\\":1765411320,\\\"rules\\\":11,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":1,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"shop\\\",\\\"remote\\\":\\\"github.com/example/shop\\\",\\\"session\\\":true,\\\"approvers\\\":[\\\"@design\\\"],\\\"mockups\\\":\\\"6f53a1908595c98251af6a8e80d9dc5d84222d16e858224b39e5d4e49205b1dc\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgrNhG94BoenObRS0wFt1dSqht2c\\nOpHp5d4yP/fPiAvGUAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEBFY28GexkfSmmeFHDyd4nO3KnuPJ69KixLltvV9hHY036VaZ++NDlmRk7AvU1SxN\\nE5KPgyratGUNDtg03W63oM\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": [\n        {\n          \"fingerprint\": \"6f53a1908595c98251af6a8e80d9dc5d84222d16e858224b39e5d4e49205b1dc\",\n          \"size\": 187342\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
