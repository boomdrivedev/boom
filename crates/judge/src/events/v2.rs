// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A member accepted one or more versions, by one act signed by their key, which the cloud's typed method writes under the member's own permission: the act of a `v1.Accepted` event, judged by the same rules. Its `signed` holds the entry that `shared.schema.json#/$defs/accepted_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.Accepted")]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.Accepted` event: a member's accept, which the cloud writes, of one or more versions. An accept of one version names it by `name` and `version`, and of several by `versions`, never both.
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
///An owner added a security key to a registered person, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_added_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.KeyAdded")]
#[serde(deny_unknown_fields)]
pub struct KeyAdded {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.KeyAdded` event: a key added to a registered person, by an owner's act signed by their key. It counts from rule set 8.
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
#[event(name = "v2.KeyRemoved")]
#[serde(deny_unknown_fields)]
pub struct KeyRemoved {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.KeyRemoved` event: a key removed from a person, by an owner's act signed by their key. It counts from rule set 8.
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
///An owner added a name to the drive's private list of clients, their machines and private people, signed by the owner's key, from rule set 9. Its `signed` holds the entry that `shared.schema.json#/$defs/private_name_added_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.PrivateNameAdded")]
#[serde(deny_unknown_fields)]
pub struct PrivateNameAdded {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.PrivateNameAdded` event: a name added to the drive's private list of clients, their machines and private people, by an owner's act signed by their key. It counts from rule set 9.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PrivateNameAddedEntry {
    ///The act.
    pub act: PrivateNameAddedEntryAct,
    ///Who made it: an owner.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: PrivateNameAddedEntryFormat,
    ///The name as the owner gave it: a letter or a digit and no control character, which boom compares in its lowercase form with each run of white space as one space.
    pub name: ::std::string::String,
    ///How far its signer had read.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. A private name's add counts from rule set 9.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PrivateNameAddedEntryAct {
    #[serde(rename = "private_name_added")]
    PrivateNameAdded,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PrivateNameAddedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///An owner removed a name from the drive's private list, signed by the owner's key, from rule set 9. Its `signed` holds the entry that `shared.schema.json#/$defs/private_name_removed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.PrivateNameRemoved")]
#[serde(deny_unknown_fields)]
pub struct PrivateNameRemoved {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.PrivateNameRemoved` event: a name removed from the drive's private list, by an owner's act signed by their key. It counts from rule set 9.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PrivateNameRemovedEntry {
    ///The act.
    pub act: PrivateNameRemovedEntryAct,
    ///Who made it: an owner.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: PrivateNameRemovedEntryFormat,
    ///The name as the owner gave it, which boom compares in its lowercase form with each run of white space as one space.
    pub name: ::std::string::String,
    ///How far its signer had read.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. A private name's removal counts from rule set 9.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PrivateNameRemovedEntryAct {
    #[serde(rename = "private_name_removed")]
    PrivateNameRemoved,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PrivateNameRemovedEntryFormat {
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
///A member rejected one or more versions, by one act signed by their key, which the cloud's typed method writes under the member's own permission: a send back with the notes that it leaves open, or a drop, the act of a `v1.Rejected` event, judged by the same rules. Its `signed` holds the entry that `shared.schema.json#/$defs/rejected_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.Rejected")]
#[serde(deny_unknown_fields)]
pub struct Rejected {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v2.Rejected` event: a member's reject, which the cloud writes, of one or more versions, with one reason. A reject of one version names it by `name` and `version`, and of several by `versions`, never both. From rule set 4, a reject may say its `round`, a send back or a drop, and a send back names its `notes`: `notes` comes only with `round` `send_back`.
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
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `key_added_entry` for `v2.KeyAdded`.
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
impl ::livestore_schema::SchemaType for PrivateNameAddedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <PrivateNameAddedEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <PrivateNameAddedEntryFormat as ::livestore_schema::SchemaType>::schema(),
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
        ])
    }
}
impl ::livestore_schema::SchemaType for PrivateNameAddedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["private_name_added"])
    }
}
impl ::livestore_schema::SchemaType for PrivateNameAddedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for PrivateNameRemovedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <PrivateNameRemovedEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <PrivateNameRemovedEntryFormat as ::livestore_schema::SchemaType>::schema(),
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
        ])
    }
}
impl ::livestore_schema::SchemaType for PrivateNameRemovedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["private_name_removed"])
    }
}
impl ::livestore_schema::SchemaType for PrivateNameRemovedEntryFormat {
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, and the signed part of a key's add, of its removal, and of a member's accept and reject. Version 2 holds the events of a key's add and removal, which version 1 does not hold, and a member's accept and reject, which the cloud writes under the member's own permission, each the act of version 1's.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `key_added_entry` for `v2.KeyAdded`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"named\": {\n      \"description\": \"A version, by its claim's name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The claim's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"key_added_entry\": {\n      \"description\": \"The signed part of a `v2.KeyAdded` event: a key added to a registered person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_added\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's add counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it adds, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"key_removed_entry\": {\n      \"description\": \"The signed part of a `v2.KeyRemoved` event: a key removed from a person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_removed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's removal counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it removes, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"private_name_added_entry\": {\n      \"description\": \"The signed part of a `v2.PrivateNameAdded` event: a name added to the drive's private list of clients, their machines and private people, by an owner's act signed by their key. It counts from rule set 9.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"private_name_added\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A private name's add counts from rule set 9.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The name as the owner gave it: a letter or a digit and no control character, which boom compares in its lowercase form with each run of white space as one space.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200\n        }\n      }\n    },\n    \"private_name_removed_entry\": {\n      \"description\": \"The signed part of a `v2.PrivateNameRemoved` event: a name removed from the drive's private list, by an owner's act signed by their key. It counts from rule set 9.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"private_name_removed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A private name's removal counts from rule set 9.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The name as the owner gave it, which boom compares in its lowercase form with each run of white space as one space.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200\n        }\n      }\n    },\n    \"accepted_entry\": {\n      \"description\": \"The signed part of a `v2.Accepted` event: a member's accept, which the cloud writes, of one or more versions. An accept of one version names it by `name` and `version`, and of several by `versions`, never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"accepted\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The claim's name, where the accept names one version, with `version`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version, where the accept names one version, with `name`.\",\n          \"type\": \"string\"\n        },\n        \"versions\": {\n          \"description\": \"The versions, where the accept names two or more, in the order the person named them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        }\n      }\n    },\n    \"rejected_entry\": {\n      \"description\": \"The signed part of a `v2.Rejected` event: a member's reject, which the cloud writes, of one or more versions, with one reason. A reject of one version names it by `name` and `version`, and of several by `versions`, never both. From rule set 4, a reject may say its `round`, a send back or a drop, and a send back names its `notes`: `notes` comes only with `round` `send_back`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"actor\", \"reason\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"rejected\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it; absent for rule set 0, written before entries named their rule set.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a signed act of rule set 2 or later, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a signed act of rule set 2 or later, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The claim's name, where the reject names one version, with `version`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version, where the reject names one version, with `name`.\",\n          \"type\": \"string\"\n        },\n        \"versions\": {\n          \"description\": \"The versions, where the reject names two or more, in the order the person named them.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"$ref\": \"#/$defs/named\"\n          }\n        },\n        \"reason\": {\n          \"description\": \"Why: empty for a send back that names a note, or a drop, that gives none, from rule set 4.\",\n          \"type\": \"string\"\n        },\n        \"round\": {\n          \"description\": \"From rule set 4, how the reject ends the person's round: `send_back` with the open notes, or `drop`. A reject with no `round` says neither.\",\n          \"type\": \"string\",\n          \"enum\": [\"send_back\", \"drop\"]\n        },\n        \"notes\": {\n          \"description\": \"The names of the notes that a send back names, in the order written; only with `round` `send_back`, from rule set 4, and absent where it names none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[0-9a-f]{12}$\"\n          }\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "Accepted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions accepted by a member, as v2.Accepted\",\n  \"description\": \"A member accepted one or more versions, by one act signed by their key, which the cloud's typed method writes under the member's own permission: the act of a `v1.Accepted` event, judged by the same rules. Its `signed` holds the entry that `shared.schema.json#/$defs/accepted_entry` describes.\",\n  \"x-permission\": \"boomdrive.record.accept\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"accepted\\\",\\\"at\\\":1763424000,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":3,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":null,\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"c9eb54c4520d\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEVQ9HEAPz35fD31Bqx5f2ch+xoft7j2+D0iRJimXIjiQTYJPX\\nAS5QmnNxXL0LAKPMD/S1wBs/+hlqsfsycDa45gAAAAxib29tLmV4YW1wbGUAAAAEYm9vbQ\\nAAAAAAAAAGc2hhNTEyAAABegAAACt3ZWJhdXRobi1zay1lY2RzYS1zaGEyLW5pc3RwMjU2\\nQG9wZW5zc2guY29tAAAASAAAACBWPHprVVFNzN9go4ZmlS+gzyS7Nzcub+LxUw9Wl1v07w\\nAAACAJiIlnjmJkKZ+GuZYEFPm8FZcvcbaa3psNYF5RJDQ1cQEAAAABAAAAFGh0dHBzOi8v\\nYm9vbS5leGFtcGxlAAAA2nsidHlwZSI6IndlYmF1dGhuLmdldCIsImNoYWxsZW5nZSI6Il\\nUxTklVMGxIQUFBQUJHSnZiMjBBQUFBQUFBQUFCbk5vWVRVeE1nQUFBRURGM2V3RDZXLVE3\\nSXpnSGtRdUdpVVV2ZjhhcTJjZ0J4c25na0poYTM5YTZraEY2c0todjNMbUVOa0dsRGNWZn\\nN2b2FmNHFMRFFWNXNqRXBQUjVSZU03Iiwib3JpZ2luIjoiaHR0cHM6Ly9ib29tLmV4YW1w\\nbGUiLCJjcm9zc09yaWdpbiI6ZmFsc2V9AAAAAA==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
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
            "PrivateNameAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A name added to the drive's private list\",\n  \"description\": \"An owner added a name to the drive's private list of clients, their machines and private people, signed by the owner's key, from rule set 9. Its `signed` holds the entry that `shared.schema.json#/$defs/private_name_added_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"private_name_added\\\",\\\"at\\\":1763424600,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"Example Client\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQGHRViqyV8Ev3o\\ng2bfJCDlinaA/AR05xVrpW3RYT2Sc4+h4KBxmhTWUPBuF6hECV0Z4BGAGLusfX7ViTHiW1\\n7AIBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "PrivateNameRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A name removed from the drive's private list\",\n  \"description\": \"An owner removed a name from the drive's private list, signed by the owner's key, from rule set 9. Its `signed` holds the entry that `shared.schema.json#/$defs/private_name_removed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"private_name_removed\\\",\\\"at\\\":1763424600,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"Example Client\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIYcqtXzAzTahE\\nyGi85P7UQx2PZXqA7v1ZECDI8UEoDrJz55ltTCRbTmjCwnrPQH7PtXB3VE1Q6ZUM0upXz0\\nqAABAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "Rejected",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Versions rejected by a member, as v2.Rejected\",\n  \"description\": \"A member rejected one or more versions, by one act signed by their key, which the cloud's typed method writes under the member's own permission: a send back with the notes that it leaves open, or a drop, the act of a `v1.Rejected` event, judged by the same rules. Its `signed` holds the entry that `shared.schema.json#/$defs/rejected_entry` describes.\",\n  \"x-permission\": \"boomdrive.record.accept\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"rejected\\\",\\\"at\\\":1763424000,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":3,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":null,\\\"name\\\":\\\"money-has-currency\\\",\\\"version\\\":\\\"c9eb54c4520d\\\",\\\"reason\\\":\\\"\\\",\\\"round\\\":\\\"send_back\\\",\\\"notes\\\":[\\\"3f2a9c1d7e4b\\\"]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEVQ9HEAPz35fD31Bqx5f2ch+xoft7j2+D0iRJimXIjiQTYJPX\\nAS5QmnNxXL0LAKPMD/S1wBs/+hlqsfsycDa45gAAAAxib29tLmV4YW1wbGUAAAAEYm9vbQ\\nAAAAAAAAAGc2hhNTEyAAABegAAACt3ZWJhdXRobi1zay1lY2RzYS1zaGEyLW5pc3RwMjU2\\nQG9wZW5zc2guY29tAAAASAAAACBWPHprVVFNzN9go4ZmlS+gzyS7Nzcub+LxUw9Wl1v07w\\nAAACAJiIlnjmJkKZ+GuZYEFPm8FZcvcbaa3psNYF5RJDQ1cQEAAAABAAAAFGh0dHBzOi8v\\nYm9vbS5leGFtcGxlAAAA2nsidHlwZSI6IndlYmF1dGhuLmdldCIsImNoYWxsZW5nZSI6Il\\nUxTklVMGxIQUFBQUJHSnZiMjBBQUFBQUFBQUFCbk5vWVRVeE1nQUFBRURGM2V3RDZXLVE3\\nSXpnSGtRdUdpVVV2ZjhhcTJjZ0J4c25na0poYTM5YTZraEY2c0todjNMbUVOa0dsRGNWZn\\nN2b2FmNHFMRFFWNXNqRXBQUjVSZU03Iiwib3JpZ2luIjoiaHR0cHM6Ly9ib29tLmV4YW1w\\nbGUiLCJjcm9zc09yaWdpbiI6ZmFsc2V9AAAAAA==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
