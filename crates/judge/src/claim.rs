//! Claims: their kinds, their names, their statements and scenarios, a
//! version as the fingerprint of its content, the history a version
//! that comes in from an import may carry, and the edges a version
//! stores: its sources, the claims a decision changes, and its origins,
//! the globs of a context, the claims a narrative includes and the
//! notes its version answers, the view of an outline and the
//! narratives it holds, and how the two contexts of a relationship
//! relate.

use serde::{Deserialize, Serialize};

use crate::relationship::Relationship;
use crate::tier::{PlanningTier, TestingTier, Tier};

/// The kind of a claim, fixed with its name at its first proposal. With
/// the feature `clap`, boom's command line takes it as an argument.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Something that holds of the work at every moment.
    Invariant,
    /// A choice made, and why.
    Decision,
    /// Something taken as true and not checked.
    Assumption,
    /// A word and its meaning in one context, one repository or the whole
    /// system, with the old words it replaces.
    Term,
    /// A part of the system that owns path globs, each in one repository.
    Context,
    /// An explanation in its author's words, with a title and a body of
    /// Markdown text, that includes claims by name; a person judges it,
    /// and no one checks it.
    Narrative,
    /// The order of a view's narratives: a title, the view it computes and
    /// the narratives it holds, in order; a person judges it, and no one
    /// checks it.
    Outline,
    /// How two contexts relate, by one pattern of domain-driven design, and
    /// why (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
    Relationship,
}

impl Kind {
    /// The kind's name as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Invariant => "invariant",
            Kind::Decision => "decision",
            Kind::Assumption => "assumption",
            Kind::Term => "term",
            Kind::Context => "context",
            Kind::Narrative => "narrative",
            Kind::Outline => "outline",
            Kind::Relationship => "relationship",
        }
    }
}

/// What a term binds: one context, one repository or the whole system
/// (a-term-binds-one-repository). In this order, the terms of one word
/// come: the whole system's, each repository's, then each context's.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Binding {
    /// The whole system. A claim of another kind has this one too, as its
    /// name alone is its key.
    #[default]
    System,
    /// The repository of this name.
    Repository(String),
    /// The context of this name, whatever version of it the entry meant.
    Context(String),
}

/// What comes before a context's name in the column `term`: no
/// repository's name holds a colon, so no two bindings have one text.
const CONTEXT_COLUMN: &str = "context:";

/// The words of a refusal of a term that binds other than one of the
/// three.
pub const TERM_BINDS_ONE: &str = "a term binds one context, one repository or the whole system";

impl Binding {
    /// The binding of the term `name` whose entry binds `repositories` and
    /// `contexts`, each context `<name>@<version>` or its name alone: the
    /// one check that the judge and `boom propose` ask of what a term
    /// binds.
    pub fn of_term(
        name: &str,
        repositories: &[String],
        contexts: &[String],
    ) -> Result<Binding, String> {
        match (repositories, crate::context::names(contexts).as_slice()) {
            (_, several @ [_, _, ..]) => {
                let named = several.join(" and ");
                Err(format!(
                    "{TERM_BINDS_ONE}: {name} binds the contexts {named}. Draw a context for the words that {named} share, and bind {name} to that context"
                ))
            }
            ([], []) => Ok(Binding::System),
            ([one], []) => Ok(Binding::Repository(one.clone())),
            ([], [one]) => Ok(Binding::Context((*one).to_owned())),
            _ => Err(format!(
                "{TERM_BINDS_ONE}: {name} binds {}",
                crate::context::binds_words(repositories, contexts)
            )),
        }
    }

    /// The text of the column `term`: nothing for the whole system, the
    /// repository's name, or `context:<name>`.
    pub fn column(&self) -> String {
        match self {
            Binding::System => String::new(),
            Binding::Repository(name) => name.clone(),
            Binding::Context(name) => format!("{CONTEXT_COLUMN}{name}"),
        }
    }

    /// The binding that the column `term` holds as `column`.
    pub fn read(column: &str) -> Binding {
        if column.is_empty() {
            Binding::System
        } else if let Some(context) = column.strip_prefix(CONTEXT_COLUMN) {
            Binding::Context(context.to_owned())
        } else {
            Binding::Repository(column.to_owned())
        }
    }

    /// The repository, where it is one.
    pub fn repository(&self) -> Option<&str> {
        match self {
            Binding::Repository(name) => Some(name),
            _ => None,
        }
    }

    /// The context, where it is one.
    pub fn context(&self) -> Option<&str> {
        match self {
            Binding::Context(name) => Some(name),
            _ => None,
        }
    }

    /// The binding in words: `the whole system`, the repository's name, or
    /// `the context <name>`.
    pub fn words(&self) -> String {
        match self {
            Binding::System => "the whole system".to_owned(),
            Binding::Repository(name) => name.clone(),
            Binding::Context(name) => format!("the context {name}"),
        }
    }
}

/// What a record's file said of it where it no longer holds: a record
/// that comes in as history
/// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HistoryStatus {
    /// Replaced by another record, its successor.
    Superseded,
    /// No longer followed, and replaced by none.
    Deprecated,
    /// Never followed.
    Rejected,
}

impl HistoryStatus {
    /// The status as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            HistoryStatus::Superseded => "superseded",
            HistoryStatus::Deprecated => "deprecated",
            HistoryStatus::Rejected => "rejected",
        }
    }
}

/// A version's history: what its record's file said of it, and the
/// claim that succeeded it, where one did. A version with a history is
/// accepted as history and never stands
/// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct History {
    /// Superseded, deprecated or rejected.
    pub status: HistoryStatus,
    /// The successor's name, or none.
    pub by: Option<String>,
}

/// A version of a claim, as a `proposed` entry holds it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// The claim's name, kebab case.
    pub name: String,
    /// The claim's kind.
    pub kind: Kind,
    /// The version: the fingerprint of the rest.
    pub version: String,
    /// The version it amends, or none for a first version.
    pub base: Option<String>,
    /// The claim in one line.
    pub statement: String,
    /// Its scenarios: a version in the old form has one at least; a
    /// version in the new form has none, and its entry writes none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenarios: Vec<String>,
    /// The fingerprint of its body, where it has one.
    pub body: Option<String>,
    /// For a narrative, the fingerprint of each image of its body, in the
    /// order of the body, each one time; written only where there is one
    /// (a-narratives-version-names-its-images).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
    /// The old words a term replaces, each one time, in lowercase and
    /// in order; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replaces: Vec<String>,
    /// The globs a context owns, each `<repository>:<pattern>`, each one
    /// time and sorted; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// Its history, where it comes in as history; written only where
    /// present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<History>,
    /// The claims it rests on, each `<name>@<version>`, in the order
    /// given; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source: Vec<String>,
    /// For a decision, the claims it changes, each `<name>@<version>`, in
    /// the order given; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<String>,
    /// The files and the commits it came from, in the order given;
    /// written only where there is one (a-claim-links-to-its-origin).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub origin: Vec<Origin>,
    /// For a narrative, the claims it includes, each `<name>@<version>`,
    /// in the order given; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<String>,
    /// The notes this version answers, each with its answer, in the order
    /// given: of a narrative alone before rule set 5, and of any claim
    /// from it; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<Answer>,
    /// For an outline, the view it computes; written only where there is
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// For an outline, the narratives it holds, each `<name>@<version>`,
    /// in the order given; written only where there is one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub narratives: Vec<String>,
    /// The version of another claim that forced this one, `<name>@<version>`,
    /// which a revision names; written only where there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The accepted version of each other claim that this version
    /// supersedes, each with its reason, in the form that its entry
    /// holds, which [`Proposal::supersessions`] reads; written only where
    /// there is one
    /// (boom-supersede-retires-an-accepted-claim).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<Supersedes>,
    /// The intent versions it came from, each `<name>@<version>`, each
    /// intent one time, in the order given; written only where there is
    /// one, and only from rule set 10
    /// (everything-done-for-an-intent-names-it-by-version).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intents: Vec<String>,
    /// For a relationship, how its two contexts relate; written only
    /// there, and only from rule set 12
    /// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
    /// For a context, its testing tier, set by itself; written only where
    /// it gives one, and only from rule set 16
    /// (a-context-can-hold-its-own-planning-level).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::entry::present"
    )]
    pub testing_tier: Option<TestingTier>,
    /// For a context, its planning tier, set by itself; written only where
    /// it gives one, and only from rule set 16.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::entry::present"
    )]
    pub planning_tier: Option<PlanningTier>,
}

/// The claims that a version supersedes, in the form that its entry holds:
/// read and written back as it was, so an older version keeps its
/// fingerprint.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(untagged)]
pub enum Supersedes {
    /// One claim, one object, as an entry before rule set 16 holds it.
    One(Supersession),
    /// Each claim, in the order given, as an entry from rule set 16 holds
    /// them.
    List(Vec<Supersession>),
}

impl<'de> Deserialize<'de> for Supersedes {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Supersedes, D::Error> {
        struct Forms;
        impl<'de> serde::de::Visitor<'de> for Forms {
            type Value = Supersedes;

            fn expecting(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                to.write_str("a superseded claim, or a list of superseded claims")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> Result<Supersedes, A::Error> {
                Supersession::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    .map(Supersedes::One)
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                list: A,
            ) -> Result<Supersedes, A::Error> {
                Vec::deserialize(serde::de::value::SeqAccessDeserializer::new(list))
                    .map(Supersedes::List)
            }
        }
        from.deserialize_any(Forms)
    }
}

/// The accepted version of another claim that a version supersedes, and
/// why.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Supersession {
    /// The version it supersedes, `<name>@<version>`.
    pub claim: String,
    /// Why, one line; written only where given. Each claim of a list
    /// gives one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl Supersession {
    /// The supersession that `<name>@<version>=<reason>` gives: the words
    /// after the first `=` are the reason.
    pub fn parse(given: &str) -> Result<Supersession, String> {
        given
            .split_once('=')
            .filter(|(claim, reason)| edge(claim).is_ok() && !reason.trim().is_empty())
            .map(|(claim, reason)| Supersession {
                claim: claim.to_owned(),
                reason: Some(reason.to_owned()),
            })
            .ok_or_else(|| {
                format!(
                    "a superseded claim is <name>@<version>=<reason>, its accepted version and why: --supersedes {given} is not"
                )
            })
    }
}

