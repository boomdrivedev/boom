// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A person accepted one or more versions, by one signed act. Its `signed` holds the entry that `shared.schema.json#/$defs/accepted_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Accepted")]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Accepted` event: a person's accept of one or more versions. An accept of one version names it by `name` and `version`, and of several by `versions`, never both.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AcceptedEntry {
    ///The act.
    pub act: AcceptedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: AcceptedEntryFormat,
    ///The claim's name, where the accept names one version, with `version`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version, where the accept names one version, with `name`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
    ///The versions, where the accept names two or more, in the order the person named them.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub versions: ::std::vec::Vec<Named>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AcceptedEntryAct {
    #[serde(rename = "accepted")]
    Accepted,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AcceptedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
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
///An entry of a type that another tool owns, `<tool>.<type>`, judged by its form, its actor and its links. Its `signed` holds the entry that `shared.schema.json#/$defs/appended_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Appended")]
#[serde(deny_unknown_fields)]
pub struct Appended {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Appended` event: an entry of a type that another tool owns, which boom judges by its form, its actor and its links.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AppendedEntry {
    ///Its type, `<tool>.<type>`: two kebab names joined by a dot, the tool's first, and a tool other than boom.
    pub act: ::std::string::String,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///One JSON object, as written, which boom never reads: a map of any values.
    pub content: ::std::collections::BTreeMap<::std::string::String, ContentValue>,
    ///The format of every entry.
    pub format: AppendedEntryFormat,
    ///The act hashes of the entries it links, each once, in the order given.
    pub links: ::std::vec::Vec<::std::string::String>,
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
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AppendedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A person approved a plan by the SHA-256 of its document, with the accepted claims that it covers and the entries that it links. Its `signed` holds the entry that `shared.schema.json#/$defs/approved_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Approved")]
#[serde(deny_unknown_fields)]
pub struct Approved {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Approved` event: a person's approval of a plan by the SHA-256 of its document, the entries it links, its outputs and the claims it covers.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ApprovedEntry {
    ///The act.
    pub act: ApprovedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///Each claim it covers, `<name>@<version>`.
    pub covers: ::std::vec::Vec<::std::string::String>,
    ///The format of every entry.
    pub format: ApprovedEntryFormat,
    ///The act hashes of the entries it links, each once: the entry that proposed each version it covers, then each entry the plan took in.
    pub links: ::std::vec::Vec<::std::string::String>,
    ///Each output, `git:<repository>@<commit>:<path>`.
    pub outputs: ::std::vec::Vec<::std::string::String>,
    ///The SHA-256 of the plan document's bytes, 64 lowercase hexadecimal characters.
    pub plan: ::std::string::String,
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
pub enum ApprovedEntryAct {
    #[serde(rename = "approved")]
    Approved,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ApprovedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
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
///A version of a change record: the change, its base, the approval of its plan, its unit and its bolt, the claims it covers and its files.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Change {
    ///The act hash of the `approved` entry of its plan.
    pub approval: ::std::string::String,
    ///The version it amends; null or absent for a first version.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base: ::std::option::Option<::std::string::String>,
    ///The bolt's name in the approved plan.
    pub bolt: ::std::string::String,
    ///The claims it covers, each `<name>@<version>`.
    pub covers: ::std::vec::Vec<::std::string::String>,
    ///The files of the change's folder, sorted by path.
    pub files: ::std::vec::Vec<ChangeFile>,
    ///The change's name, kebab case.
    pub name: ::std::string::String,
    ///The repository of the change, kebab case.
    pub repository: ::std::string::String,
    ///The unit's name in the approved plan.
    pub unit: ::std::string::String,
    ///The version: the first 12 hexadecimal characters of the fingerprint of the rest.
    pub version: ::std::string::String,
}
///A file of a change's folder, by its path in the folder and the SHA-256 of its bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ChangeFile {
    ///Its path in the change's folder, with `/` between its parts.
    pub path: ::std::string::String,
    ///The SHA-256 of its bytes, 64 hexadecimal characters.
    pub sha256: ::std::string::String,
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
    ///Its history, where it comes in as history.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history: ::std::option::Option<History>,
    ///For a narrative, the fingerprint of each image of its body, in the order of the body, each one time.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub images: ::std::vec::Vec<::std::string::String>,
    ///For a narrative, the claims it includes, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub includes: ::std::vec::Vec<::std::string::String>,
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
    ///For a term, the old words that it replaces, each one time, in lowercase.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub replaces: ::std::vec::Vec<::std::string::String>,
    ///Its scenarios: a version in the old form has one at least, and a version in the new form has none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub scenarios: ::std::vec::Vec<::std::string::String>,
    ///The claims it rests on, each `<name>@<version>`, in the order given.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub source: ::std::vec::Vec<::std::string::String>,
    ///The claim in one line; a narrative's or an outline's title.
    pub statement: ::std::string::String,
    ///The accepted version of another claim that this version supersedes, with its reason.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub supersedes: ::std::option::Option<Supersession>,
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
}
///A value in the content of another tool's entry: any JSON value.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ContentValue(pub ::serde_json::Value);
impl ::std::ops::Deref for ContentValue {
    type Target = ::serde_json::Value;
    fn deref(&self) -> &::serde_json::Value {
        &self.0
    }
}
impl ::std::convert::From<ContentValue> for ::serde_json::Value {
    fn from(value: ContentValue) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Value> for ContentValue {
    fn from(value: ::serde_json::Value) -> Self {
        Self(value)
    }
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
///An owner added a security key to a registered person, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_added_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.KeyAdded")]
#[serde(deny_unknown_fields)]
pub struct KeyAdded {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.KeyAdded` event: a key added to a registered person, by an owner's act signed by their key. It counts from rule set 8.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct KeyAddedEntry {
    ///The act.
    pub act: KeyAddedEntryAct,
    ///Who made it: an owner.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: KeyAddedEntryFormat,
    ///The key, an OpenSSH public key line with no comment.
    pub key: ::std::string::String,
    ///The name of the person whose key it adds, kebab case.
    pub person: ::std::string::String,
    ///How far its signer had read.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. A key's add counts from rule set 8.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum KeyAddedEntryAct {
    #[serde(rename = "key_added")]
    KeyAdded,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum KeyAddedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///An owner removed a key from a person who holds another, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_removed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.KeyRemoved")]
#[serde(deny_unknown_fields)]
pub struct KeyRemoved {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.KeyRemoved` event: a key removed from a person, by an owner's act signed by their key. It counts from rule set 8.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct KeyRemovedEntry {
    ///The act.
    pub act: KeyRemovedEntryAct,
    ///Who made it: an owner.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: KeyRemovedEntryFormat,
    ///The key, an OpenSSH public key line with no comment.
    pub key: ::std::string::String,
    ///The name of the person whose key it removes, kebab case.
    pub person: ::std::string::String,
    ///How far its signer had read.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. A key's removal counts from rule set 8.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum KeyRemovedEntryAct {
    #[serde(rename = "key_removed")]
    KeyRemoved,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum KeyRemovedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A version, by its claim's name and its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Named {
    ///The claim's name, kebab case.
    pub name: ::std::string::String,
    ///The version.
    pub version: ::std::string::String,
}
///A person wrote a note on a paragraph of a version of a claim, signed by their key: a paragraph of a narrative's body under rule set 4 and before, and from rule set 5 the statement, paragraph 0, or a paragraph of the body of a version of any claim, with the words selected in it where the note holds them. Its `signed` holds the entry that `shared.schema.json#/$defs/noted_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Noted")]
#[serde(deny_unknown_fields)]
pub struct Noted {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Noted` event: a person's note on one paragraph of a version of a claim, its statement as paragraph 0 or a paragraph of its body, with the words selected in it where it holds them. Under rule set 4 and before, a note is on a paragraph of a narrative's body and holds no selected words; from rule set 5, it is on a version of any claim, may name paragraph 0 and may hold `selected`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NotedEntry {
    ///The act.
    pub act: NotedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The paragraph's fingerprint: the first 12 hexadecimal characters of the SHA-256 of its bytes in the body, or of the statement's bytes for paragraph 0.
    pub fingerprint: ::std::string::String,
    ///The format of every entry.
    pub format: NotedEntryFormat,
    ///The claim's name.
    pub name: ::std::string::String,
    ///The paragraph's number: 0 for the statement, from rule set 5, and the paragraphs of the body from 1.
    pub paragraph: i64,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///From rule set 5, the words that the person selected in the paragraph, with the words of the paragraph before and after them, so that a reader finds them again; absent where the note is on the whole paragraph.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub selected: ::std::option::Option<Selected>,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version.
    pub version: ::std::string::String,
    ///The note's words.
    pub words: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NotedEntryAct {
    #[serde(rename = "noted")]
    Noted,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NotedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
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
///An agent or a person proposed a version of a claim. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Proposed")]
#[serde(deny_unknown_fields)]
pub struct Proposed {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Proposed` event: a version of a claim proposed, where it came in from and what it binds.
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
///An agent recorded a version of a change record, linking its approval. The event lists the change's files that the entry names first. Its `signed` holds the entry that `shared.schema.json#/$defs/recorded_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Recorded")]
#[serde(deny_unknown_fields)]
pub struct Recorded {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Recorded` event: an agent's record of a version of a change record.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RecordedEntry {
    ///The act.
    pub act: RecordedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The version of the change record.
    pub change: Change,
    ///The format of every entry.
    pub format: RecordedEntryFormat,
    ///The commit that the change's folder came from, `git:<repository>@<commit>:<path>`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub origin: ::std::option::Option<::std::string::String>,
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
pub enum RecordedEntryAct {
    #[serde(rename = "recorded")]
    Recorded,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RecordedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///An owner registered a person and their key, or a store's first entry registered its first owner, signed by the key it registers. Its `signed` holds the entry that `shared.schema.json#/$defs/registered_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Registered")]
#[serde(deny_unknown_fields)]
pub struct Registered {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Registered` event: a person registered with their key, an owner or not.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RegisteredEntry {
    ///The act.
    pub act: RegisteredEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: RegisteredEntryFormat,
    ///Their public key, an OpenSSH public key line.
    pub key: ::std::string::String,
    ///Whether they are an owner.
    pub owner: bool,
    ///The person's name, kebab case.
    pub person: ::std::string::String,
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
pub enum RegisteredEntryAct {
    #[serde(rename = "registered")]
    Registered,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RegisteredEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A person rejected one or more versions, with a reason, by one signed act: from rule set 4, a send back with the notes that it leaves open, or a drop. Its `signed` holds the entry that `shared.schema.json#/$defs/rejected_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Rejected")]
#[serde(deny_unknown_fields)]
pub struct Rejected {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Rejected` event: a person's reject of one or more versions, with one reason. A reject of one version names it by `name` and `version`, and of several by `versions`, never both. From rule set 4, a reject may say its `round`, a send back or a drop, and a send back names its `notes`: `notes` comes only with `round` `send_back`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RejectedEntry {
    ///The act.
    pub act: RejectedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: RejectedEntryFormat,
    ///The claim's name, where the reject names one version, with `version`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///The names of the notes that a send back names, in the order written; only with `round` `send_back`, from rule set 4, and absent where it names none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub notes: ::std::vec::Vec<::std::string::String>,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///Why: empty for a send back that names a note, or a drop, that gives none, from rule set 4.
    pub reason: ::std::string::String,
    ///From rule set 4, how the reject ends the person's round: `send_back` with the open notes, or `drop`. A reject with no `round` says neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub round: ::std::option::Option<RejectedEntryRound>,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version, where the reject names one version, with `name`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
    ///The versions, where the reject names two or more, in the order the person named them.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub versions: ::std::vec::Vec<Named>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RejectedEntryAct {
    #[serde(rename = "rejected")]
    Rejected,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RejectedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///From rule set 4, how the reject ends the person's round: `send_back` with the open notes, or `drop`. A reject with no `round` says neither.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RejectedEntryRound {
    #[serde(rename = "send_back")]
    SendBack,
    #[serde(rename = "drop")]
    Drop,
}
///An owner registered a repository, or set its settings: its name, its remote and whether a session gets its claims when it starts. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RepositorySet")]
#[serde(deny_unknown_fields)]
pub struct RepositorySet {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.RepositorySet` event: a repository's settings, set by an owner.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RepositorySetEntry {
    ///The act.
    pub act: RepositorySetEntryAct,
    ///Who made it.
    pub actor: Actor,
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
///The words selected in a paragraph, and the words of the paragraph before and after them, which joined are in the paragraph's words, each run of white space one space.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Selected {
    ///The words of the paragraph after the selected words, with the space before them, 32 characters or fewer.
    pub after: ::std::string::String,
    ///The words of the paragraph before the selected words, with the space after them, 32 characters or fewer.
    pub before: ::std::string::String,
    ///The selected words.
    pub words: ::std::string::String,
}
///A person sent each of their notes not yet sent, with their name and no signature. Its `signed` holds the entry that `shared.schema.json#/$defs/sent_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Sent")]
#[serde(deny_unknown_fields)]
pub struct Sent {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Sent` event: a person's send of their notes not yet sent, each by its name, from rule set 6. It carries the person's name and no signature, names no `read_up_to` and no `signers_last_act`, and changes no claim.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SentEntry {
    ///The act.
    pub act: SentEntryAct,
    ///Who made it: the person whose notes it sends.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: SentEntryFormat,
    ///The names of the notes that it sends, each the person's own and not yet sent, in the order written.
    pub notes: ::std::vec::Vec<::std::string::String>,
    ///The rule set it was written under, by which boom judges it. A send counts from rule set 6.
    pub rules: i64,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SentEntryAct {
    #[serde(rename = "sent")]
    Sent,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SentEntryFormat {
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
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v1.Proposed`, `repository_set_entry` for `v1.RepositorySet`.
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
///The author of proposed versions withdrew them, with a reason and no signature. Its `signed` holds the entry that `shared.schema.json#/$defs/withdrawn_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Withdrawn")]
#[serde(deny_unknown_fields)]
pub struct Withdrawn {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v1.Withdrawn` event: proposed versions withdrawn by their author, with one reason.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct WithdrawnEntry {
    ///The act.
    pub act: WithdrawnEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: WithdrawnEntryFormat,
    ///For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///Why.
    pub reason: ::std::string::String,
    ///The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rules: ::std::option::Option<i64>,
    ///For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The versions, in the order the author named them.
    pub versions: ::std::vec::Vec<Named>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WithdrawnEntryAct {
    #[serde(rename = "withdrawn")]
    Withdrawn,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WithdrawnEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
impl ::livestore_schema::SchemaType for AcceptedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <AcceptedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <AcceptedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::option::Option<
                    ::std::string::String,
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
            (
                "version",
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
impl ::livestore_schema::SchemaType for AcceptedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["accepted"])
    }
}
impl ::livestore_schema::SchemaType for AcceptedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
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
impl ::livestore_schema::SchemaType for AppendedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "content",
                <::std::collections::BTreeMap<
                    ::std::string::String,
                    ContentValue,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "format",
                <AppendedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "links",
                <::std::vec::Vec<
                    ::std::string::String,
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
impl ::livestore_schema::SchemaType for AppendedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for ApprovedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <ApprovedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "covers",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "format",
                <ApprovedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "links",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "outputs",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "plan",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for ApprovedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["approved"])
    }
}
impl ::livestore_schema::SchemaType for ApprovedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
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
impl ::livestore_schema::SchemaType for Change {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "approval",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "base",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "bolt",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "covers",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "files",
                <::std::vec::Vec<ChangeFile> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unit",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for ChangeFile {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "path",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "sha256",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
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
        ])
    }
}
impl ::livestore_schema::SchemaType for ContentValue {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::serde_json::Value as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for KeyAddedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <KeyAddedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <KeyAddedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            ("key", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "person",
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
        ])
    }
}
impl ::livestore_schema::SchemaType for KeyAddedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["key_added"])
    }
}
impl ::livestore_schema::SchemaType for KeyAddedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for KeyRemovedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <KeyRemovedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <KeyRemovedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            ("key", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "person",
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
        ])
    }
}
impl ::livestore_schema::SchemaType for KeyRemovedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["key_removed"])
    }
}
impl ::livestore_schema::SchemaType for KeyRemovedEntryFormat {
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
impl ::livestore_schema::SchemaType for NotedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <NotedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "fingerprint",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("format", <NotedEntryFormat as ::livestore_schema::SchemaType>::schema()),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("paragraph", <i64 as ::livestore_schema::SchemaType>::schema()),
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
                "selected",
                <::std::option::Option<
                    Selected,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "signers_last_act",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for NotedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["noted"])
    }
}
impl ::livestore_schema::SchemaType for NotedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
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
impl ::livestore_schema::SchemaType for RecordedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <RecordedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("change", <Change as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <RecordedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "origin",
                <::std::option::Option<
                    ::std::string::String,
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
impl ::livestore_schema::SchemaType for RecordedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["recorded"])
    }
}
impl ::livestore_schema::SchemaType for RecordedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for RegisteredEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <RegisteredEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <RegisteredEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            ("key", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            ("owner", <bool as ::livestore_schema::SchemaType>::schema()),
            (
                "person",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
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
impl ::livestore_schema::SchemaType for RegisteredEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["registered"])
    }
}
impl ::livestore_schema::SchemaType for RegisteredEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for RejectedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <RejectedEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <RejectedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "notes",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "read_up_to",
                <::std::option::Option<
                    ReadUpTo,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "reason",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "round",
                <::std::option::Option<
                    RejectedEntryRound,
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
            (
                "version",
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
impl ::livestore_schema::SchemaType for RejectedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rejected"])
    }
}
impl ::livestore_schema::SchemaType for RejectedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for RejectedEntryRound {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["send_back", "drop"])
    }
}
impl ::livestore_schema::SchemaType for RepositorySetEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <RepositorySetEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Selected {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "after",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "before",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for SentEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <SentEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            ("format", <SentEntryFormat as ::livestore_schema::SchemaType>::schema()),
            (
                "notes",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("rules", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for SentEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["sent"])
    }
}
impl ::livestore_schema::SchemaType for SentEntryFormat {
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
impl ::livestore_schema::SchemaType for WithdrawnEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("act", <WithdrawnEntryAct as ::livestore_schema::SchemaType>::schema()),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <WithdrawnEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "read_up_to",
                <::std::option::Option<
                    ReadUpTo,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "reason",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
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
            (
                "versions",
                <::std::vec::Vec<Named> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for WithdrawnEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["withdrawn"])
    }
}
impl ::livestore_schema::SchemaType for WithdrawnEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 1's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, and the files that it names first.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `proposed_entry` for `v1.Proposed`, `repository_set_entry` for `v1.RepositorySet`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"named\": {\n      \"description\": \"A version, by its claim's name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"supersession\": {\n      \"description\": \"The accepted version of another claim that a version supersedes, and why.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"claim\"],\n      \"properties\": {\n        \"claim\": {\n          \"description\": \"The version it supersedes, `<name>@<version>`.\",\n          \"type\": \"string\"\n        },\n        \"reason\": {\n          \"description\": \"Why, one line; written only where given.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"answer\": {\n      \"description\": \"A note that a version of a claim answers, and its answer.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"note\", \"words\"],\n      \"properties\": {\n        \"note\": {\n          \"description\": \"The note's name, 12 hexadecimal characters.\",\n          \"type\": \"string\"\n        },\n        \"words\": {\n          \"description\": \"The answer, one line.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"history\": {\n      \"description\": \"What an imported record's file said of it where it no longer holds, and the claim that succeeded it. A version with a history is accepted as history and never stands.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"status\"],\n      \"properties\": {\n        \"status\": {\n          \"description\": \"Superseded, deprecated or rejected.\",\n          \"type\": \"string\",\n          \"enum\": [\"superseded\", \"deprecated\", \"rejected\"]\n        },\n        \"by\": {\n          \"description\": \"The successor's name, or null.\",\n          \"type\": [\"string\", \"null\"]\n        }\n      }\n    },\n    \"origin\": {\n      \"description\": \"Where a version came from: a file that boom keeps by its fingerprint, a file in a commit of a repository, or the elaboration that made it. It names one of `file`, `git` and `elaboration`, and no other.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"file\": {\n          \"description\": \"A file that boom keeps by the fingerprint of its bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"name\", \"fingerprint\"],\n          \"properties\": {\n            \"name\": {\n              \"description\": \"The file's name, with no folder.\",\n              \"type\": \"string\"\n            },\n            \"fingerprint\": {\n              \"description\": \"The SHA-256 of its bytes, 64 hexadecimal characters.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"git\": {\n          \"description\": \"A file in a commit, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"commit\", \"path\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"commit\": {\n              \"description\": \"The commit's full name, 40 hexadecimal characters.\",\n              \"type\": \"string\"\n            },\n            \"path\": {\n              \"description\": \"The file's path in the commit, relative.\",\n              \"type\": \"string\"\n            }\n          }\n        },\n        \"elaboration\": {\n          \"description\": \"The elaboration that the version came from, `elaboration:<repository>/<name>`.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"repository\", \"name\"],\n          \"properties\": {\n            \"repository\": {\n              \"description\": \"The repository, as boom names repositories.\",\n              \"type\": \"string\"\n            },\n            \"name\": {\n              \"description\": \"The elaboration's name in its repository.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"claim\": {\n      \"description\": \"A version of a claim, as a proposal holds it. Each list is written only where it names one, and each field that may be left out only where present.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"kind\", \"version\", \"statement\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"kind\": {\n          \"description\": \"The claim's kind, fixed with its name at its first proposal.\",\n          \"type\": \"string\",\n          \"enum\": [\"invariant\", \"decision\", \"assumption\", \"term\", \"context\", \"narrative\", \"outline\"]\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"statement\": {\n          \"description\": \"The claim in one line; a narrative's or an outline's title.\",\n          \"type\": \"string\"\n        },\n        \"scenarios\": {\n          \"description\": \"Its scenarios: a version in the old form has one at least, and a version in the new form has none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of its body, which an event carries in `blobs`, or null or absent where it has none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"images\": {\n          \"description\": \"For a narrative, the fingerprint of each image of its body, in the order of the body, each one time.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"replaces\": {\n          \"description\": \"For a term, the old words that it replaces, each one time, in lowercase.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"paths\": {\n          \"description\": \"For a context, the globs that it owns, each `<repository>:<pattern>`, sorted.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"history\": {\n          \"description\": \"Its history, where it comes in as history.\",\n          \"$ref\": \"#/$defs/history\"\n        },\n        \"source\": {\n          \"description\": \"The claims it rests on, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"changes\": {\n          \"description\": \"For a decision, the claims it changes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"origin\": {\n          \"description\": \"The files, the commits and the elaborations it came from, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/origin\"\n          }\n        },\n        \"includes\": {\n          \"description\": \"For a narrative, the claims it includes, each `<name>@<version>`, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"answers\": {\n          \"description\": \"The notes that this version answers, each with its answer, in the order given: of a narrative under rule set 4 and before, and of a version of any claim from rule set 5.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/answer\"\n          }\n        },\n        \"view\": {\n          \"description\": \"For an outline, the view that it computes.\",\n          \"type\": \"string\"\n        },\n        \"narratives\": {\n          \"description\": \"For an outline, the narratives it holds, each `<name>@<version>`, in order.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"cause\": {\n          \"description\": \"The version of another claim that forced this one, `<name>@<version>`, which a revision names.\",\n          \"type\": \"string\"\n        },\n        \"supersedes\": {\n          \"description\": \"The accepted version of another claim that this version supersedes, with its reason.\",\n          \"$ref\": \"#/$defs/supersession\"\n        }\n      }\n    },\n    \"imported\": {\n      \"description\": \"Where an imported version came from: the repository, the file and what the file said of it. It is no part of the version's fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"from\", \"form\", \"deciders\", \"drafted\"],\n      \"properties\": {\n        \"repository\": {\n          \"description\": \"The repository that the import names.\",\n          \"type\": \"string\"\n        },\n        \"from\": {\n          \"description\": \"The file's name, `0003-amounts-in-cents.md` or `core.md`.\",\n          \"type\": \"string\"\n        },\n        \"form\": {\n          \"description\": \"The file's form: a MADR decision record, or a rules page.\",\n          \"type\": \"string\",\n          \"enum\": [\"madr\", \"rules\"]\n        },\n        \"legacy\": {\n          \"description\": \"The record's number, `0003`, or the rule's id, `core.1`; null or absent for an unnumbered record.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"status\": {\n          \"description\": \"The file's status as written, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"date\": {\n          \"description\": \"The file's date, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"deciders\": {\n          \"description\": \"The file's decision-makers.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"section\": {\n          \"description\": \"A rule's `###` heading, or null or absent.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"drafted\": {\n          \"description\": \"Whether an agent drafted its scenarios at import: true only of an old entry.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"attach\": {\n      \"description\": \"What a proposed version binds: its repositories and its contexts, each written only where it names one. A proposal with no attach binds the whole system.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"repositories\": {\n          \"description\": \"The repositories, each kebab case, sorted and each once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"contexts\": {\n          \"description\": \"The contexts, each `<name>@<version>` of the version of the context that the binding meant, sorted by name and each name once.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"change_file\": {\n      \"description\": \"A file of a change's folder, by its path in the folder and the SHA-256 of its bytes.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"path\", \"sha256\"],\n      \"properties\": {\n        \"path\": {\n          \"description\": \"Its path in the change's folder, with `/` between its parts.\",\n          \"type\": \"string\"\n        },\n        \"sha256\": {\n          \"description\": \"The SHA-256 of its bytes, 64 hexadecimal characters.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"change\": {\n      \"description\": \"A version of a change record: the change, its base, the approval of its plan, its unit and its bolt, the claims it covers and its files.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"name\", \"version\", \"approval\", \"unit\", \"bolt\", \"covers\", \"files\"],\n      \"properties\": {\n        \"repository\": {\n          \"description\": \"The repository of the change, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"name\": {\n          \"description\": \"The change's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"version\": {\n          \"description\": \"The version: the first 12 hexadecimal characters of the fingerprint of the rest.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends; null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"approval\": {\n          \"description\": \"The act hash of the `approved` entry of its plan.\",\n          \"type\": \"string\"\n        },\n        \"unit\": {\n          \"description\": \"The unit's name in the approved plan.\",\n          \"type\": \"string\"\n        },\n        \"bolt\": {\n          \"description\": \"The bolt's name in the approved plan.\",\n          \"type\": \"string\"\n        },\n        \"covers\": {\n          \"description\": \"The claims it covers, each `<name>@<version>`.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"files\": {\n          \"description\": \"The files of the change's folder, sorted by path.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/change_file\"\n          }\n        }\n      }\n    },\n    \"registered_entry\": {\n      \"description\": \"The signed part of a `v1.Registered` event: a person registered with their key, an owner or not.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"person\", \"key\", \"owner\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"registered\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The person's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"Their public key, an OpenSSH public key line.\",\n          \"type\": \"string\"\n        },\n        \"owner\": {\n          \"description\": \"Whether they are an owner.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"key_added_entry\": {\n      \"description\": \"The signed part of a `v1.KeyAdded` event: a key added to a registered person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_added\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's add counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it adds, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"key_removed_entry\": {\n      \"description\": \"The signed part of a `v1.KeyRemoved` event: a key removed from a person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_removed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's removal counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it removes, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"proposed_entry\": {\n      \"description\": \"The signed part of a `v1.Proposed` event: a version of a claim proposed, where it came in from and what it binds.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"claim\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"proposed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"claim\": {\n          \"description\": \"The version proposed.\",\n          \"$ref\": \"#/$defs/claim\"\n        },\n        \"imported\": {\n          \"description\": \"Where it came in from, for a version that an import proposes.\",\n          \"$ref\": \"#/$defs/imported\"\n        },\n        \"attach\": {\n          \"description\": \"What it binds; absent where it binds the whole system.\",\n          \"$ref\": \"#/$defs/attach\"\n        }\n      }\n    },\n    \"accepted_entry\": {\n      \"description\": \"The signed part of a `v1.Accepted` event: a person's accept of one or more versions. An accept of one version names it by `name` and `version`, and of several by `versions`, never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"accepted\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The claim's name, where the accept names one version, with `version`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version, where the accept names one version, with `name`.\",\n          \"type\": \"string\"\n        },\n        \"versions\": {\n          \"description\": \"The versions, where the accept names two or more, in the order the person named them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        }\n      }\n    },\n    \"repository_set_entry\": {\n      \"description\": \"The signed part of a `v1.RepositorySet` event: a repository's settings, set by an owner.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"name\", \"remote\", \"session\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"repository\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The repository's name, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"remote\": {\n          \"description\": \"Its remote in one form, its host and its path.\",\n          \"type\": \"string\"\n        },\n        \"session\": {\n          \"description\": \"Whether a session in it gets its claims when it starts.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"rejected_entry\": {\n      \"description\": \"The signed part of a `v1.Rejected` event: a person's reject of one or more versions, with one reason. A reject of one version names it by `name` and `version`, and of several by `versions`, never both. From rule set 4, a reject may say its `round`, a send back or a drop, and a send back names its `notes`: `notes` comes only with `round` `send_back`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"reason\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"rejected\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The claim's name, where the reject names one version, with `version`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version, where the reject names one version, with `name`.\",\n          \"type\": \"string\"\n        },\n        \"versions\": {\n          \"description\": \"The versions, where the reject names two or more, in the order the person named them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        },\n        \"reason\": {\n          \"description\": \"Why: empty for a send back that names a note, or a drop, that gives none, from rule set 4.\",\n          \"type\": \"string\"\n        },\n        \"round\": {\n          \"description\": \"From rule set 4, how the reject ends the person's round: `send_back` with the open notes, or `drop`. A reject with no `round` says neither.\",\n          \"type\": \"string\",\n          \"enum\": [\"send_back\", \"drop\"]\n        },\n        \"notes\": {\n          \"description\": \"The names of the notes that a send back names, in the order written; only with `round` `send_back`, from rule set 4, and absent where it names none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[0-9a-f]{12}$\"\n          }\n        }\n      }\n    },\n    \"withdrawn_entry\": {\n      \"description\": \"The signed part of a `v1.Withdrawn` event: proposed versions withdrawn by their author, with one reason.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"versions\", \"reason\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"withdrawn\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"versions\": {\n          \"description\": \"The versions, in the order the author named them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        },\n        \"reason\": {\n          \"description\": \"Why.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"noted_entry\": {\n      \"description\": \"The signed part of a `v1.Noted` event: a person's note on one paragraph of a version of a claim, its statement as paragraph 0 or a paragraph of its body, with the words selected in it where it holds them. Under rule set 4 and before, a note is on a paragraph of a narrative's body and holds no selected words; from rule set 5, it is on a version of any claim, may name paragraph 0 and may hold `selected`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"actor\",\n        \"name\",\n        \"version\",\n        \"paragraph\",\n        \"fingerprint\",\n        \"words\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"noted\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The claim's name.\",\n          \"type\": \"string\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        },\n        \"paragraph\": {\n          \"description\": \"The paragraph's number: 0 for the statement, from rule set 5, and the paragraphs of the body from 1.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"fingerprint\": {\n          \"description\": \"The paragraph's fingerprint: the first 12 hexadecimal characters of the SHA-256 of its bytes in the body, or of the statement's bytes for paragraph 0.\",\n          \"type\": \"string\"\n        },\n        \"words\": {\n          \"description\": \"The note's words.\",\n          \"type\": \"string\"\n        },\n        \"selected\": {\n          \"description\": \"From rule set 5, the words that the person selected in the paragraph, with the words of the paragraph before and after them, so that a reader finds them again; absent where the note is on the whole paragraph.\",\n          \"$ref\": \"#/$defs/selected\"\n        }\n      }\n    },\n    \"selected\": {\n      \"description\": \"The words selected in a paragraph, and the words of the paragraph before and after them, which joined are in the paragraph's words, each run of white space one space.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"words\", \"before\", \"after\"],\n      \"properties\": {\n        \"words\": {\n          \"description\": \"The selected words.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"before\": {\n          \"description\": \"The words of the paragraph before the selected words, with the space after them, 32 characters or fewer.\",\n          \"type\": \"string\",\n          \"maxLength\": 32\n        },\n        \"after\": {\n          \"description\": \"The words of the paragraph after the selected words, with the space before them, 32 characters or fewer.\",\n          \"type\": \"string\",\n          \"maxLength\": 32\n        }\n      }\n    },\n    \"sent_entry\": {\n      \"description\": \"The signed part of a `v1.Sent` event: a person's send of their notes not yet sent, each by its name, from rule set 6. It carries the person's name and no signature, names no `read_up_to` and no `signers_last_act`, and changes no claim.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"rules\", \"actor\", \"notes\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"sent\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A send counts from rule set 6.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose notes it sends.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"notes\": {\n          \"description\": \"The names of the notes that it sends, each the person's own and not yet sent, in the order written.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[0-9a-f]{12}$\"\n          }\n        }\n      }\n    },\n    \"approved_entry\": {\n      \"description\": \"The signed part of a `v1.Approved` event: a person's approval of a plan by the SHA-256 of its document, the entries it links, its outputs and the claims it covers.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"plan\", \"links\", \"outputs\", \"covers\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"approved\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"plan\": {\n          \"description\": \"The SHA-256 of the plan document's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"links\": {\n          \"description\": \"The act hashes of the entries it links, each once: the entry that proposed each version it covers, then each entry the plan took in.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[0-9a-f]{64}$\"\n          }\n        },\n        \"outputs\": {\n          \"description\": \"Each output, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        },\n        \"covers\": {\n          \"description\": \"Each claim it covers, `<name>@<version>`.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"recorded_entry\": {\n      \"description\": \"The signed part of a `v1.Recorded` event: an agent's record of a version of a change record.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"change\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"recorded\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"change\": {\n          \"description\": \"The version of the change record.\",\n          \"$ref\": \"#/$defs/change\"\n        },\n        \"origin\": {\n          \"description\": \"The commit that the change's folder came from, `git:<repository>@<commit>:<path>`.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"appended_entry\": {\n      \"description\": \"The signed part of a `v1.Appended` event: an entry of a type that another tool owns, which boom judges by its form, its actor and its links.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"links\", \"content\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"Its type, `<tool>.<type>`: two kebab names joined by a dot, the tool's first, and a tool other than boom.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*\\\\.[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"links\": {\n          \"description\": \"The act hashes of the entries it links, each once, in the order given.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[0-9a-f]{64}$\"\n          }\n        },\n        \"content\": {\n          \"description\": \"One JSON object, as written, which boom never reads: a map of any values.\",\n          \"type\": \"object\",\n          \"additionalProperties\": {\n            \"$ref\": \"#/$defs/content_value\"\n          }\n        }\n      }\n    },\n    \"content_value\": {\n      \"description\": \"A value in the content of another tool's entry: any JSON value.\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Accepted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions accepted\",\n  \"description\": \"A person accepted one or more versions, by one signed act. Its `signed` holds the entry that `shared.schema.json#/$defs/accepted_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"accepted\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":4,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"5d1c3b2a9f8e\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Appended",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Another tool's entry\",\n  \"description\": \"An entry of a type that another tool owns, `<tool>.<type>`, judged by its form, its actor and its links. Its `signed` holds the entry that `shared.schema.json#/$defs/appended_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"sluice.landed\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-1\\\"}},\\\"links\\\":[\\\"47eed130757ed895503509d0a8741471e4391a70542e61bd22f3f3ba48cab92e\\\"],\\\"content\\\":{\\\"bolt\\\":\\\"b-12\\\",\\\"revision\\\":\\\"9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b3a2f1e0d\\\"}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"planning.held\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"links\\\":[\\\"ef8401c06b2303f29655aceb54a31905084d34aa616fe9a77290d8c226c12b1c\\\"],\\\"content\\\":{\\\"reason\\\":\\\"waits on the cloud\\\"}}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Approved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A plan approved\",\n  \"description\": \"A person approved a plan by the SHA-256 of its document, with the accepted claims that it covers and the entries that it links. Its `signed` holds the entry that `shared.schema.json#/$defs/approved_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"approved\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":5,\\\"head\\\":\\\"2a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f70819\\\"},\\\"signers_last_act\\\":\\\"cd7e4ef345c9db5e218c4260deb77fa2072e592e24b2bca6c26959febaad8474\\\",\\\"plan\\\":\\\"8b7a6c5d4e3f2a1b0c9d8e7f6a5b4c3d2e1f0a9b8c7d6e5f4a3b2c1d0e9f8a7b\\\",\\\"links\\\":[\\\"a25c9b5d6edf2b6d1f4c36e51a04d4595620eea2862e000dc9c52887a98b748c\\\"],\\\"outputs\\\":[],\\\"covers\\\":[\\\"money-has-currency@5d1c3b2a9f8e\\\"]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "KeyAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A key added to a person\",\n  \"description\": \"An owner added a security key to a registered person, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_added_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"key_added\\\",\\\"at\\\":1763424600,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"person\\\":\\\"bo\\\",\\\"key\\\":\\\"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFkat3HrvP1tnLkJTRBlKK3Rpp1EwsH2J/CJ7Fi5xhrfn05qvw0EXAxpOjxorXyXynK+ZN70om/s0mPdmKkngPAAAAAMYm9vbS5leGFtcGxl\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQGHRViqyV8Ev3o\\ng2bfJCDlinaA/AR05xVrpW3RYT2Sc4+h4KBxmhTWUPBuF6hECV0Z4BGAGLusfX7ViTHiW1\\n7AIBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "KeyRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A key removed from a person\",\n  \"description\": \"An owner removed a key from a person who holds another, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_removed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"key_removed\\\",\\\"at\\\":1763424600,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"person\\\":\\\"bo\\\",\\\"key\\\":\\\"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIE5dw6ofRdfVqNUZsNMfszLjYqRtO43ol32D1uPybOUAAAABHNzaDo=\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIYcqtXzAzTahE\\nyGi85P7UQx2PZXqA7v1ZECDI8UEoDrJz55ltTCRbTmjCwnrPQH7PtXB3VE1Q6ZUM0upXz0\\nqAABAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Noted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A note written\",\n  \"description\": \"A person wrote a note on a paragraph of a version of a claim, signed by their key: a paragraph of a narrative's body under rule set 4 and before, and from rule set 5 the statement, paragraph 0, or a paragraph of the body of a version of any claim, with the words selected in it where the note holds them. Its `signed` holds the entry that `shared.schema.json#/$defs/noted_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"noted\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"1f2e3d4c5b6a79880716253443526170819a8b7c6d5e4f3a2b1c0d9e8f7a6b5c\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"boom-end-to-end\\\",\\\"version\\\":\\\"7a6b5c4d3e2f\\\",\\\"paragraph\\\":3,\\\"fingerprint\\\":\\\"0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d\\\",\\\"words\\\":\\\"Say what a drive is.\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Proposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A version proposed\",\n  \"description\": \"An agent or a person proposed a version of a claim. The event carries the body that the entry names first and lists the files that it names first. Its `signed` holds the entry that `shared.schema.json#/$defs/proposed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"proposed\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-1\\\"}},\\\"claim\\\":{\\\"kind\\\":\\\"invariant\\\",\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"5d1c3b2a9f8e\\\",\\\"statement\\\":\\\"Every amount names its currency.\\\",\\\"scenarios\\\":[],\\\"body\\\":\\\"ede6c1339ce8c60a177e40699f51d5e704bbd5f623c06793bb0bf39c2f05848a\\\"},\\\"attach\\\":{\\\"repositories\\\":[\\\"shop\\\"],\\\"contexts\\\":[]}}\",\n      \"signature\": null,\n      \"blobs\": [\n        {\n          \"fingerprint\": \"ede6c1339ce8c60a177e40699f51d5e704bbd5f623c06793bb0bf39c2f05848a\",\n          \"bytes\": \"IyBNb25leQoKQW4gYW1vdW50IGlzIGEgbnVtYmVyIGFuZCBhIGN1cnJlbmN5Lgo=\"\n        }\n      ],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Recorded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A change record's version recorded\",\n  \"description\": \"An agent recorded a version of a change record, linking its approval. The event lists the change's files that the entry names first. Its `signed` holds the entry that `shared.schema.json#/$defs/recorded_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"recorded\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-1\\\"}},\\\"change\\\":{\\\"repository\\\":\\\"boom\\\",\\\"name\\\":\\\"contexts-own-paths\\\",\\\"version\\\":\\\"3c2b1a0f9e8d\\\",\\\"base\\\":null,\\\"approval\\\":\\\"ef8401c06b2303f29655aceb54a31905084d34aa616fe9a77290d8c226c12b1c\\\",\\\"unit\\\":\\\"contexts\\\",\\\"bolt\\\":\\\"b-12\\\",\\\"covers\\\":[\\\"money-has-currency@5d1c3b2a9f8e\\\"],\\\"files\\\":[{\\\"path\\\":\\\"proposal.md\\\",\\\"sha256\\\":\\\"ede6c1339ce8c60a177e40699f51d5e704bbd5f623c06793bb0bf39c2f05848a\\\"}]}}\",\n      \"signature\": null,\n      \"blobs\": [\n        {\n          \"fingerprint\": \"ede6c1339ce8c60a177e40699f51d5e704bbd5f623c06793bb0bf39c2f05848a\",\n          \"bytes\": \"IyBNb25leQoKQW4gYW1vdW50IGlzIGEgbnVtYmVyIGFuZCBhIGN1cnJlbmN5Lgo=\"\n        }\n      ],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Registered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A person registered\",\n  \"description\": \"An owner registered a person and their key, or a store's first entry registered its first owner, signed by the key it registers. Its `signed` holds the entry that `shared.schema.json#/$defs/registered_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"registered\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":0,\\\"head\\\":\\\"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\\\"},\\\"signers_last_act\\\":null,\\\"person\\\":\\\"ada\\\",\\\"key\\\":\\\"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIqKFKLWXjWnLjbnfDrgZD7Vl5tYAI2CHLMRP+M3Ty7AAAAABHNzaDo=\\\",\\\"owner\\\":true}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Rejected",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions rejected\",\n  \"description\": \"A person rejected one or more versions, with a reason, by one signed act: from rule set 4, a send back with the notes that it leaves open, or a drop. Its `signed` holds the entry that `shared.schema.json#/$defs/rejected_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"rejected\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":4,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"5d1c3b2a9f8e\\\",\\\"reason\\\":\\\"An amount in cents names no currency.\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "RepositorySet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A repository set\",\n  \"description\": \"An owner registered a repository, or set its settings: its name, its remote and whether a session gets its claims when it starts. Its `signed` holds the entry that `shared.schema.json#/$defs/repository_set_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"repository\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":1,\\\"head\\\":\\\"4f1c0a7be2d9836c5a1e0f9b8d7c6a5b4e3f2a1d0c9b8a7f6e5d4c3b2a1f0e9d\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"shop\\\",\\\"remote\\\":\\\"github.com/example/shop\\\",\\\"session\\\":true}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgioo\\nUotZeNacuNud8OuBkPtWXm1gAjYIcsxE/4zdPLsAAAAEc3NoOgAAAARib29tAAAAAAAA\\nAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQK4m0Vd5\\nbOMJyTHNjQGcDqBkn2k9qDkkqlpm8JX1N5WvnV5O4bc6sQzT2YB7Uq+UdhdTkvTn3hMd\\nMWvYJbWOrwgBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Sent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Notes sent\",\n  \"description\": \"A person sent each of their notes not yet sent, with their name and no signature. Its `signed` holds the entry that `shared.schema.json#/$defs/sent_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"sent\\\",\\\"at\\\":1763424000,\\\"rules\\\":6,\\\"actor\\\":{\\\"person\\\":\\\"chuck\\\"},\\\"notes\\\":[\\\"1a2b3c4d5e6f\\\",\\\"0f0f0f0f0f0f\\\"]}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Withdrawn",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions withdrawn\",\n  \"description\": \"The author of proposed versions withdrew them, with a reason and no signature. Its `signed` holds the entry that `shared.schema.json#/$defs/withdrawn_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"withdrawn\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"run-1\\\"}},\\\"versions\\\":[{\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"5d1c3b2a9f8e\\\"}],\\\"reason\\\":\\\"A duplicate of refund-within-payment.\\\"}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"withdrawn\\\",\\\"at\\\":1763424000,\\\"rules\\\":2,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"versions\\\":[{\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"5d1c3b2a9f8e\\\"}],\\\"reason\\\":\\\"A duplicate.\\\"}\",\n      \"signature\": null,\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
