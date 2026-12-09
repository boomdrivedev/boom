// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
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
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: an entry's signed part as boom wrote it, its signature, the bodies that it names first, the files that it names first, and the signed part of a key's add and of its removal. Version 2 holds the events of a key's add and removal, which version 1 does not hold.\",\n  \"$defs\": {\n    \"signed\": {\n      \"description\": \"The entry's signed part, one JSON object as one string, exactly as boom wrote it: a signature covers these bytes. It holds no number of the log and no hash of another event. The definition named for each event, in snake case with `_entry`, describes what its signed part holds: `key_added_entry` for `v2.KeyAdded`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signature\": {\n      \"description\": \"The entry's armored SSH signature over its signed part, in the namespace boom, or null for an entry that a person or an agent makes with no signature.\",\n      \"type\": [\"string\", \"null\"]\n    },\n    \"blobs\": {\n      \"description\": \"The body of each version that the entry names and that no event before it carries, each once. An event of an older boom, with no files, carries each blob that its entry names first here, a body or a file.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/blob\"\n      }\n    },\n    \"blob\": {\n      \"description\": \"A blob that an event carries: a body, or a file that an older boom's event carried, named by its fingerprint.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"bytes\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the blob's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"bytes\": {\n          \"description\": \"The blob's bytes in base64.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n        }\n      }\n    },\n    \"files\": {\n      \"description\": \"Each file that the entry names and that no event before it names, each once: a file of an origin, a narrative's image or a file of a change record. Its bytes are not in the event: they lie beside the store, by their fingerprint.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"#/$defs/file\"\n      }\n    },\n    \"file\": {\n      \"description\": \"A file that an entry names, by its fingerprint, and its size.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"fingerprint\", \"size\"],\n      \"properties\": {\n        \"fingerprint\": {\n          \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        },\n        \"size\": {\n          \"description\": \"The file's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"actor\": {\n      \"description\": \"Who made an entry: a person, by their name, whose act is signed, or an agent, by its provenance. It names one of `person` and `agent`, and never both.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [],\n      \"properties\": {\n        \"person\": {\n          \"description\": \"The person, by the name the store registers, kebab case.\",\n          \"type\": \"string\"\n        },\n        \"agent\": {\n          \"description\": \"An agent, by the session or run that it names.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"provenance\"],\n          \"properties\": {\n            \"provenance\": {\n              \"description\": \"The session or run.\",\n              \"type\": \"string\"\n            }\n          }\n        }\n      }\n    },\n    \"read_up_to\": {\n      \"description\": \"How far a signer had read the log: the number of the newest event that the store had fixed, and the tree's head there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The event's number, 0 for a log of no event.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The tree's head at that event.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"key_added_entry\": {\n      \"description\": \"The signed part of a `v2.KeyAdded` event: a key added to a registered person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_added\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's add counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it adds, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    },\n    \"key_removed_entry\": {\n      \"description\": \"The signed part of a `v2.KeyRemoved` event: a key removed from a person, by an owner's act signed by their key. It counts from rule set 8.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"format\",\n        \"act\",\n        \"at\",\n        \"rules\",\n        \"actor\",\n        \"read_up_to\",\n        \"signers_last_act\",\n        \"person\",\n        \"key\"\n      ],\n      \"properties\": {\n        \"format\": {\n          \"description\": \"The format of every entry.\",\n          \"type\": \"string\",\n          \"const\": \"boom-entry/1\"\n        },\n        \"act\": {\n          \"description\": \"The act.\",\n          \"type\": \"string\",\n          \"const\": \"key_removed\"\n        },\n        \"at\": {\n          \"description\": \"When it was made, in Unix seconds, as its maker's clock read.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"rules\": {\n          \"description\": \"The rule set it was written under, by which boom judges it. A key's removal counts from rule set 8.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"actor\": {\n          \"description\": \"Who made it: an owner.\",\n          \"$ref\": \"#/$defs/actor\"\n        },\n        \"read_up_to\": {\n          \"description\": \"How far its signer had read.\",\n          \"$ref\": \"#/$defs/read_up_to\"\n        },\n        \"signers_last_act\": {\n          \"description\": \"The act hash of its signer's last signed act, or null where they signed none.\",\n          \"type\": [\"string\", \"null\"]\n        },\n        \"person\": {\n          \"description\": \"The name of the person whose key it removes, kebab case.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n        },\n        \"key\": {\n          \"description\": \"The key, an OpenSSH public key line with no comment.\",\n          \"type\": \"string\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "KeyAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A key added to a person\",\n  \"description\": \"An owner added a security key to a registered person, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_added_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"key_added\\\",\\\"at\\\":1763424600,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"person\\\":\\\"bo\\\",\\\"key\\\":\\\"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFkat3HrvP1tnLkJTRBlKK3Rpp1EwsH2J/CJ7Fi5xhrfn05qvw0EXAxpOjxorXyXynK+ZN70om/s0mPdmKkngPAAAAAMYm9vbS5leGFtcGxl\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQGHRViqyV8Ev3o\\ng2bfJCDlinaA/AR05xVrpW3RYT2Sc4+h4KBxmhTWUPBuF6hECV0Z4BGAGLusfX7ViTHiW1\\n7AIBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
        (
            "KeyRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A key removed from a person\",\n  \"description\": \"An owner removed a key from a person who holds another, signed by the owner's key, from rule set 8. Its `signed` holds the entry that `shared.schema.json#/$defs/key_removed_entry` describes.\",\n  \"x-permission\": \"boomdrive.host.report\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"signed\", \"signature\", \"blobs\"],\n  \"properties\": {\n    \"signed\": {\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"signature\": {\n      \"$ref\": \"shared.schema.json#/$defs/signature\"\n    },\n    \"blobs\": {\n      \"$ref\": \"shared.schema.json#/$defs/blobs\"\n    },\n    \"files\": {\n      \"$ref\": \"shared.schema.json#/$defs/files\"\n    }\n  },\n  \"examples\": [\n    {\n      \"signed\": \"{\\\"format\\\":\\\"boom-entry/1\\\",\\\"act\\\":\\\"key_removed\\\",\\\"at\\\":1763424600,\\\"rules\\\":8,\\\"actor\\\":{\\\"person\\\":\\\"ada\\\"},\\\"read_up_to\\\":{\\\"number\\\":6,\\\"head\\\":\\\"9a3f6c1e2b4d5a6f7e8d9c0b1a2f3e4d5c6b7a8f9e0d1c2b3a4f5e6d7c8b9a0f\\\"},\\\"signers_last_act\\\":\\\"7675f05da282bc0eb3cc35a3f4cb158dd10d8d138ebf1991c17f286c7a8fb043\\\",\\\"person\\\":\\\"bo\\\",\\\"key\\\":\\\"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIE5dw6ofRdfVqNUZsNMfszLjYqRtO43ol32D1uPybOUAAAABHNzaDo=\\\"}\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgiojj3X\\nQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1wAAAAEc3NoOgAAAARib29tAAAAAAAAAAZz\\naGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIYcqtXzAzTahE\\nyGi85P7UQx2PZXqA7v1ZECDI8UEoDrJz55ltTCRbTmjCwnrPQH7PtXB3VE1Q6ZUM0upXz0\\nqAABAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"blobs\": [],\n      \"files\": []\n    }\n  ]\n}\n",
        ),
    ],
};