/// The kinds of claim that supersede a claim and are superseded: an
/// invariant, a decision and an assumption.
pub fn supersedes_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Invariant | Kind::Decision | Kind::Assumption)
}

/// The words of a refusal of a kind that does not supersede.
pub const SUPERSEDED_KINDS: &str = "only an invariant, a decision or an assumption is superseded";

/// The words of a refusal of a claim that names itself as the claim it
/// supersedes.
pub const NOT_ITSELF: &str = "a claim does not supersede itself";

/// The form of a supersession's reason: one line of words.
pub fn check_reason(reason: &str) -> Result<(), String> {
    if reason.contains(['\n', '\r']) {
        Err("a reason is one line: this one holds a line break".to_owned())
    } else if reason.trim().is_empty() {
        Err("a reason is one line of words: this one is empty".to_owned())
    } else {
        Ok(())
    }
}

/// The one view that boom computes: the design book.
pub const BOOK: &str = "book";

/// A note that a version of a claim answers, and its answer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The note's name, 12 hexadecimal characters.
    pub note: String,
    /// The answer, one line.
    pub words: String,
}

impl Answer {
    /// An answer read from `<note>=<words>`.
    pub fn parse(given: &str) -> Result<Answer, String> {
        let (note, words) = given.split_once('=').ok_or_else(|| {
            format!("an answer names its note and its words, <note>=<words>: {given} does not")
        })?;
        let answer = Answer {
            note: note.trim().to_owned(),
            words: words.trim().to_owned(),
        };
        answer.check()?;
        Ok(answer)
    }

    /// The form of an answer: a note's name, and one line of words.
    pub fn check(&self) -> Result<(), String> {
        if !hexadecimal(&self.note, 12) {
            return Err(format!(
                "an answer names a note by its name, 12 hexadecimal characters: {} is not",
                self.note
            ));
        }
        if self.words.contains(['\n', '\r']) {
            return Err(format!(
                "an answer is one line: the answer to {} holds a line break",
                self.note
            ));
        }
        if self.words.trim().is_empty() {
            return Err(format!(
                "an answer holds words: the answer to {} is empty",
                self.note
            ));
        }
        Ok(())
    }
}

/// Where a version came from: a file boom keeps by the fingerprint of
/// its bytes, a file in a commit of a repository, or the elaboration
/// that made it (a-claim-links-to-its-origin). It reads past a field that
/// it does not know.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase", try_from = "OriginFields")]
pub enum Origin {
    /// A file boom keeps as a blob.
    File {
        /// The file's name, with no folder.
        name: String,
        /// The SHA-256 of its bytes, 64 hexadecimal characters.
        fingerprint: String,
    },
    /// A file in a commit, `git:<repository>@<commit>:<path>`.
    Git {
        /// The repository, as boom names repositories.
        repository: String,
        /// The commit's full name, 40 hexadecimal characters.
        commit: String,
        /// The file's path in the commit, relative.
        path: String,
    },
    /// The elaboration that a version came from,
    /// `elaboration:<repository>/<name>`, as sounding names it.
    Elaboration {
        /// The repository, as boom names repositories.
        repository: String,
        /// The elaboration's name in its repository.
        name: String,
    },
}

/// The object that an [`Origin`] is read from, which names one of the
/// three: an enum's own read refuses each key beside its variant's.
/// `_rest` passes over each other key, and holds the read to an object,
/// where a struct alone reads a list too.
#[derive(Deserialize)]
struct OriginFields {
    #[serde(default, deserialize_with = "crate::entry::present")]
    file: Option<FileFields>,
    #[serde(default, deserialize_with = "crate::entry::present")]
    git: Option<GitFields>,
    #[serde(default, deserialize_with = "crate::entry::present")]
    elaboration: Option<ElaborationFields>,
    #[serde(flatten)]
    _rest: serde::de::IgnoredAny,
}

/// The fields of a file.
#[derive(Deserialize)]
struct FileFields {
    name: String,
    fingerprint: String,
}

/// The fields of a file in a commit.
#[derive(Deserialize)]
struct GitFields {
    repository: String,
    commit: String,
    path: String,
}

/// The fields of an elaboration.
#[derive(Deserialize)]
struct ElaborationFields {
    repository: String,
    name: String,
}

impl TryFrom<OriginFields> for Origin {
    type Error = &'static str;

    fn try_from(fields: OriginFields) -> Result<Origin, Self::Error> {
        match (fields.file, fields.git, fields.elaboration) {
            (Some(FileFields { name, fingerprint }), None, None) => {
                Ok(Origin::File { name, fingerprint })
            }
            (
                None,
                Some(GitFields {
                    repository,
                    commit,
                    path,
                }),
                None,
            ) => Ok(Origin::Git {
                repository,
                commit,
                path,
            }),
            (None, None, Some(ElaborationFields { repository, name })) => {
                Ok(Origin::Elaboration { repository, name })
            }
            (None, None, None) => {
                Err("an origin names a file, a git or an elaboration: this one names none")
            }
            _ => Err("an origin names a file, a git or an elaboration: this one names several"),
        }
    }
}

/// The prefix of an origin that names a file in a commit.
pub const GIT: &str = "git:";

/// The prefix of an origin that names an elaboration.
pub const ELABORATION: &str = "elaboration:";

/// The form of an elaboration as `--origin` names it.
const ELABORATION_FORM: &str = "an elaboration is elaboration:<repository>/<name>";

impl Origin {
    /// A file in a commit, read from `git:<repository>@<commit>:<path>`.
    pub fn git(reference: &str) -> Result<Origin, String> {
        let rest = reference.strip_prefix(GIT).ok_or_else(|| {
            format!(
                "a reference to a commit is git:<repository>@<commit>:<path>: {reference} is not"
            )
        })?;
        let (repository, rest) = rest.split_once('@').ok_or_else(|| {
            format!("a reference to a commit is git:<repository>@<commit>:<path>: {reference} names no commit")
        })?;
        let (commit, path) = rest.split_once(':').ok_or_else(|| {
            format!(
                "a reference to a commit names the path of a file in it, git:<repository>@<commit>:<path>: {reference} names no path"
            )
        })?;
        let origin = Origin::Git {
            repository: repository.to_owned(),
            commit: commit.to_owned(),
            path: path.to_owned(),
        };
        origin.check()?;
        Ok(origin)
    }

    /// The elaboration `elaboration:<repository>/<name>` names.
    pub fn elaboration(reference: &str) -> Result<Origin, String> {
        let rest = reference
            .strip_prefix(ELABORATION)
            .ok_or_else(|| format!("{ELABORATION_FORM}: {reference} is not"))?;
        let (repository, name) = rest
            .split_once('/')
            .ok_or_else(|| format!("{ELABORATION_FORM}: {reference} names no name"))?;
        Origin::elaboration_of(repository, name)
    }

    /// The elaboration `<repository>/<name>` names, as `boom query
    /// --elaboration` takes it.
    pub fn elaboration_named(given: &str) -> Result<Origin, String> {
        let (repository, name) = given.split_once('/').ok_or_else(|| {
            format!("an elaboration is <repository>/<name>: {given} names no repository")
        })?;
        Origin::elaboration_of(repository, name)
    }

    fn elaboration_of(repository: &str, name: &str) -> Result<Origin, String> {
        let origin = Origin::Elaboration {
            repository: repository.to_owned(),
            name: name.to_owned(),
        };
        origin.check()?;
        Ok(origin)
    }

    /// The origin as a person reads it: `<name>, sha256 <fingerprint>`,
    /// `git:<repository>@<commit>:<path>` or
    /// `elaboration:<repository>/<name>`.
    pub fn words(&self) -> String {
        match self {
            Origin::File { name, fingerprint } => format!("{name}, sha256 {fingerprint}"),
            Origin::Git {
                repository,
                commit,
                path,
            } => format!("{GIT}{repository}@{commit}:{path}"),
            Origin::Elaboration { repository, name } => {
                format!("{ELABORATION}{repository}/{name}")
            }
        }
    }

    /// The form of an origin: a file's name with no folder and its
    /// fingerprint; a commit's repository, its full name and a relative
    /// path with no `..`.
    pub fn check(&self) -> Result<(), String> {
        match self {
            Origin::File { name, fingerprint } => {
                if name.is_empty()
                    || name.contains(['/', '\\', '\n', '\r'])
                    || name == "."
                    || name == ".."
                {
                    return Err(format!(
                        "an origin file is named by its name alone, one line with no folder: {name:?} is not"
                    ));
                }
                if !hexadecimal(fingerprint, 64) {
                    return Err(format!(
                        "an origin file is kept by its fingerprint, 64 hexadecimal characters: {fingerprint} is not"
                    ));
                }
                Ok(())
            }
            Origin::Git {
                repository,
                commit,
                path,
            } => {
                crate::repository::check_name(repository)?;
                if !hexadecimal(commit, 40) {
                    return Err(format!(
                        "a commit has 40 hexadecimal characters: {commit} has {}",
                        commit.chars().count()
                    ));
                }
                if path.is_empty() {
                    return Err(format!(
                        "a reference to a commit names the path of a file in it: {GIT}{repository}@{commit} names none"
                    ));
                }
                if path.starts_with('/')
                    || path.contains(['\\', '\n', '\r'])
                    || path
                        .split('/')
                        .any(|part| part.is_empty() || part == "." || part == "..")
                {
                    return Err(format!(
                        "the path of a file in a commit is relative, with no `..`: {path} is not"
                    ));
                }
                Ok(())
            }
            Origin::Elaboration { repository, name } => {
                crate::repository::check_name(repository)?;
                let edge = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
                let formed = name.chars().next().is_some_and(edge)
                    && name.chars().next_back().is_some_and(edge)
                    && name.chars().all(|c| edge(c) || c == '-');
                if !formed {
                    return Err(format!(
                        "an elaboration's name is lowercase letters, digits and hyphens, beginning and ending with a letter or a digit: {name:?} is not"
                    ));
                }
                Ok(())
            }
        }
    }
}

/// Whether `text` is `length` lowercase hexadecimal characters.
fn hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// An edge to a claim as an entry stores it, `<name>@<version>`, split.
pub fn edge(stored: &str) -> Result<(&str, &str), String> {
    stored
        .split_once('@')
        .filter(|(name, version)| check_name(name).is_ok() && hexadecimal(version, 12))
        .ok_or_else(|| {
            format!("an edge names a claim of the store, <name>@<version>: {stored} does not")
        })
}

