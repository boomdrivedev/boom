// Written by `weir schema gen` from version 6 of the store's schema. Do not edit it by hand.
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
///A version of an intent: its name, its version, the version it amends, its subject and the fingerprint of the rest of its words, and, for a first version that a split made, the intent version it was split from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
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
///A member answered a proposed version of an intent with a yes, a drop or a split, by one act signed by their key. A split carries the bodies of the two intents that it makes that no event before it carries. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_answered_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.IntentAnswered")]
#[serde(deny_unknown_fields)]
pub struct IntentAnswered {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v6.IntentAnswered` event: a person's answer to a proposed version of an intent, signed by their key: a yes, a drop, or a split, which holds the two intents that replace the one it splits. `into` comes only with `answer` `split`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct IntentAnsweredEntry {
    ///The act.
    pub act: IntentAnsweredEntryAct,
    ///Who made it: the person whose act it is.
    pub actor: Actor,
    ///The answer: a yes, a drop, or a split into the two intents of `into`.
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
    ///The proposed version it answers.
    pub version: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryAct {
    #[serde(rename = "intent_answered")]
    IntentAnswered,
}
///The answer: a yes, a drop, or a split into the two intents of `into`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryAnswer {
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "drop")]
    Drop,
    #[serde(rename = "split")]
    Split,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentAnsweredEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A member canceled an intent, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_canceled_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.IntentCanceled")]
#[serde(deny_unknown_fields)]
pub struct IntentCanceled {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v6.IntentCanceled` event: a person's cancel of an intent, signed by their key, naming the intent version it acts on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct IntentCanceledEntry {
    ///The act.
    pub act: IntentCanceledEntryAct,
    ///Who made it: the person whose act it is.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: IntentCanceledEntryFormat,
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///How far its signer had read, which a person's signed act names.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version it acts on.
    pub version: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentCanceledEntryAct {
    #[serde(rename = "intent_canceled")]
    IntentCanceled,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentCanceledEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A member marked an intent done, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_marked_done_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.IntentMarkedDone")]
#[serde(deny_unknown_fields)]
pub struct IntentMarkedDone {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v6.IntentMarkedDone` event: a person's mark done of an intent, signed by their key, naming the intent version it acts on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct IntentMarkedDoneEntry {
    ///The act.
    pub act: IntentMarkedDoneEntryAct,
    ///Who made it: the person whose act it is.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: IntentMarkedDoneEntryFormat,
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///How far its signer had read, which a person's signed act names.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version it acts on.
    pub version: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentMarkedDoneEntryAct {
    #[serde(rename = "intent_marked_done")]
    IntentMarkedDone,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentMarkedDoneEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///An agent or a person proposed a version of an intent. The event carries the body that the entry names first. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_proposed_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.IntentProposed")]
#[serde(deny_unknown_fields)]
pub struct IntentProposed {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v6.IntentProposed` event: a version of an intent, proposed by an agent with no signature or by a person signed by their key.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct IntentProposedEntry {
    ///The act.
    pub act: IntentProposedEntryAct,
    ///Who made it.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: IntentProposedEntryFormat,
    ///The version proposed.
    pub intent: Intent,
    ///For a person's signed version, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_up_to: ::std::option::Option<ReadUpTo>,
    ///The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.
    pub rules: i64,
    ///For a person's signed version, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentProposedEntryAct {
    #[serde(rename = "intent_proposed")]
    IntentProposed,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentProposedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A member reopened an intent, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_reopened_entry` describes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.IntentReopened")]
#[serde(deny_unknown_fields)]
pub struct IntentReopened {
    pub blobs: Blobs,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files: ::std::option::Option<Files>,
    pub signature: Signature,
    pub signed: Signed,
}
///The signed part of a `v6.IntentReopened` event: a person's reopen of an intent, signed by their key, naming the intent version it acts on.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct IntentReopenedEntry {
    ///The act.
    pub act: IntentReopenedEntryAct,
    ///Who made it: the person whose act it is.
    pub actor: Actor,
    ///When it was made, in Unix seconds, as its maker's clock read.
    pub at: i64,
    ///The format of every entry.
    pub format: IntentReopenedEntryFormat,
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///How far its signer had read, which a person's signed act names.
    pub read_up_to: ReadUpTo,
    ///The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.
    pub rules: i64,
    ///The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The version it acts on.
    pub version: ::std::string::String,
}
///The act.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentReopenedEntryAct {
    #[serde(rename = "intent_reopened")]
    IntentReopened,
}
///The format of every entry.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum IntentReopenedEntryFormat {
    #[serde(rename = "boom-entry/1")]
    BoomEntry1,
}
///A version of an intent, by its name and its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Named {
    ///The intent's name, kebab case.
    pub name: ::std::string::String,
    ///The version.
    pub version: ::std::string::String,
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
///The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `intent_answered_entry` for `v6.IntentAnswered`.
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
        ::livestore_schema::value_schema::literals(["yes", "drop", "split"])
    }
}
impl ::livestore_schema::SchemaType for IntentAnsweredEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for IntentCanceledEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <IntentCanceledEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <IntentCanceledEntryFormat as ::livestore_schema::SchemaType>::schema(),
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
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentCanceledEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["intent_canceled"])
    }
}
impl ::livestore_schema::SchemaType for IntentCanceledEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for IntentMarkedDoneEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <IntentMarkedDoneEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <IntentMarkedDoneEntryFormat as ::livestore_schema::SchemaType>::schema(),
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
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentMarkedDoneEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["intent_marked_done"])
    }
}
impl ::livestore_schema::SchemaType for IntentMarkedDoneEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for IntentProposedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <IntentProposedEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <IntentProposedEntryFormat as ::livestore_schema::SchemaType>::schema(),
            ),
            ("intent", <Intent as ::livestore_schema::SchemaType>::schema()),
            (
                "read_up_to",
                <::std::option::Option<
                    ReadUpTo,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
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
impl ::livestore_schema::SchemaType for IntentProposedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["intent_proposed"])
    }
}
impl ::livestore_schema::SchemaType for IntentProposedEntryFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["boom-entry/1"])
    }
}
impl ::livestore_schema::SchemaType for IntentReopenedEntry {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "act",
                <IntentReopenedEntryAct as ::livestore_schema::SchemaType>::schema(),
            ),
            ("actor", <Actor as ::livestore_schema::SchemaType>::schema()),
            ("at", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "format",
                <IntentReopenedEntryFormat as ::livestore_schema::SchemaType>::schema(),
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
                "version",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for IntentReopenedEntryAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["intent_reopened"])
    }
}
impl ::livestore_schema::SchemaType for IntentReopenedEntryFormat {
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 6,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 6's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, a version of an intent, and the signed part of a version of an intent and of each member's act on one. Version 6 holds an intent's versions, a member's answer to a proposed intent, and their mark done, reopen and cancel. A version of a claim that names the intent versions it came from is a `v5.Proposed`.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `intent_answered_entry` for `v6.IntentAnswered`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"named\": {\n      \"description\": \"A version of an intent, by its name and its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"intent\": {\n      \"description\": \"A version of an intent: its name, its version, the version it amends, its subject and the fingerprint of the rest of its words, and, for a first version that a split made, the intent version it was split from.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"version\", \"subject\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The intent's name for life, kebab case, made from its first words. No later version of it changes it.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version: the fingerprint of the rest, which Boom computes.\",\n          \"type\": \"string\"\n        },\n        \"base\": {\n          \"description\": \"The version it amends, or null or absent for a first version.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"subject\": {\n          \"description\": \"The intent in one line: the state of the world that the drive works towards, and the name that each surface shows of it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"body\": {\n          \"description\": \"The fingerprint of the rest of its words, which an event carries in `blobs`, or null or absent where it has none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"split_from\": {\n          \"description\": \"For a first version that a split made, the intent version it was split from; absent otherwise.\",\n          \"$ref\": \"#/$defs/named\"\n        }\n      }\n    },\n    \"intent_proposed_entry\": {\n      \"description\": \"The signed part of a `v6.IntentProposed` event: a version of an intent, proposed by an agent with no signature or by a person signed by their key.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"format\", \"act\", \"at\", \"rules\", \"actor\", \"intent\"],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_proposed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"For a person's signed version, how far its signer had read. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"For a person's signed version, the act hash of its signer's last signed act, or null where they signed none. A signed act names both `read_up_to` and `signers_last_act`, or neither.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"intent\": {\n          \"description\": \"The version proposed.\",\n          \"$ref\": \"#/$defs/intent\"\n        }\n      }\n    },\n    \"intent_answered_entry\": {\n      \"description\": \"The signed part of a `v6.IntentAnswered` event: a person's answer to a proposed version of an intent, signed by their key: a yes, a drop, or a split, which holds the two intents that replace the one it splits. `into` comes only with `answer` `split`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\",\n        \"version\",\n        \"answer\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_answered\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose act it is.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read, which a person's signed act names.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The proposed version it answers.\",\n          \"type\": \"string\"\n        },\n        \"answer\": {\n          \"description\": \"The answer: a yes, a drop, or a split into the two intents of `into`.\",\n          \"type\": \"string\",\n          \"enum\": [\"yes\", \"drop\", \"split\"]\n        },\n        \"into\": {\n          \"description\": \"The two intents that replace the one it splits, each a first version whose `split_from` names the version answered, in the order given; only with `answer` `split`.\",\n          \"type\": \"array\",\n          \"minItems\": 2,\n          \"maxItems\": 2,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        }\n      }\n    },\n    \"intent_marked_done_entry\": {\n      \"description\": \"The signed part of a `v6.IntentMarkedDone` event: a person's mark done of an intent, signed by their key, naming the intent version it acts on.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\",\n        \"version\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_marked_done\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose act it is.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read, which a person's signed act names.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version it acts on.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"intent_reopened_entry\": {\n      \"description\": \"The signed part of a `v6.IntentReopened` event: a person's reopen of an intent, signed by their key, naming the intent version it acts on.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\",\n        \"version\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_reopened\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose act it is.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read, which a person's signed act names.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version it acts on.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"intent_canceled_entry\": {\n      \"description\": \"The signed part of a `v6.IntentCanceled` event: a person's cancel of an intent, signed by their key, naming the intent version it acts on.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"name\",\n        \"version\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"intent_canceled\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. No rule set before 9 writes an entry of an intent.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: the person whose act it is.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read, which a person's signed act names.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none, which a person's signed act names.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"name\": {\n          \"description\": \"The intent's name, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"version\": {\n          \"description\": \"The version it acts on.\",\n          \"type\": \"string\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "IntentAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposed intent answered\",\n  \"description\": \"A member answered a proposed version of an intent with a yes, a drop or a split, by one act signed by their key. A split carries the bodies of the two intents that it makes that no event before it carries. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_answered_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_answered\\\",\\\"at\\\":1765411260,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":null,\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"answer\\\":\\\"yes\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAW4Wz42G9dIkwyerSnijlX/aUz\\njyIay9XBMdZR/1MrYAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAED36Ei8Vvmn7q2yjFooKn+H5c9bUWaL99CZfmnckGZM9gub00kvFCoeFkAeytyiU4\\nxPKVZzvEYTuBRqMXQkNiIE\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    },\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_answered\\\",\\\"at\\\":1765411320,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"answer\\\":\\\"split\\\",\\\"into\\\":[{\\\"name\\\":\\\"card-checkout-in-under-a-minute\\\",\\\"version\\\":\\\"3e8a1f5c7d20\\\",\\\"base\\\":null,\\\"subject\\\":\\\"A card payment completes checkout in under a minute.\\\",\\\"body\\\":null,\\\"split_from\\\":{\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}},{\\\"name\\\":\\\"wallet-checkout-in-under-a-minute\\\",\\\"version\\\":\\\"9b6d2c4e1a73\\\",\\\"base\\\":null,\\\"subject\\\":\\\"A wallet payment completes checkout in under a minute.\\\",\\\"body\\\":null,\\\"split_from\\\":{\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}}]}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAW4Wz42G9dIkwyerSnijlX/aUz\\njyIay9XBMdZR/1MrYAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEBqJSbrCU47AprpF8PVv3fTEYhA1T9XEuE1P2i/zCgYr2pp/nRG4F1Nf/nyB0+Obu\\nWpzbCb9ma3UGmc70ry8UwI\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "IntentCanceled",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent canceled\",\n  \"description\": \"A member canceled an intent, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_canceled_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_canceled\\\",\\\"at\\\":1765411500,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAW4Wz42G9dIkwyerSnijlX/aUz\\njyIay9XBMdZR/1MrYAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEBNRorg7j2V9Ddr/Xnx8T+aKcm0bVwIE42Q/GP6fSNaKHJxy13A1lEuWgTZCiVayN\\nbpbEzCLH3+peyF0hMqk5EO\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "IntentMarkedDone",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent marked done\",\n  \"description\": \"A member marked an intent done, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_marked_done_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_marked_done\\\",\\\"at\\\":1765411380,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAW4Wz42G9dIkwyerSnijlX/aUz\\njyIay9XBMdZR/1MrYAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEB/KLK4xBNHi97SLF5HB3hztcyzoYB1IU7+wBHGytEQ80+cabxhiecbf7AtG9hZ6J\\n5f2hZfudF43pacCYYaZyQN\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "IntentProposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent's version proposed\",\n  \"description\": \"An agent or a person proposed a version of an intent. The event carries the body that the entry names first. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_proposed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_proposed\\\",\\\"at\\\":1765411200,\\\"rules\\\":9,\\\"actor\\\":{\\\"agent\\\":{\\\"provenance\\\":\\\"curation-run-1\\\"}},\\\"intent\\\":{\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\",\\\"base\\\":null,\\\"subject\\\":\\\"Users complete checkout in under a minute.\\\",\\\"body\\\":\\\"645d954abad5b203a05a2299a6d520ba03c9207d78c35ae3ee5c1dbad26cbf9e\\\"}}\",\n      \"signature\": null,\n      \"blobs\": [\n        {\n          \"fingerprint\": \"645d954abad5b203a05a2299a6d520ba03c9207d78c35ae3ee5c1dbad26cbf9e\",\n          \"bytes\": \"IyBDaGVja291dAoKQSB1c2VyIHdobyBzdGFydHMgY2hlY2tvdXQgY29tcGxldGVzIGl0IGluIHVuZGVyIGEgbWludXRlLgo=\"\n        }\n      ],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "IntentReopened",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent reopened\",\n  \"description\": \"A member reopened an intent, by one act signed by their key. Its `signed` holds the entry that `shared.schema.json#/$defs/intent_reopened_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"intent_reopened\\\",\\\"at\\\":1765411440,\\\"rules\\\":9,\\\"actor\\\":{\\\"person\\\":\\\"bo\\\"},\\\"read_up_to\\\":{\\\"number\\\":7,\\\"head\\\":\\\"c63276ce1bf41b60facad5e780e152d72cfa0d6ee802cab73eb940c7ddb290ee\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"name\\\":\\\"checkout-in-under-a-minute\\\",\\\"version\\\":\\\"7c41d0e2a9b3\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAW4Wz42G9dIkwyerSnijlX/aUz\\njyIay9XBMdZR/1MrYAAAAEYm9vbQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQyNTUx\\nOQAAAEARNny+YTnWhJaNqu8UEtR6y1xfgC1cSkhc8wUCIy26HLRdQxInXd2zCr7VudUPwZ\\njL6nMd08rtC9tdVhZ4Zn0D\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