/// Each edge of `edges` one time, in the order first given.
pub fn once<T: PartialEq + Clone>(edges: &[T]) -> Vec<T> {
    let mut kept: Vec<T> = Vec::with_capacity(edges.len());
    for edge in edges {
        if !kept.contains(edge) {
            kept.push(edge.clone());
        }
    }
    kept
}

/// The content a version is the fingerprint of, in the order it is
/// written: its history, a term's repository or its context, by name, a
/// term's old words, the globs of a context and its edges, a narrative's images, the claims it
/// supersedes, the intent versions it came from, how the two contexts of a
/// relationship relate, and the testing tier and the planning tier of a
/// context last,
/// each only where present, so a version with none keeps the fingerprint
/// it had before they were.
#[derive(Serialize)]
struct Content<'a> {
    kind: Kind,
    name: &'a str,
    statement: &'a str,
    scenarios: &'a [String],
    body: Option<&'a str>,
    base: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<&'a History>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<&'a str>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    replaces: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    paths: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    source: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    changes: &'a [String],
    #[serde(skip_serializing_if = "<[Origin]>::is_empty")]
    origin: &'a [Origin],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    includes: &'a [String],
    #[serde(skip_serializing_if = "<[Answer]>::is_empty")]
    answers: &'a [Answer],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    images: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    view: Option<&'a str>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    narratives: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    supersedes: Option<&'a Supersedes>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    intents: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    relationship: Option<&'a Relationship>,
    #[serde(skip_serializing_if = "Option::is_none")]
    testing_tier: Option<TestingTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    planning_tier: Option<PlanningTier>,
}

impl Proposal {
    /// Each claim that this version supersedes, in the order given,
    /// whichever form its entry holds.
    pub fn supersessions(&self) -> &[Supersession] {
        match &self.supersedes {
            None => &[],
            Some(Supersedes::One(one)) => std::slice::from_ref(one),
            Some(Supersedes::List(list)) => list,
        }
    }

    /// The elaboration that this version came from, which its origin
    /// names, if any.
    pub fn elaboration(&self) -> Option<&Origin> {
        self.origin
            .iter()
            .find(|origin| matches!(origin, Origin::Elaboration { .. }))
    }

    /// A version with its fingerprint computed from its content.
    pub fn new(
        kind: Kind,
        name: &str,
        statement: &str,
        scenarios: Vec<String>,
        body: Option<String>,
        base: Option<String>,
        history: Option<History>,
    ) -> Proposal {
        let mut proposal = Proposal {
            name: name.to_owned(),
            kind,
            version: String::new(),
            base,
            statement: statement.to_owned(),
            scenarios,
            body,
            images: Vec::new(),
            replaces: Vec::new(),
            paths: Vec::new(),
            history,
            source: Vec::new(),
            changes: Vec::new(),
            origin: Vec::new(),
            includes: Vec::new(),
            answers: Vec::new(),
            view: None,
            narratives: Vec::new(),
            cause: None,
            supersedes: None,
            intents: Vec::new(),
            relationship: None,
            testing_tier: None,
            planning_tier: None,
        };
        proposal.version = proposal.fingerprint(None);
        proposal
    }

    /// A version of a term: its word, its meaning, its body, its base,
    /// what it binds, and the old words it replaces, kept as [`replaces`]
    /// keeps them.
    pub fn term(
        name: &str,
        statement: &str,
        body: Option<String>,
        base: Option<String>,
        binding: &Binding,
        replaced: &[String],
    ) -> Proposal {
        let mut proposal = Proposal::new(Kind::Term, name, statement, Vec::new(), body, base, None);
        proposal.replaces = replaces(replaced);
        proposal.version = proposal.fingerprint(Some(binding));
        proposal
    }

    /// A version of a context: its name, its statement, its body, its
    /// base and the globs it owns, kept as [`crate::context::globs`] keeps
    /// them.
    pub fn context(
        name: &str,
        statement: &str,
        body: Option<String>,
        base: Option<String>,
        globs: &[String],
    ) -> Proposal {
        let mut proposal =
            Proposal::new(Kind::Context, name, statement, Vec::new(), body, base, None);
        proposal.paths = crate::context::globs(globs);
        proposal.version = proposal.fingerprint(None);
        proposal
    }

    /// The version of a context with the tiers that it gives, each by
    /// itself, and its fingerprint with them.
    pub fn giving_tiers(
        mut self,
        testing: Option<TestingTier>,
        planning: Option<PlanningTier>,
    ) -> Proposal {
        self.testing_tier = testing;
        self.planning_tier = planning;
        self.version = self.fingerprint(None);
        self
    }

    /// Whether the version gives a testing tier or a planning tier.
    pub fn gives_a_tier(&self) -> bool {
        self.testing_tier.is_some() || self.planning_tier.is_some()
    }

    /// The first 12 hexadecimal characters of the SHA-256 of its kind,
    /// name, statement, scenarios, body's fingerprint, base and, where
    /// it has them, its history, the repository or the context of a term,
    /// given as `binding` and none for a claim of another kind, the old
    /// words of a term, the globs of a context, its edges `source`, `changes`, `origin` and `includes`, the answers
    /// and the images of a narrative, the view and the narratives of an outline, its
    /// cause, each claim it supersedes with its reason, the intent
    /// versions it came from, how the two contexts of a relationship
    /// relate, and the two tiers of a context.
    pub fn fingerprint(&self, binding: Option<&Binding>) -> String {
        let content = serde_json::to_string(&Content {
            kind: self.kind,
            name: &self.name,
            statement: &self.statement,
            scenarios: &self.scenarios,
            body: self.body.as_deref(),
            base: self.base.as_deref(),
            history: self.history.as_ref(),
            repository: binding.and_then(Binding::repository),
            context: binding.and_then(Binding::context),
            replaces: &self.replaces,
            paths: &self.paths,
            source: &self.source,
            changes: &self.changes,
            origin: &self.origin,
            includes: &self.includes,
            answers: &self.answers,
            images: &self.images,
            view: self.view.as_deref(),
            narratives: &self.narratives,
            cause: self.cause.as_deref(),
            supersedes: self.supersedes.as_ref(),
            intents: &self.intents,
            relationship: self.relationship.as_ref(),
            testing_tier: self.testing_tier,
            planning_tier: self.planning_tier,
        })
        .expect("a version's content is JSON");
        crate::sha256_hex(content.as_bytes())[..12].to_owned()
    }

    /// The rules of a version's form: its name, its statement, what its
    /// kind needs, its history, and its version the fingerprint of its
    /// content. A version with scenarios is in the old form, valid as it
    /// was written, none of them empty. A version with none is in the new
    /// form: a decision needs a body. A version with a history has no base,
    /// and names as its successor another claim
    /// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
    /// A term binds one of `repositories` and `contexts`, the ones its
    /// entry binds, or the whole system where they are none
    /// ([`Binding::of_term`]), and only a term replaces words. A context owns one glob at least, each one time and
    /// sorted, and binds the repositories of its globs; only a context
    /// owns globs, and only a context gives a testing tier or a planning
    /// tier. A narrative has no scenarios and no history, and only a
    /// narrative includes claims and answers notes. Only an invariant, a
    /// decision or an assumption with no history supersedes other claims,
    /// each one time, with a reason of one line, which each claim of a
    /// list gives.
    pub fn check(&self, repositories: &[String], contexts: &[String]) -> Result<(), String> {
        check_name(&self.name)?;
        check_statement(&self.statement)?;
        match &self.history {
            None if self.scenarios.is_empty() => check_kind(self.kind, self.body.as_deref())?,
            None => check_scenarios(&self.scenarios)?,
            Some(history) => check_history(self, history)?,
        }
        let binding = (self.kind == Kind::Term)
            .then(|| Binding::of_term(&self.name, repositories, contexts))
            .transpose()?;
        if self.kind == Kind::Term {
            if !self.scenarios.is_empty() || self.history.is_some() {
                return Err("a term has no scenarios and no history".to_owned());
            }
            check_replaces(&self.name, &self.replaces)?;
        } else if !self.replaces.is_empty() {
            return Err(format!(
                "only a term replaces words: {} is {} {}",
                self.name,
                article(self.kind),
                self.kind.as_str()
            ));
        }
        if self.kind == Kind::Narrative && (!self.scenarios.is_empty() || self.history.is_some()) {
            return Err("a narrative has no scenarios and no history".to_owned());
        }
        self.check_paths(repositories)?;
        self.check_tier(self.testing_tier)?;
        self.check_tier(self.planning_tier)?;
        self.check_edges()?;
        self.check_narrative()?;
        check_images(&self.images)?;
        self.check_outline()?;
        self.check_supersedes()?;
        self.check_relationship()?;
        let fingerprint = self.fingerprint(binding.as_ref());
        if self.version != fingerprint {
            return Err(format!(
                "its version {} is not the fingerprint of its content, {fingerprint}",
                self.version
            ));
        }
        Ok(())
    }
}

impl Proposal {
    /// The globs of a context: one at least, each in its form, each one
    /// time and sorted, and its repositories the ones its entry binds.
    fn check_paths(&self, repositories: &[String]) -> Result<(), String> {
        if self.kind != Kind::Context {
            if self.paths.is_empty() {
                return Ok(());
            }
            return Err(format!(
                "only a context owns paths: {} is {} {}",
                self.name,
                article(self.kind),
                self.kind.as_str()
            ));
        }
        if !self.scenarios.is_empty() || self.history.is_some() {
            return Err("a context has no scenarios and no history".to_owned());
        }
        if self.paths.is_empty() {
            return Err(format!(
                "a context owns one glob at least, with --path <repository>:<pattern>: {} owns none",
                self.name
            ));
        }
        for glob in &self.paths {
            crate::context::glob(glob)?;
        }
        if self.paths != crate::context::globs(&self.paths) {
            return Err("a context keeps each glob one time, sorted".to_owned());
        }
        let named = crate::context::repositories(&self.paths);
        if repositories != named.as_slice() {
            return Err(format!(
                "a context binds the repositories of its globs: {} binds {}, and its globs name {}",
                self.name,
                crate::repository::words(repositories),
                crate::repository::words(&named)
            ));
        }
        Ok(())
    }

    /// A tier is a context's alone.
    fn check_tier<T: Tier>(&self, tier: Option<T>) -> Result<(), String> {
        if tier.is_none() || self.kind == Kind::Context {
            return Ok(());
        }
        Err(only_a_context_gives::<T>(&self.name, self.kind))
    }

    /// The form of its edges: each edge to a claim `<name>@<version>` of
    /// another claim, each one time; `changes` only on a decision; each
    /// origin in its form, each one time.
    fn check_edges(&self) -> Result<(), String> {
        if !self.changes.is_empty() && self.kind != Kind::Decision {
            return Err(format!(
                "only a decision changes claims: {} is {} {}",
                self.name,
                article(self.kind),
                self.kind.as_str()
            ));
        }
        let cause: Vec<String> = self.cause.iter().cloned().collect();
        for (flag, edges) in [
            ("source", &self.source),
            ("changes", &self.changes),
            ("includes", &self.includes),
            ("cause", &cause),
        ] {
            for (at, stored) in edges.iter().enumerate() {
                let (name, _) = edge(stored)?;
                if name == self.name {
                    return Err(format!(
                        "a version names a version of its own claim with --amends, not with --{flag}: {stored}"
                    ));
                }
                if edges[..at].contains(stored) {
                    return Err(format!(
                        "a version keeps each edge one time: --{flag} {stored} is twice"
                    ));
                }
            }
        }
        for (at, origin) in self.origin.iter().enumerate() {
            origin.check()?;
            if self.origin[..at].contains(origin) {
                return Err(format!(
                    "a version keeps each edge one time: --origin {} is twice",
                    origin.words()
                ));
            }
        }
        let elaborations: Vec<String> = self
            .origin
            .iter()
            .filter(|origin| matches!(origin, Origin::Elaboration { .. }))
            .map(Origin::words)
            .collect();
        if elaborations.len() > 1 {
            return Err(format!(
                "a version came from one elaboration at most: {} names {}",
                self.name,
                elaborations.join(" and ")
            ));
        }
        Ok(())
    }

    /// What only a narrative has, the claims it includes, and the notes a
    /// version answers, each note one time and each answer in its form.
    /// Which kind of version answers notes is the judge's, by its rule set
    /// (a-note-is-on-a-paragraph-of-any-claims-version).
    fn check_narrative(&self) -> Result<(), String> {
        if self.kind != Kind::Narrative && !self.includes.is_empty() {
            return Err(format!(
                "only a narrative includes claims: {} is {} {}",
                self.name,
                article(self.kind),
                self.kind.as_str()
            ));
        }
        for (at, answer) in self.answers.iter().enumerate() {
            answer.check()?;
            if self.answers[..at]
                .iter()
                .any(|before| before.note == answer.note)
            {
                return Err(format!(
                    "a version answers each note one time: it answers {} twice",
                    answer.note
                ));
            }
        }
        Ok(())
    }
}

/// The form of a version's images: each the 64 lowercase hexadecimal
/// characters of the SHA-256 of an image's bytes, and each one time.
/// Which kind of version names images is the judge's, by its rule set
/// (an-entry-is-judged-by-the-rules-it-was-written-under).
fn check_images(images: &[String]) -> Result<(), String> {
    for (at, image) in images.iter().enumerate() {
        let fingerprint = image.len() == 64
            && image
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
        if !fingerprint {
            return Err(format!(
                "an image is named by the 64 lowercase hexadecimal characters of its SHA-256: {image} is not"
            ));
        }
        if images[..at].contains(image) {
            return Err(format!(
                "a version names each image one time: it names {image} twice"
            ));
        }
    }
    Ok(())
}

impl Proposal {
    /// What only an outline has: the view it computes, `book`, and the
    /// narratives it holds, each `<name>@<version>` of another claim and
    /// each narrative one time. Whether it may hold none is the judge's, by
    /// its rule set (an-entry-is-judged-by-the-rules-it-was-written-under).
    fn check_outline(&self) -> Result<(), String> {
        if self.kind != Kind::Outline {
            if !self.narratives.is_empty() {
                return Err(format!(
                    "only an outline holds narratives: {} is {} {}",
                    self.name,
                    article(self.kind),
                    self.kind.as_str()
                ));
            }
            if self.view.is_some() {
                return Err(format!(
                    "only an outline names a view: {} is {} {}",
                    self.name,
                    article(self.kind),
                    self.kind.as_str()
                ));
            }
            return Ok(());
        }
        if !self.scenarios.is_empty() || self.history.is_some() {
            return Err("an outline has no scenarios and no history".to_owned());
        }
        match self.view.as_deref() {
            None => {
                return Err(format!(
                    "an outline names its view, with --view {BOOK}: {} names none",
                    self.name
                ))
            }
            Some(BOOK) => {}
            Some(other) => {
                return Err(format!(
                    "the view of an outline is {BOOK}: boom computes no view {other}"
                ))
            }
        }
        let mut held: Vec<&str> = Vec::with_capacity(self.narratives.len());
        for stored in &self.narratives {
            let (name, _) = edge(stored)?;
            if name == self.name {
                return Err(format!(
                    "a version names a version of its own claim with --amends, not with --narrative: {stored}"
                ));
            }
            if held.contains(&name) {
                return Err(format!("the outline holds {name} two times"));
            }
            held.push(name);
        }
        Ok(())
    }

    /// The claims it supersedes: each an edge `<name>@<version>` of
    /// another claim, no claim twice, from an invariant, a decision or an
    /// assumption with no history, with a reason of one line, which each
    /// claim of a list gives.
    fn check_supersedes(&self) -> Result<(), String> {
        let Some(supersedes) = &self.supersedes else {
            return Ok(());
        };
        let supersessions = self.supersessions();
        let Some(first) = supersessions.first() else {
            return Err(format!(
                "a list of superseded claims names one at least: {} lists none",
                self.name
            ));
        };
        let mut named: Vec<&str> = Vec::with_capacity(supersessions.len());
        for supersession in supersessions {
            let (name, _) = edge(&supersession.claim)?;
            if name == self.name {
                return Err(format!(
                    "{NOT_ITSELF}, and a version of its own claim amends it, with --amends: {} supersedes {}",
                    self.name, supersession.claim
                ));
            }
            if named.contains(&name) {
                return Err(format!(
                    "a version supersedes each claim one time: {} supersedes {name} twice",
                    self.name
                ));
            }
            named.push(name);
        }
        if !supersedes_kind(self.kind) {
            return Err(format!(
                "{SUPERSEDED_KINDS}, by one of those kinds: {} is {} {}",
                self.name,
                article(self.kind),
                self.kind.as_str()
            ));
        }
        if self.history.is_some() {
            return Err(format!(
                "a version that comes in as history supersedes no claim: {} supersedes {}",
                self.name, first.claim
            ));
        }
        for supersession in supersessions {
            match (&supersession.reason, supersedes) {
                (Some(reason), _) => check_reason(reason)?,
                (None, Supersedes::One(_)) => {}
                (None, Supersedes::List(_)) => {
                    return Err(format!(
                        "each claim of a list of superseded claims gives its reason: {} gives none",
                        supersession.claim
                    ))
                }
            }
        }
        Ok(())
    }
}

impl Proposal {
    /// What only a relationship has: how its two contexts relate, in its
    /// form. It has no scenarios and no history, and it came from no
    /// elaboration, since version 8 of the store holds no such origin.
    fn check_relationship(&self) -> Result<(), String> {
        let relationship = match (self.kind, &self.relationship) {
            (Kind::Relationship, Some(relationship)) => relationship,
            (Kind::Relationship, None) => {
                return Err(format!(
                    "a relationship says how its two contexts relate: {} does not",
                    self.name
                ))
            }
            (_, None) => return Ok(()),
            (_, Some(_)) => {
                return Err(format!(
                    "only a relationship says how two contexts relate: {} is {} {}",
                    self.name,
                    article(self.kind),
                    self.kind.as_str()
                ))
            }
        };
        if !self.scenarios.is_empty() || self.history.is_some() {
            return Err("a relationship has no scenarios and no history".to_owned());
        }
        if self.elaboration().is_some() {
            return Err(NO_ELABORATION.to_owned());
        }
        relationship.check()
    }
}

/// The words of a refusal of a relationship that names an elaboration.
pub const NO_ELABORATION: &str =
    "a relationship names no elaboration as its origin: it names a file or a commit";

/// The words of a refusal of the tier `T` on the claim `name`, of a kind
/// that is no context.
pub fn only_a_context_gives<T: Tier>(name: &str, kind: Kind) -> String {
    format!(
        "only a context gives a {}: {name} is {} {}",
        T::WORDS,
        article(kind),
        kind.as_str()
    )
}

/// The article of a kind's name, `an invariant` or `a term`.
pub fn article(kind: Kind) -> &'static str {
    match kind {
        Kind::Invariant | Kind::Assumption | Kind::Outline => "an",
        Kind::Decision | Kind::Term | Kind::Context | Kind::Narrative | Kind::Relationship => "a",
    }
}

/// Old words as a term keeps them: each with its runs of whitespace one
/// space, in lowercase, one time, in the order of the alphabet.
pub fn replaces(words: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = words
        .iter()
        .map(|word| {
            word.split([' ', '\t'])
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
        })
        .collect();
    kept.sort();
    kept.dedup();
    kept
}

/// The word of a term, as a file writes it: its name's words joined by
/// spaces, `drive log` for `drive-log`.
pub fn word(name: &str) -> String {
    name.replace('-', " ")
}

/// A term's old words: none empty, each one line, as [`replaces`] keeps
/// them, and none the word of the term.
pub fn check_replaces(name: &str, replaces: &[String]) -> Result<(), String> {
    for old in replaces {
        if old.contains(['\n', '\r']) {
            return Err(format!(
                "an old word is one line: {old:?} holds a line break"
            ));
        }
        if !old.chars().any(char::is_alphanumeric) {
            return Err("an old word holds a letter or a digit: one is empty".to_owned());
        }
        if word(old) == word(name) {
            return Err(format!(
                "a term does not replace its own word: {name} replaces {old:?}"
            ));
        }
    }
    if replaces != self::replaces(replaces).as_slice() {
        return Err(
            "a term keeps its old words each one time, in lowercase, in the order of the alphabet"
                .to_owned(),
        );
    }
    Ok(())
}

/// A version that comes in as history: no base, no empty scenario, and
/// a successor that is a name other than its own.
fn check_history(proposal: &Proposal, history: &History) -> Result<(), String> {
    let name = &proposal.name;
    if let Some(base) = &proposal.base {
        return Err(format!(
            "a version that comes in as history has no base: {name} amends {base}"
        ));
    }
    if proposal
        .scenarios
        .iter()
        .any(|scenario| scenario.trim().is_empty())
    {
        return Err("a scenario of an old version is empty".to_owned());
    }
    if let Some(by) = &history.by {
        check_name(by).map_err(|why| format!("its successor: {why}"))?;
        if by == name {
            return Err(format!(
                "a version that comes in as history names a successor other than itself: {name} names {by}"
            ));
        }
    }
    Ok(())
}

/// A name is kebab case: lowercase letters and digits in words joined by
/// single hyphens.
pub fn check_name(name: &str) -> Result<(), String> {
    let kebab = !name.is_empty()
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
    if kebab {
        Ok(())
    } else {
        Err(format!(
            "a name is kebab case, lowercase letters and digits in words joined by single hyphens: {name:?} is not"
        ))
    }
}

/// A statement is one line of words.
pub fn check_statement(statement: &str) -> Result<(), String> {
    if statement.contains(['\n', '\r']) {
        Err("a statement is one line: this one holds a line break".to_owned())
    } else if statement.trim().is_empty() {
        Err("a statement is one line of words: this one is empty".to_owned())
    } else {
        Ok(())
    }
}

/// What a version in the new form needs for its kind: every kind a
/// statement; a decision a body too, its context, options, outcome and
/// consequences; a narrative a body, its Markdown text. An invariant's
/// body and an assumption's are optional.
pub fn check_kind(kind: Kind, body: Option<&str>) -> Result<(), String> {
    match (kind, body) {
        (Kind::Decision, None) => Err(
            "a decision needs a body: its context, options, outcome and consequences, with --body"
                .to_owned(),
        ),
        (Kind::Narrative, None) => {
            Err("a narrative needs a body: its Markdown text, with --body".to_owned())
        }
        _ => Ok(()),
    }
}

/// An old version's scenarios: none of them is empty.
pub fn check_scenarios(scenarios: &[String]) -> Result<(), String> {
    if scenarios.iter().any(|scenario| scenario.trim().is_empty()) {
        Err("a scenario of an old version is empty".to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn money(statement: &str, base: Option<&str>) -> Proposal {
        Proposal::new(
            Kind::Invariant,
            "money-has-currency",
            statement,
            vec!["Given an amount, it names its currency.".to_owned()],
            None,
            base.map(str::to_owned),
            None,
        )
    }

    fn superseded(by: Option<&str>) -> History {
        History {
            status: HistoryStatus::Superseded,
            by: by.map(str::to_owned),
        }
    }

    fn floats(scenarios: Vec<String>, history: Option<History>) -> Proposal {
        Proposal::new(
            Kind::Decision,
            "amounts-as-floats",
            "Amounts are floats.",
            scenarios,
            None,
            None,
            history,
        )
    }

    #[test]
    fn a_name_is_kebab_case() {
        for name in ["money-has-currency", "billing", "rule-2", "a1-b2-c3"] {
            assert_eq!(check_name(name), Ok(()), "{name}");
        }
        for name in [
            "Refund_Within",
            "refund_within",
            "Money",
            "-money",
            "money-",
            "money--currency",
            "",
            "money currency",
        ] {
            let refused = check_name(name).unwrap_err();
            assert!(
                refused.starts_with("a name is kebab case"),
                "{name}: {refused}"
            );
        }
    }

    #[test]
    fn a_statement_is_one_line() {
        assert_eq!(check_statement("Every amount names its currency."), Ok(()));
        for statement in ["Two\nlines.", "Two\r\nlines.", "Cr\rlines."] {
            let refused = check_statement(statement).unwrap_err();
            assert!(refused.starts_with("a statement is one line"), "{refused}");
        }
        assert!(check_statement("  ").is_err());
    }

    #[test]
    fn a_new_version_needs_what_its_kind_needs() {
        // A new version has no scenarios: an invariant needs a statement.
        let invariant = Proposal::new(
            Kind::Invariant,
            "money-has-currency",
            "Every amount names its currency.",
            Vec::new(),
            None,
            None,
            None,
        );
        assert_eq!(invariant.check(&[], &[]), Ok(()));
        let written = serde_json::to_string(&invariant).unwrap();
        assert!(!written.contains("scenarios"), "{written}");
        // A decision needs a body too.
        let refused = floats(Vec::new(), None).check(&[], &[]).unwrap_err();
        assert!(refused.starts_with("a decision needs a body"), "{refused}");
        let mut with_body = floats(Vec::new(), None);
        with_body.body = Some("a".repeat(64));
        with_body.version = with_body.fingerprint(None);
        assert_eq!(with_body.check(&[], &[]), Ok(()));
        // An old version keeps its scenarios, none of them empty.
        assert!(check_scenarios(&[String::new()]).is_err());
        assert_eq!(check_scenarios(&["Given x, then y.".to_owned()]), Ok(()));
        assert_eq!(
            floats(vec!["Given x, then y.".to_owned()], None).check(&[], &[]),
            Ok(())
        );
    }

    #[test]
    fn a_version_is_the_fingerprint_of_its_content() {
        let first = money("Every amount names its currency.", None);
        assert_eq!(first.version.len(), 12);
        assert!(first.version.chars().all(|c| c.is_ascii_hexdigit()));
        let expected = crate::sha256_hex(
            br#"{"kind":"invariant","name":"money-has-currency","statement":"Every amount names its currency.","scenarios":["Given an amount, it names its currency."],"body":null,"base":null}"#,
        );
        assert_eq!(first.version, expected[..12]);
        assert_eq!(first, money("Every amount names its currency.", None));
        assert_ne!(
            first.version,
            money("Every amount names one currency.", None).version
        );
        assert_eq!(first.check(&[], &[]), Ok(()));
        let mut forged = first.clone();
        forged.version = "000000000000".to_owned();
        assert!(forged
            .check(&[], &[])
            .unwrap_err()
            .contains("not the fingerprint"));
    }

    #[test]
    fn the_base_is_part_of_a_versions_content() {
        let words = "Every amount names its currency.";
        let first = money(words, None);
        let on_base = money(words, Some(&first.version));
        assert_ne!(first.version, on_base.version);
        assert_ne!(on_base.version, money(words, Some("aaaaaaaaaaaa")).version);
    }

    #[test]
    fn history_is_part_of_a_versions_content() {
        let scenarios = vec!["Given an amount, then it is a float.".to_owned()];
        let standing = floats(scenarios.clone(), None);
        let history = floats(
            scenarios.clone(),
            Some(superseded(Some("amounts-in-cents"))),
        );
        assert_ne!(standing.version, history.version);
        let deprecated = floats(
            scenarios.clone(),
            Some(History {
                status: HistoryStatus::Deprecated,
                by: None,
            }),
        );
        assert_ne!(history.version, deprecated.version);
        let by_another = floats(scenarios, Some(superseded(Some("amounts-in-pence"))));
        assert_ne!(history.version, by_another.version);
        let expected = crate::sha256_hex(
            br#"{"kind":"decision","name":"amounts-as-floats","statement":"Amounts are floats.","scenarios":["Given an amount, then it is a float."],"body":null,"base":null,"history":{"status":"superseded","by":"amounts-in-cents"}}"#,
        );
        assert_eq!(history.version, expected[..12]);
        assert_eq!(history.check(&[], &[]), Ok(()));
    }

    #[test]
    fn no_history_keeps_the_fingerprint_it_had() {
        let version = money("Every amount names its currency.", None);
        let expected = crate::sha256_hex(
            br#"{"kind":"invariant","name":"money-has-currency","statement":"Every amount names its currency.","scenarios":["Given an amount, it names its currency."],"body":null,"base":null}"#,
        );
        assert_eq!(version.version, expected[..12]);
        let written = serde_json::to_string(&version).unwrap();
        assert!(!written.contains("history"), "{written}");
        assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), version);
    }

    #[test]
    fn a_history_version_needs_no_scenario() {
        let history = floats(Vec::new(), Some(superseded(Some("amounts-in-cents"))));
        assert!(history.scenarios.is_empty());
        assert_eq!(history.check(&[], &[]), Ok(()));
        let rejected = floats(
            Vec::new(),
            Some(History {
                status: HistoryStatus::Rejected,
                by: None,
            }),
        );
        assert_eq!(rejected.check(&[], &[]), Ok(()));
        let accepted = floats(Vec::new(), None);
        assert!(accepted
            .check(&[], &[])
            .unwrap_err()
            .starts_with("a decision needs a body"));
        let empty = floats(vec![" ".to_owned()], Some(superseded(None)));
        assert!(empty.check(&[], &[]).is_err());
        for by in ["Amounts_In_Cents", "amounts-as-floats"] {
            let refused = floats(Vec::new(), Some(superseded(Some(by))))
                .check(&[], &[])
                .unwrap_err();
            assert!(refused.contains(by), "{refused}");
        }
    }

    fn with_edges(source: &[&str], changes: &[&str], origin: Vec<Origin>) -> Proposal {
        let mut decision = floats(Vec::new(), None);
        decision.body = Some("a".repeat(64));
        decision.source = source.iter().map(|edge| (*edge).to_owned()).collect();
        decision.changes = changes.iter().map(|edge| (*edge).to_owned()).collect();
        decision.origin = origin;
        decision.version = decision.fingerprint(None);
        decision
    }

    fn git(path: &str) -> Origin {
        Origin::Git {
            repository: "sluice".to_owned(),
            commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
            path: path.to_owned(),
        }
    }

    #[test]
    fn the_edges_are_part_of_a_versions_content() {
        let none = with_edges(&[], &[], Vec::new());
        let source = with_edges(&["money-has-currency@aaaaaaaaaaaa"], &[], Vec::new());
        let changes = with_edges(&[], &["money-has-currency@aaaaaaaaaaaa"], Vec::new());
        let origin = with_edges(&[], &[], vec![git("design/overview.svg")]);
        let versions = [&none, &source, &changes, &origin].map(|v| v.version.clone());
        for (at, version) in versions.iter().enumerate() {
            assert!(!versions[..at].contains(version), "{versions:?}");
        }
        for version in [&none, &source, &changes, &origin] {
            assert_eq!(version.check(&[], &[]), Ok(()), "{version:?}");
        }
        // A version with no edge writes none, and keeps its content.
        let written = serde_json::to_string(&none).unwrap();
        for edge in ["source", "changes", "origin"] {
            assert!(!written.contains(edge), "{written}");
        }
        let written = serde_json::to_string(&origin).unwrap();
        assert!(
            written.ends_with(r#""origin":[{"git":{"repository":"sluice","commit":"0123456789abcdef0123456789abcdef01234567","path":"design/overview.svg"}}]}"#),
            "{written}"
        );
        assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), origin);
    }

    #[test]
    fn the_cause_is_part_of_the_content() {
        let mut plain = money("Each amount names its currency.", None);
        let without = plain.version.clone();
        plain.cause = Some("names-no-plan@aaaaaaaaaaaa".to_owned());
        let with = plain.fingerprint(None);
        assert_ne!(without, with);
        plain.cause = Some("names-no-plan@bbbbbbbbbbbb".to_owned());
        assert_ne!(plain.fingerprint(None), with);
    }

    #[test]
    fn an_edge_to_a_claim_in_its_form() {
        for edge in [
            "money-has-currency",
            "Money@aaaaaaaaaaaa",
            "money@AAAAAAAAAAAA",
            "money@aaa",
            "https://example.com/model",
        ] {
            let refused = with_edges(&[edge], &[], Vec::new())
                .check(&[], &[])
                .unwrap_err();
            assert!(
                refused.starts_with("an edge names a claim of the store"),
                "{edge}: {refused}"
            );
        }
        let twice = with_edges(
            &["money@aaaaaaaaaaaa", "money@aaaaaaaaaaaa"],
            &[],
            Vec::new(),
        );
        assert!(twice
            .check(&[], &[])
            .unwrap_err()
            .contains("each edge one time"));
        let own = with_edges(&["amounts-as-floats@aaaaaaaaaaaa"], &[], Vec::new());
        assert!(own.check(&[], &[]).unwrap_err().contains("with --amends"));
        let mut invariant = money("Every amount names its currency.", None);
        invariant.changes = vec!["amounts-as-floats@aaaaaaaaaaaa".to_owned()];
        invariant.version = invariant.fingerprint(None);
        assert!(invariant
            .check(&[], &[])
            .unwrap_err()
            .starts_with("only a decision changes claims"));
    }

    #[test]
    fn an_origin_in_its_form() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(
            Origin::git(&format!("git:sluice@{commit}:design/overview.svg")),
            Ok(git("design/overview.svg"))
        );
        for (reference, words) in [
            ("sluice@x:y", "a reference to a commit is"),
            ("git:sluice", "names no commit"),
            (&format!("git:sluice@{commit}") as &str, "names no path"),
            (
                "git:sluice@1a2b3c:a.svg",
                "a commit has 40 hexadecimal characters",
            ),
            (&format!("git:Sluice@{commit}:a.svg"), "kebab case"),
            (&format!("git:sluice@{commit}:"), "names the path of a file"),
            (
                &format!("git:sluice@{commit}:../a.svg"),
                "relative, with no `..`",
            ),
            (
                &format!("git:sluice@{commit}:/a.svg"),
                "relative, with no `..`",
            ),
            (
                &format!("git:sluice@{commit}:a//b.svg"),
                "relative, with no `..`",
            ),
        ] {
            let refused = Origin::git(reference).unwrap_err();
            assert!(refused.contains(words), "{reference}: {refused}");
        }
        let file = |name: &str, fingerprint: &str| Origin::File {
            name: name.to_owned(),
            fingerprint: fingerprint.to_owned(),
        };
        let fingerprint = crate::sha256_hex(b"<svg/>");
        assert_eq!(file("mockup.svg", &fingerprint).check(), Ok(()));
        assert!(file("a/mockup.svg", &fingerprint).check().is_err());
        assert!(file("", &fingerprint).check().is_err());
        assert!(file("mockup.svg", &fingerprint[..12]).check().is_err());
        let twice = with_edges(&[], &[], vec![git("a.svg"), git("a.svg")]);
        assert!(twice
            .check(&[], &[])
            .unwrap_err()
            .contains("each edge one time"));
    }

    fn overview(globs: &[&str]) -> Proposal {
        let globs: Vec<String> = globs.iter().map(|glob| (*glob).to_owned()).collect();
        Proposal::context(
            "sluice-overview",
            "The overview that a reader of the queue sees.",
            None,
            None,
            &globs,
        )
    }

    #[test]
    fn the_globs_of_a_context_are_part_of_its_content() {
        let one = overview(&["sluice:src/overview*.rs"]);
        let expected = crate::sha256_hex(
            br#"{"kind":"context","name":"sluice-overview","statement":"The overview that a reader of the queue sees.","scenarios":[],"body":null,"base":null,"paths":["sluice:src/overview*.rs"]}"#,
        );
        assert_eq!(one.version, expected[..12]);
        let two = overview(&["sluice:src/overview*.rs", "flume:src/status.rs"]);
        assert_ne!(one.version, two.version);
        assert_eq!(
            two.version,
            overview(&["flume:src/status.rs", "sluice:src/overview*.rs"]).version
        );
        assert_eq!(one.check(&["sluice".to_owned()], &[]), Ok(()));
        assert_eq!(
            two.check(&["flume".to_owned(), "sluice".to_owned()], &[]),
            Ok(())
        );
        let refused = one.check(&["flume".to_owned()], &[]).unwrap_err();
        assert!(
            refused.starts_with("a context binds the repositories of its globs"),
            "{refused}"
        );
        let written = serde_json::to_string(&one).unwrap();
        assert!(
            written.contains(r#""paths":["sluice:src/overview*.rs"]"#),
            "{written}"
        );
        assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), one);
    }

    #[test]
    fn a_context_owns_one_glob_at_least_and_only_a_context_owns_globs() {
        let none = overview(&[]);
        assert!(none
            .check(&[], &[])
            .unwrap_err()
            .starts_with("a context owns one glob at least"));
        let mut unsorted = overview(&["sluice:a.rs"]);
        unsorted.paths = vec!["sluice:b.rs".to_owned(), "sluice:a.rs".to_owned()];
        unsorted.version = unsorted.fingerprint(None);
        assert!(unsorted
            .check(&["sluice".to_owned()], &[])
            .unwrap_err()
            .contains("each glob one time, sorted"));
        let mut invariant = money("Every amount names its currency.", None);
        invariant.paths = vec!["sluice:a.rs".to_owned()];
        invariant.version = invariant.fingerprint(None);
        assert!(invariant
            .check(&[], &[])
            .unwrap_err()
            .starts_with("only a context owns paths"));
        // A version with no glob writes none, and keeps its content.
        let written =
            serde_json::to_string(&money("Every amount names its currency.", None)).unwrap();
        assert!(!written.contains("paths"), "{written}");
    }

    fn superseding(kind: Kind, claim: &str, reason: Option<&str>) -> Proposal {
        let mut version = Proposal::new(
            kind,
            "invoice-writers",
            "Only billing and refunds write invoices.",
            Vec::new(),
            (kind == Kind::Decision).then(|| "a".repeat(64)),
            None,
            None,
        );
        version.supersedes = Some(Supersedes::One(Supersession {
            claim: claim.to_owned(),
            reason: reason.map(str::to_owned),
        }));
        version.version = version.fingerprint(None);
        version
    }

    #[test]
    fn a_supersession_is_part_of_the_content() {
        let target = "billing-owns-invoices@aaaaaaaaaaaa";
        let none = Proposal::new(
            Kind::Invariant,
            "invoice-writers",
            "Only billing and refunds write invoices.",
            Vec::new(),
            None,
            None,
            None,
        );
        let bare = superseding(Kind::Invariant, target, None);
        let one = superseding(Kind::Invariant, target, Some("Refunds issue credit notes."));
        let again = superseding(Kind::Invariant, target, Some("Refunds issue credit notes."));
        let other = superseding(Kind::Invariant, target, Some("A duplicate."));
        assert_eq!(one.version, again.version);
        let versions = [&none, &bare, &one, &other].map(|v| v.version.clone());
        for (at, version) in versions.iter().enumerate() {
            assert!(!versions[..at].contains(version), "{versions:?}");
        }
        // A version that supersedes nothing writes no field, and keeps the
        // fingerprint it had.
        let expected = crate::sha256_hex(
            br#"{"kind":"invariant","name":"invoice-writers","statement":"Only billing and refunds write invoices.","scenarios":[],"body":null,"base":null}"#,
        );
        assert_eq!(none.version, expected[..12]);
        assert!(!serde_json::to_string(&none).unwrap().contains("supersedes"));
        // The supersession is the content's last field, its reason only
        // where given.
        let expected = crate::sha256_hex(
            br#"{"kind":"invariant","name":"invoice-writers","statement":"Only billing and refunds write invoices.","scenarios":[],"body":null,"base":null,"supersedes":{"claim":"billing-owns-invoices@aaaaaaaaaaaa","reason":"Refunds issue credit notes."}}"#,
        );
        assert_eq!(one.version, expected[..12]);
        let written = serde_json::to_string(&bare).unwrap();
        assert!(
            written.ends_with(r#""supersedes":{"claim":"billing-owns-invoices@aaaaaaaaaaaa"}}"#),
            "{written}"
        );
        for version in [&bare, &one] {
            assert_eq!(version.check(&[], &[]), Ok(()), "{version:?}");
            let written = serde_json::to_string(version).unwrap();
            assert_eq!(
                &serde_json::from_str::<Proposal>(&written).unwrap(),
                version
            );
        }
    }

    #[test]
    fn a_supersession_has_its_form() {
        for kind in [Kind::Invariant, Kind::Decision, Kind::Assumption] {
            let version = superseding(kind, "billing-owns-invoices@aaaaaaaaaaaa", None);
            assert_eq!(version.check(&[], &[]), Ok(()), "{kind:?}");
        }
        for claim in ["billing-owns-invoices", "Billing@aaaaaaaaaaaa", "x@aaa"] {
            let refused = superseding(Kind::Invariant, claim, None)
                .check(&[], &[])
                .unwrap_err();
            assert!(
                refused.starts_with("an edge names a claim of the store"),
                "{claim}: {refused}"
            );
        }
        let itself = superseding(Kind::Invariant, "invoice-writers@aaaaaaaaaaaa", None);
        let refused = itself.check(&[], &[]).unwrap_err();
        assert!(refused.starts_with(NOT_ITSELF), "{refused}");
        let mut term = Proposal::term(
            "invoice-writers",
            "Who writes invoices.",
            None,
            None,
            &Binding::System,
            &[],
        );
        term.supersedes = Some(Supersedes::One(Supersession {
            claim: "owner@aaaaaaaaaaaa".to_owned(),
            reason: None,
        }));
        term.version = term.fingerprint(None);
        let refused = term.check(&[], &[]).unwrap_err();
        assert!(refused.starts_with(SUPERSEDED_KINDS), "{refused}");
        let mut history = floats(Vec::new(), Some(superseded(Some("amounts-in-cents"))));
        history.supersedes = Some(Supersedes::One(Supersession {
            claim: "amounts-in-pence@aaaaaaaaaaaa".to_owned(),
            reason: None,
        }));
        history.version = history.fingerprint(None);
        let refused = history.check(&[], &[]).unwrap_err();
        assert!(refused.contains("history supersedes no claim"), "{refused}");
        for (reason, words) in [
            ("Two\nlines.", "a reason is one line"),
            ("Cr\rlines.", "a reason is one line"),
            ("  ", "a reason is one line of words"),
            ("", "a reason is one line of words"),
        ] {
            let refused = superseding(
                Kind::Invariant,
                "billing-owns-invoices@aaaaaaaaaaaa",
                Some(reason),
            )
            .check(&[], &[])
            .unwrap_err();
            assert!(refused.starts_with(words), "{reason:?}: {refused}");
        }
    }

    /// A version of `refund-within-payment` that supersedes `claims`, each
    /// with its reason, in a list.
    fn listing(claims: &[(&str, Option<&str>)]) -> Proposal {
        let mut version = Proposal::new(
            Kind::Invariant,
            "refund-within-payment",
            "A refund is never more than what is left of its payment.",
            Vec::new(),
            None,
            Some("5d1c3b2a9f8e".to_owned()),
            None,
        );
        version.supersedes = Some(Supersedes::List(
            claims
                .iter()
                .map(|(claim, reason)| Supersession {
                    claim: (*claim).to_owned(),
                    reason: reason.map(str::to_owned),
                })
                .collect(),
        ));
        version.version = version.fingerprint(None);
        version
    }

    /// The version of the published example of `v8.Proposed` that
    /// supersedes two claims is the fingerprint of its content, each claim
    /// in its order with its reason, and it reads and writes back as it
    /// was.
    #[test]
    fn several_claims_in_the_content() {
        let total = (
            "no-refund-over-the-total@c9eb54c4520d",
            Some("It follows from this one."),
        );
        let names = (
            "a-refund-names-its-payment@3f2a9c1d7e4b",
            Some("The payment bounds the refund, so each refund names it."),
        );
        let version = listing(&[total, names]);
        assert_eq!(version.version, "2191cdb625f6");
        assert_eq!(version.check(&[], &[]), Ok(()));
        let claims: Vec<&str> = version
            .supersessions()
            .iter()
            .map(|one| one.claim.as_str())
            .collect();
        assert_eq!(claims, [total.0, names.0]);
        assert_ne!(listing(&[names, total]).version, version.version);
        let written = serde_json::to_string(&version).unwrap();
        assert!(
            written.contains(r#""supersedes":[{"claim":"no-refund-over-the-total@c9eb54c4520d","reason":"It follows from this one."},{"#),
            "{written}"
        );
        assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), version);
        // A list of one is not the one object: each keeps its own form and
        // its own fingerprint.
        let one = listing(&[total]);
        let mut object = one.clone();
        object.supersedes = Some(Supersedes::One(one.supersessions()[0].clone()));
        object.version = object.fingerprint(None);
        assert_ne!(object.version, one.version);
        assert_eq!(object.supersessions(), one.supersessions());
        assert!(
            Proposal::new(Kind::Invariant, "a", "A.", Vec::new(), None, None, None)
                .supersessions()
                .is_empty()
        );
    }

    #[test]
    fn a_list_of_supersessions_has_its_form() {
        let reason = Some("It follows.");
        let refused =
            |claims: &[(&str, Option<&str>)]| listing(claims).check(&[], &[]).unwrap_err();
        for (claims, words) in [
            (vec![], "a list of superseded claims names one at least"),
            (
                vec![("a-claim@aaaaaaaaaaaa", reason), ("a-claim@bbbbbbbbbbbb", reason)],
                "a version supersedes each claim one time: refund-within-payment supersedes a-claim twice",
            ),
            (
                vec![
                    ("a-claim@aaaaaaaaaaaa", reason),
                    ("refund-within-payment@bbbbbbbbbbbb", reason),
                ],
                NOT_ITSELF,
            ),
            (
                vec![("a-claim@aaaaaaaaaaaa", reason), ("another@bbbbbbbbbbbb", None)],
                "each claim of a list of superseded claims gives its reason: another@bbbbbbbbbbbb gives none",
            ),
            (
                vec![
                    ("a-claim@aaaaaaaaaaaa", reason),
                    ("another@bbbbbbbbbbbb", Some("Two\nlines.")),
                ],
                "a reason is one line",
            ),
            (
                vec![("a-claim@aaaaaaaaaaaa", reason), ("another", reason)],
                "an edge names a claim of the store",
            ),
        ] {
            let why = refused(&claims);
            assert!(why.starts_with(words), "{claims:?}: {why}");
        }
        let mut narrative = listing(&[("a-claim@aaaaaaaaaaaa", reason)]);
        narrative.kind = Kind::Narrative;
        narrative.body = Some("a".repeat(64));
        narrative.version = narrative.fingerprint(None);
        let why = narrative.check(&[], &[]).unwrap_err();
        assert!(why.starts_with(SUPERSEDED_KINDS), "{why}");
    }

    /// A field that boom does not know in a supersession of a list, or in
    /// the one object, is read past: the supersession is the same one
    /// without it (a-reader-ignores-properties-its-pinned-set-lacks).
    #[test]
    fn a_supersession_is_read_past_a_field_that_boom_does_not_know() {
        for (with, without) in [
            (
                r#"[{"claim":"a-claim@aaaaaaaaaaaa","reason":"It follows.","by":"x"}]"#,
                r#"[{"claim":"a-claim@aaaaaaaaaaaa","reason":"It follows."}]"#,
            ),
            (
                r#"{"claim":"a-claim@aaaaaaaaaaaa","by":"x"}"#,
                r#"{"claim":"a-claim@aaaaaaaaaaaa"}"#,
            ),
        ] {
            let read = |text| serde_json::from_str::<Supersedes>(text).unwrap();
            assert_eq!(read(with), read(without));
        }
    }

    #[test]
    fn a_supersession_is_given_with_its_reason() {
        assert_eq!(
            Supersession::parse("a-claim@aaaaaaaaaaaa=total = payment, so it follows."),
            Ok(Supersession {
                claim: "a-claim@aaaaaaaaaaaa".to_owned(),
                reason: Some("total = payment, so it follows.".to_owned()),
            })
        );
        for given in [
            "a-claim=It follows.",
            "a-claim@aaaaaaaaaaaa",
            "a-claim@aaaaaaaaaaaa=",
            "a-claim@aaaaaaaaaaaa= ",
            "@aaaaaaaaaaaa=It follows.",
        ] {
            let why = Supersession::parse(given).unwrap_err();
            assert!(why.contains("<name>@<version>=<reason>"), "{given}: {why}");
        }
    }

    #[test]
    fn a_history_version_has_no_base() {
        let history = Proposal::new(
            Kind::Decision,
            "amounts-as-floats",
            "Amounts are floats.",
            Vec::new(),
            None,
            Some("aaaaaaaaaaaa".to_owned()),
            Some(superseded(Some("amounts-in-cents"))),
        );
        let refused = history.check(&[], &[]).unwrap_err();
        assert!(refused.contains("has no base"), "{refused}");
    }

    /// A version of each kind, as boom proposed it before intents came.
    fn before_intents() -> Vec<Proposal> {
        let body = Some("a".repeat(64));
        let mut narrative = Proposal::new(
            Kind::Narrative,
            "money-in-the-ledger",
            "Money in the ledger",
            Vec::new(),
            body.clone(),
            None,
            None,
        );
        narrative.includes = vec!["money-has-currency@0123456789ab".to_owned()];
        narrative.version = narrative.fingerprint(None);
        let mut outline = Proposal::new(
            Kind::Outline,
            "the-design-book",
            "The design book",
            Vec::new(),
            None,
            None,
            None,
        );
        outline.view = Some(BOOK.to_owned());
        outline.narratives = vec!["money-in-the-ledger@0123456789ab".to_owned()];
        outline.version = outline.fingerprint(None);
        vec![
            Proposal::new(
                Kind::Invariant,
                "money-has-currency",
                "Every amount names its currency.",
                Vec::new(),
                None,
                None,
                None,
            ),
            Proposal::new(
                Kind::Decision,
                "amounts-in-cents",
                "Amounts are kept in cents.",
                Vec::new(),
                body,
                Some("0123456789ab".to_owned()),
                None,
            ),
            Proposal::new(
                Kind::Assumption,
                "rates-change-daily",
                "Exchange rates change once a day.",
                Vec::new(),
                None,
                None,
                None,
            ),
            Proposal::term(
                "ledger",
                "The book of every amount.",
                None,
                None,
                &Binding::Repository("boom".to_owned()),
                &["journal".to_owned()],
            ),
            Proposal::context(
                "ledger-core",
                "The core of the ledger.",
                None,
                None,
                &["boom:crates/boom/src/**".to_owned()],
            ),
            narrative,
            outline,
        ]
    }

    /// A version that names no intent keeps the fingerprint that boom
    /// gave it before intents came: each kind's, as boom computed it then,
    /// and its entry writes no `intents`.
    #[test]
    fn a_version_with_no_intent_keeps_its_fingerprint() {
        let fingerprints: Vec<(&str, String)> = before_intents()
            .iter()
            .map(|version| (version.kind.as_str(), version.version.clone()))
            .collect();
        assert_eq!(
            fingerprints,
            [
                ("invariant", "c9eb54c4520d".to_owned()),
                ("decision", "88e82c0ebad1".to_owned()),
                ("assumption", "f71d96e28511".to_owned()),
                ("term", "93e260426213".to_owned()),
                ("context", "b33f57692eec".to_owned()),
                ("narrative", "ea7540f96104".to_owned()),
                ("outline", "b9b7fcc368e5".to_owned()),
            ]
        );
        for version in before_intents() {
            let written = serde_json::to_string(&version).unwrap();
            assert!(!written.contains("intents"), "{written}");
        }
    }

    /// The context `payments` of the published examples of `v8.Proposed`,
    /// with the tiers given.
    fn payments(testing: Option<TestingTier>, planning: Option<PlanningTier>) -> Proposal {
        Proposal::context(
            "payments",
            "Payments charges a customer's card and refunds it.",
            None,
            None,
            &["shop:src/payments/**".to_owned()],
        )
        .giving_tiers(testing, planning)
    }

    #[test]
    fn a_contexts_tiers_give_the_version_of_the_published_example() {
        let both = payments(Some(TestingTier::Critical), Some(PlanningTier::Manual));
        assert_eq!(both.version, "009eda12381d");
        assert_eq!(both.check(&["shop".to_owned()], &[]), Ok(()));
        let written = serde_json::to_string(&both).unwrap();
        assert!(
            written.ends_with(r#""testing_tier":"critical","planning_tier":"manual"}"#),
            "{written}"
        );
        assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), both);
    }

    #[test]
    fn a_contexts_tiers_are_part_of_its_content() {
        let mut versions: Vec<String> = [
            payments(None, None),
            payments(None, Some(PlanningTier::None)),
            payments(Some(TestingTier::Low), None),
            payments(Some(TestingTier::Low), Some(PlanningTier::None)),
        ]
        .map(|version| version.version)
        .into();
        versions.sort();
        versions.dedup();
        assert_eq!(versions.len(), 4, "{versions:?}");
    }

    /// `ledger-core` as boom computed its fingerprint before contexts gave
    /// tiers.
    #[test]
    fn a_contexts_tiers_left_out_keep_its_fingerprint() {
        let context = before_intents().remove(4);
        assert_eq!(context.kind, Kind::Context);
        assert_eq!(context.version, "b33f57692eec");
        let again = context.clone().giving_tiers(None, None);
        assert_eq!(again, context);
        assert!(!serde_json::to_string(&again).unwrap().contains("tier"));
    }

    #[test]
    fn a_contexts_tiers_are_no_other_kinds() {
        let mut kinds = Vec::new();
        for version in before_intents() {
            if version.kind == Kind::Context {
                continue;
            }
            kinds.push(version.kind);
            let bound: Vec<String> = match version.kind {
                Kind::Term => vec!["boom".to_owned()],
                _ => Vec::new(),
            };
            let binding =
                (version.kind == Kind::Term).then(|| Binding::Repository("boom".to_owned()));
            for (testing, planning, words) in [
                (Some(TestingTier::Low), None, "testing tier"),
                (None, Some(PlanningTier::Auto), "planning tier"),
            ] {
                let mut given = version.clone();
                given.testing_tier = testing;
                given.planning_tier = planning;
                given.version = given.fingerprint(binding.as_ref());
                assert_eq!(
                    given.check(&bound, &[]),
                    Err(format!(
                        "only a context gives a {words}: {} is {} {}",
                        given.name,
                        article(given.kind),
                        given.kind.as_str()
                    ))
                );
            }
        }
        assert_eq!(kinds.len(), 6, "{kinds:?}");
    }

    /// The same words with one more intent give another version: the
    /// intents are part of its content, and its entry writes them.
    #[test]
    fn one_more_intent_gives_another_version() {
        let mut version = before_intents().remove(0);
        let before = version.version.clone();
        version.intents = vec!["orders-ship-in-a-day@0123456789ab".to_owned()];
        let one = version.fingerprint(None);
        assert_ne!(one, before);
        version
            .intents
            .push("checkout-in-under-a-minute@ba9876543210".to_owned());
        let two = version.fingerprint(None);
        assert_ne!(two, one);
        assert_ne!(two, before);
        version.version = two;
        let written = serde_json::to_string(&version).unwrap();
        assert!(
            written.ends_with(
                r#""intents":["orders-ship-in-a-day@0123456789ab","checkout-in-under-a-minute@ba9876543210"]}"#
            ),
            "{written}"
        );
        let read: Proposal = serde_json::from_str(&written).unwrap();
        assert_eq!(read, version);
    }

    /// A relationship of `catalog`, upstream with `roles`, and `checkout`.
    fn relating(roles: &[crate::relationship::UpstreamRole]) -> Proposal {
        use crate::relationship::{DownstreamRole, Parties, Pattern, Relationship, Side};
        let mut version = Proposal::new(
            Kind::Relationship,
            "checkout-conforms-to-catalog",
            "Checkout charges each price as catalog publishes it.",
            Vec::new(),
            None,
            None,
            None,
        );
        version.relationship = Some(Relationship {
            pattern: Pattern::Conformist,
            parties: Parties::Sides {
                upstream: Side {
                    context: "catalog@0123456789ab".to_owned(),
                    roles: roles.to_vec(),
                },
                downstream: Side {
                    context: "checkout@ba9876543210".to_owned(),
                    roles: vec![DownstreamRole::Conformist],
                },
            },
            terms: Vec::new(),
        });
        version.version = version.fingerprint(None);
        version
    }

    /// How two contexts relate is part of a version's content, and a
    /// version of another kind writes none of it.
    #[test]
    fn one_more_role_gives_another_version() {
        use crate::relationship::UpstreamRole;
        let one = relating(&[]);
        let two = relating(&[UpstreamRole::PublishedLanguage]);
        assert_ne!(one.version, two.version);
        for version in [one, two] {
            assert_eq!(version.check(&["shop".to_owned()], &[]), Ok(()));
            let written = serde_json::to_string(&version).unwrap();
            assert_eq!(serde_json::from_str::<Proposal>(&written).unwrap(), version);
        }
        for version in before_intents() {
            let written = serde_json::to_string(&version).unwrap();
            assert!(!written.contains("relationship"), "{written}");
        }
    }

    /// Only a relationship says how two contexts relate, and each one does.
    #[test]
    fn a_relationship_and_its_kind_go_together() {
        let refused = |change: &dyn Fn(&mut Proposal)| {
            let mut version = relating(&[]);
            change(&mut version);
            version.version = version.fingerprint(None);
            version.check(&["shop".to_owned()], &[]).unwrap_err()
        };
        for (why, words) in [
            (
                refused(&|version| version.relationship = None),
                "a relationship says how its two contexts relate",
            ),
            (
                refused(&|version| version.kind = Kind::Invariant),
                "only a relationship says how two contexts relate",
            ),
            (
                refused(&|version| {
                    version.origin = vec![Origin::elaboration_named("shop/checkout").unwrap()];
                }),
                "names no elaboration as its origin",
            ),
        ] {
            assert!(why.contains(words), "{words}: {why}");
        }
    }

    fn plan(binding: &Binding) -> Proposal {
        Proposal::term(
            "plan",
            "What a customer pays for.",
            None,
            None,
            binding,
            &[],
        )
    }

    fn context(name: &str) -> Binding {
        Binding::Context(name.to_owned())
    }

    #[test]
    fn a_binding_is_written_to_its_column_and_read_back() {
        for (binding, column, words) in [
            (Binding::System, "", "the whole system"),
            (Binding::Repository("shop".to_owned()), "shop", "shop"),
            // A repository may have the name that a context's column starts
            // with, and a context the name of a repository.
            (
                Binding::Repository("context".to_owned()),
                "context",
                "context",
            ),
            (context("shop"), "context:shop", "the context shop"),
        ] {
            assert_eq!(binding.column(), column);
            assert_eq!(Binding::read(column), binding);
            assert_eq!(binding.words(), words);
        }
        assert_eq!(context("shop").context(), Some("shop"));
        assert_eq!(context("shop").repository(), None);
        assert_eq!(Binding::read("shop").repository(), Some("shop"));
        assert_eq!(Binding::read("shop").context(), None);
    }

    #[test]
    fn a_binding_orders_the_whole_system_then_repositories_then_contexts() {
        let mut bindings = [
            context("billing"),
            Binding::Repository("shop".to_owned()),
            Binding::System,
            Binding::Repository("books".to_owned()),
        ];
        bindings.sort();
        assert_eq!(
            bindings.map(|binding| binding.column()),
            ["", "books", "shop", "context:billing"]
        );
    }

    #[test]
    fn a_binding_to_another_context_is_another_fingerprint() {
        let billing = plan(&context("billing"));
        assert_ne!(billing.version, plan(&context("planning")).version);
        // A context is no repository of its name, and not the whole system.
        assert_ne!(
            billing.version,
            plan(&Binding::Repository("billing".to_owned())).version
        );
        assert_ne!(billing.version, plan(&Binding::System).version);
    }

    #[test]
    fn a_binding_to_another_version_of_a_context_is_the_same_fingerprint() {
        let term = plan(&context("billing"));
        for bound in ["billing@aaaaaaaaaaaa", "billing@bbbbbbbbbbbb"] {
            assert_eq!(term.check(&[], &[bound.to_owned()]), Ok(()));
        }
        let refused = term
            .check(&[], &["planning@aaaaaaaaaaaa".to_owned()])
            .unwrap_err();
        assert!(refused.contains("is not the fingerprint"), "{refused}");
    }

    #[test]
    fn a_binding_leaves_an_older_terms_fingerprint_as_it_was() {
        // The content of a term as boom wrote it before a term could bind a
        // context.
        for (binding, bound) in [
            (Binding::System, ""),
            (
                Binding::Repository("shop".to_owned()),
                r#","repository":"shop""#,
            ),
        ] {
            let content = format!(
                r#"{{"kind":"term","name":"plan","statement":"What a customer pays for.","scenarios":[],"body":null,"base":null{bound}}}"#
            );
            assert_eq!(
                plan(&binding).version,
                crate::sha256_hex(content.as_bytes())[..12]
            );
        }
    }
}
