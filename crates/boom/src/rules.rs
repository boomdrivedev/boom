//! `boom rules`: each accepted rule that binds a repository, one line
//! each, for an agent to start with
//! (boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with).
//!
//! [`read`] reads the tables one time into [`Rules`]. The text and the
//! JSON are both written from it, so they cannot differ. It cuts nothing,
//! and it names the entry that last changed what it holds in place of the
//! log's last entry, so its bytes stay the same until a claim that it
//! gives changes.
//!
//! What starts an agent may ask for less, or for the rules of one piece of
//! work, with one JSON object on standard input, [`Asked`]: the kinds of
//! the repository's text, or each rule that the work names, whole, which
//! [`work`] reads into [`Work`]
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use serde_json::{json, Map, Value};

use crate::claim::Kind;
use crate::context;
use crate::db::Db;
use crate::judge::{Claim, Status, Version};
use crate::{hook, store, Failure};

/// The kinds that `boom rules` gives, in the order of its text.
pub const KINDS: [Kind; 4] = [
    Kind::Invariant,
    Kind::Term,
    Kind::Decision,
    Kind::Assumption,
];

/// The first words of the text. The text of session start quotes them, so
/// an agent knows by them that it holds the rules.
pub const OPENING: &str = "These are the accepted rules that bind work in this repository";

/// What the first line says after [`OPENING`].
const HELD: &str = ". You hold them all from here on.";

/// The second line: how to read one rule whole.
const WHOLE: &str = "A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.";

/// The third line: what a reader does with a rule that it does not hold
/// to.
const NAMED: &str = "A rule that you break or leave out is named, with why.";

/// What the object on standard input asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// The rules of the repository, of these kinds, one line each.
    Repository {
        /// The kinds, in the order of [`KINDS`].
        kinds: Vec<Kind>,
    },
    /// Each rule that the work names, whole, of these kinds.
    Work {
        /// The kinds, in the order of [`KINDS`].
        kinds: Vec<Kind>,
        /// The rules, each its name and its version, as named, each one
        /// time.
        rules: Vec<(String, String)>,
    },
}

impl Asked {
    /// Reads `input`, `{"entry": {"from", "of", "kinds"}, "rules": [...]}`:
    /// none where it is empty.
    ///
    /// `from` is the word of what asks, and Boom reads nothing of it. Each
    /// other word of the entry is Boom's own, so one that it does not know
    /// is refused. What stands beside `entry` and `rules` is what a launch
    /// gives to every source, and Boom leaves it alone.
    pub fn read(input: &str) -> Result<Option<Self>, Failure> {
        if input.trim().is_empty() {
            return Ok(None);
        }
        let given: Value = serde_json::from_str(input).map_err(|error| {
            Failure::refused(format!(
                "boom rules reads one JSON object on its standard input: {error}"
            ))
        })?;
        let entry = given.get("entry").and_then(Value::as_object).ok_or_else(|| {
            Failure::refused(
                "boom rules reads {\"entry\": {\"of\": ..., \"kinds\": [...]}, \"rules\": [...]} on its standard input, and it gives no object as entry",
            )
        })?;
        if let Some(word) = entry
            .keys()
            .find(|word| !["from", "of", "kinds"].contains(&word.as_str()))
        {
            return Err(Failure::refused(format!(
                "boom rules knows no {word} in an entry: it takes of and kinds, beside from"
            )));
        }
        let kinds = kinds_asked(entry)?;
        match entry.get("of") {
            Some(Value::String(of)) if of == "repository" => Ok(Some(Self::Repository { kinds })),
            Some(Value::String(of)) if of == "work" => Ok(Some(Self::Work {
                kinds,
                rules: rules_named(given.get("rules"))?,
            })),
            other => Err(Failure::refused(format!(
                "boom rules knows no of {}: it takes \"repository\" or \"work\"",
                other.unwrap_or(&Value::Null)
            ))),
        }
    }
}

/// The kinds that `entry` asks for, in the order of [`KINDS`].
fn kinds_asked(entry: &Map<String, Value>) -> Result<Vec<Kind>, Failure> {
    let takes = KINDS.map(Kind::as_str).join(", ");
    let given = entry
        .get("kinds")
        .and_then(Value::as_array)
        .filter(|kinds| !kinds.is_empty())
        .ok_or_else(|| {
            Failure::refused(format!(
                "an entry of boom rules lists its kinds, one or more of {takes}"
            ))
        })?;
    if let Some(unknown) = given
        .iter()
        .find(|given| !KINDS.iter().any(|kind| **given == kind.as_str()))
    {
        return Err(Failure::refused(format!(
            "boom rules knows no kind {unknown}: it takes {takes}"
        )));
    }
    Ok(KINDS
        .into_iter()
        .filter(|kind| given.iter().any(|given| given == kind.as_str()))
        .collect())
}

/// The rules that the work names: none where the launch gives no list.
fn rules_named(given: Option<&Value>) -> Result<Vec<(String, String)>, Failure> {
    let list = match given {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(list)) => list,
        Some(other) => {
            return Err(Failure::refused(format!(
                "rules is a list of names, each <name>@<version>, and not {other}"
            )))
        }
    };
    let mut rules = Vec::with_capacity(list.len());
    for named in list {
        let rule = named
            .as_str()
            .and_then(|named| named.split_once('@'))
            .filter(|(name, version)| !name.is_empty() && !version.is_empty())
            .map(|(name, version)| (name.to_owned(), version.to_owned()))
            .ok_or_else(|| {
                Failure::refused(format!(
                    "a rule of the work is named <name>@<version>, and not {named}"
                ))
            })?;
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    Ok(rules)
}

/// A rule as the text gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Its name.
    pub name: String,
    /// Its kind: an invariant or a term.
    pub kind: Kind,
    /// Its accepted statement, one line.
    pub statement: String,
}

/// A context of the repository, with the invariants that bind it and not
/// the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// Its name.
    pub name: String,
    /// Its invariants, by name.
    pub rules: Vec<Rule>,
}

/// How many rules bind a repository, each rule one time. The text of
/// `boom rules` and the text of session start both give these numbers, so
/// an agent that compares them finds them the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// The invariants and the terms of the whole system.
    pub system: usize,
    /// The invariants and the terms of the repository.
    pub repository: usize,
    /// The invariants that bind a context of the repository and not the
    /// repository. One that binds two of its contexts counts one time.
    pub contexts: usize,
}

impl Counts {
    /// The counts of `claims`, those that stand for `repository` and for
    /// each of its contexts.
    pub fn of<'a>(
        claims: impl IntoIterator<Item = (&'a Claim, &'a Version)>,
        repository: &str,
    ) -> Self {
        let mut counts = Self {
            system: 0,
            repository: 0,
            contexts: 0,
        };
        for (claim, version) in claims {
            if !matches!(claim.kind, Kind::Invariant | Kind::Term) {
                continue;
            }
            if version.binds_the_whole_system() {
                counts.system += 1;
            } else if binds_repository(version, repository) {
                counts.repository += 1;
            } else if claim.kind == Kind::Invariant {
                counts.contexts += 1;
            }
        }
        counts
    }

    /// Every rule that binds the repository.
    pub fn all(&self) -> usize {
        self.system + self.repository + self.contexts
    }
}

/// Whether `version` binds `repository` itself, and not only a context of
/// it.
fn binds_repository(version: &Version, repository: &str) -> bool {
    version.repositories.iter().any(|to| to == repository)
}

/// What `boom rules` gives for one repository, in the order of its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The repository.
    pub repository: String,
    /// The kinds that it gives, in the order of [`KINDS`].
    pub kinds: Vec<Kind>,
    /// The newest entry that changed what this holds:
    /// [`store::rules_changed_in`].
    pub entry: u64,
    /// How many rules it holds.
    pub counts: Counts,
    /// The rules of the whole system: the invariants, then the terms.
    pub system: Vec<Rule>,
    /// The rules of the repository: the invariants, then the terms.
    pub rules: Vec<Rule>,
    /// The contexts of the repository, by name.
    pub contexts: Vec<Context>,
    /// The decisions of the whole system, the repository and its contexts,
    /// by name.
    pub decisions: Vec<String>,
    /// The assumptions of the same.
    pub assumptions: Vec<String>,
}

/// Reads what `boom rules` gives for `repository` from the store's tables,
/// of the kinds `kinds`. The contexts come with the invariants, the one
/// kind that is given under them.
pub fn read(db: &dyn Db, repository: &str, kinds: &[Kind]) -> Result<Rules, Failure> {
    let contexts = store::contexts_in(db, repository)?;
    let mut claims = store::accepted_for(db, Some(repository), &contexts)?;
    claims.retain(|(claim, _)| kinds.contains(&claim.kind));
    let mut changed_by = kinds.to_vec();
    if kinds.contains(&Kind::Invariant) {
        changed_by.push(Kind::Context);
    }
    let entry = store::rules_changed_in(db, repository, &contexts, &changed_by)?;

    // The rules that `bound` keeps: each invariant, then each term.
    let rules = |kinds: &[Kind], bound: &dyn Fn(&Version) -> bool| -> Vec<Rule> {
        kinds
            .iter()
            .flat_map(|kind| claims.iter().filter(move |(claim, _)| claim.kind == *kind))
            .filter(|(_, version)| bound(version))
            .map(rule)
            .collect()
    };
    let names = |kind: Kind| -> Vec<String> {
        claims
            .iter()
            .filter(|(claim, _)| claim.kind == kind)
            .map(|(claim, _)| claim.name.clone())
            .collect()
    };
    let of_repository = |version: &Version| binds_repository(version, repository);
    let both = [Kind::Invariant, Kind::Term];
    Ok(Rules {
        counts: Counts::of(
            claims.iter().map(|(claim, version)| (claim, version)),
            repository,
        ),
        system: rules(&both, &Version::binds_the_whole_system),
        rules: rules(&both, &of_repository),
        contexts: contexts
            .iter()
            .filter(|_| kinds.contains(&Kind::Invariant))
            .map(|name| Context {
                name: name.clone(),
                rules: rules(&[Kind::Invariant], &|version| {
                    !of_repository(version)
                        && context::names(&version.contexts).contains(&name.as_str())
                }),
            })
            .collect(),
        decisions: names(Kind::Decision),
        assumptions: names(Kind::Assumption),
        repository: repository.to_owned(),
        kinds: kinds.to_vec(),
        entry,
    })
}

fn rule((claim, version): &(Claim, Version)) -> Rule {
    Rule {
        name: claim.name.clone(),
        kind: claim.kind,
        statement: version.proposal.statement.clone(),
    }
}

/// `kinds` in words, each in the plural.
fn kinds_words(kinds: &[Kind]) -> String {
    let words: Vec<String> = kinds
        .iter()
        .map(|kind| format!("{}s", kind.as_str()))
        .collect();
    match words.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, before)) => format!("{} and {last}", before.join(", ")),
        None => String::new(),
    }
}

/// A rule that the work names, as the log holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whole {
    /// Its name.
    pub name: String,
    /// The version that the work names.
    pub version: String,
    /// Its kind.
    pub kind: String,
    /// The version's status.
    pub status: String,
    /// The version of the rule that is accepted now, where one is.
    pub accepted: Option<String>,
    /// Its statement, one line.
    pub statement: String,
    /// Its scenarios.
    pub scenarios: Vec<String>,
    /// Its body.
    pub body: Option<String>,
}

/// The rules of one piece of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Work {
    /// The kinds asked for, in the order of [`KINDS`].
    pub kinds: Vec<Kind>,
    /// Each rule named of those kinds, in the order named.
    pub rules: Vec<Whole>,
    /// Each rule named of another kind, in the order named.
    pub left_out: Vec<Whole>,
}

/// Reads each rule of `named`, its name and its version, from the store's
/// tables, at the version named, whatever its status. A name or a version
/// that the store lacks is refused, since a rule left out in silence is a
/// rule that nobody keeps.
pub fn work(db: &dyn Db, kinds: &[Kind], named: &[(String, String)]) -> Result<Work, Failure> {
    let mut work = Work {
        kinds: kinds.to_vec(),
        rules: Vec::new(),
        left_out: Vec::new(),
    };
    for (name, version) in named {
        let claims = store::claim_views(db, name)?;
        if claims.is_empty() {
            return Err(Failure::refused(format!("no claim has the name {name}")));
        }
        // A word may be a term of several repositories, each a claim.
        let (claim, view) = claims
            .iter()
            .find_map(|claim| {
                let view = claim
                    .versions
                    .iter()
                    .find(|view| view.version == *version)?;
                Some((claim, view))
            })
            .ok_or_else(|| {
                Failure::refused(format!("the claim {name} has no version {version}"))
            })?;
        let whole = Whole {
            name: name.clone(),
            version: version.clone(),
            kind: claim.kind.clone(),
            status: view.status.clone(),
            accepted: claim.standing.clone(),
            statement: view.statement.clone(),
            scenarios: view.scenarios.clone(),
            body: store::body_text(db, view.body.as_deref())?,
        };
        if kinds.iter().any(|kind| kind.as_str() == whole.kind) {
            work.rules.push(whole);
        } else {
            work.left_out.push(whole);
        }
    }
    Ok(work)
}

impl Whole {
    /// The first line, which says it where the version is not in force and
    /// names the one that is, then the scenarios and the body, set in
    /// under it.
    fn words(&self) -> String {
        let standing = if self.status == Status::Accepted.as_str() {
            String::new()
        } else {
            match &self.accepted {
                Some(accepted) => {
                    format!(
                        ", {}, while {}@{accepted} is accepted",
                        self.status, self.name
                    )
                }
                None => format!(", {}", self.status),
            }
        };
        let mut text = format!(
            "{} {}@{}{standing}: {}\n",
            self.kind, self.name, self.version, self.statement
        );
        for scenario in &self.scenarios {
            text.push_str(&format!("  - {scenario}\n"));
        }
        if let Some(body) = &self.body {
            text.push_str(&hook::set_in(body));
        }
        text
    }
}

impl Work {
    /// The text: a line that says what it is, then each rule after an
    /// empty line, then the rules of another kind, by name.
    pub fn words(&self) -> String {
        let kinds = kinds_words(&self.kinds);
        let mut text = if self.rules.is_empty() {
            format!("This work names no rule among the {kinds}.\n")
        } else {
            format!("These are the {kinds} that this work names, each whole, at the version that it names. The work keeps each of them.\n")
        };
        for rule in &self.rules {
            text.push_str(&format!("\n{}", rule.words()));
        }
        if !self.left_out.is_empty() {
            text.push_str("\nThe work also names these, of a kind that was not asked for:\n");
            for rule in &self.left_out {
                text.push_str(&format!("{} {}@{}\n", rule.kind, rule.name, rule.version));
            }
        }
        text
    }

    /// The same as one JSON object, `boom-work-rules/1`.
    pub fn json(&self) -> Value {
        let rules: Vec<Value> = self
            .rules
            .iter()
            .map(|rule| {
                json!({
                    "name": rule.name,
                    "version": rule.version,
                    "kind": rule.kind,
                    "status": rule.status,
                    "accepted": rule.accepted,
                    "statement": rule.statement,
                    "scenarios": rule.scenarios,
                    "body": rule.body,
                })
            })
            .collect();
        let left_out: Vec<Value> = self
            .left_out
            .iter()
            .map(|rule| json!({"name": rule.name, "version": rule.version, "kind": rule.kind}))
            .collect();
        json!({
            "format": "boom-work-rules/1",
            "rules": rules,
            "left_out": left_out,
        })
    }
}

impl Rules {
    /// The text: the three fixed lines, a line that names the kinds where
    /// it does not give each, then each part after an empty line.
    pub fn words(&self) -> String {
        let mut text = format!("{OPENING}{HELD}\n{WHOLE}\n{NAMED}\n");
        if self.kinds.len() < KINDS.len() {
            text.push_str(&format!(
                "Of the {}, this text gives the {} alone.\n",
                kinds_words(&KINDS),
                kinds_words(&self.kinds)
            ));
        }
        let mut part = |heading: String, lines: Vec<String>| {
            text.push_str(&format!("\n{heading}\n"));
            for line in lines {
                text.push_str(&format!("{line}\n"));
            }
        };
        let lines = |rules: &[Rule]| -> Vec<String> {
            rules
                .iter()
                .map(|rule| format!("{}: {}", rule.name, rule.statement))
                .collect()
        };
        let none = if self.system.is_empty() { " none." } else { "" };
        part(
            format!("The rules of the whole system:{none}"),
            lines(&self.system),
        );
        let end = if self.rules.is_empty() { '.' } else { ':' };
        let of_contexts = match self.counts.contexts {
            0 => String::new(),
            n => format!(" and the {n} of its contexts below"),
        };
        part(
            format!(
                "The rules of {}, {}, beside the {} of the whole system above{of_contexts}, at entry {} of the log{end}",
                self.repository, self.counts.repository, self.counts.system, self.entry,
            ),
            lines(&self.rules),
        );
        for context in &self.contexts {
            let heading = if context.rules.is_empty() {
                format!("The context {} has no rule of its own.", context.name)
            } else {
                format!("The rules of the context {}:", context.name)
            };
            part(heading, lines(&context.rules));
        }
        for (kind, names) in [
            ("decisions", &self.decisions),
            ("assumptions", &self.assumptions),
        ] {
            if !names.is_empty() {
                part(format!("The {kind}, by name:"), names.clone());
            }
        }
        text
    }

    /// The same as one JSON object, `boom-rules/1`.
    pub fn json(&self) -> Value {
        let rules = |rules: &[Rule]| -> Vec<Value> {
            rules
                .iter()
                .map(|rule| {
                    json!({
                        "name": rule.name,
                        "kind": rule.kind.as_str(),
                        "statement": rule.statement,
                    })
                })
                .collect()
        };
        let contexts: Vec<Value> = self
            .contexts
            .iter()
            .map(|context| json!({"name": context.name, "rules": rules(&context.rules)}))
            .collect();
        let mut answer = json!({
            "format": "boom-rules/1",
            "repository": self.repository,
            "entry": self.entry,
            "system": rules(&self.system),
            "rules": rules(&self.rules),
            "contexts": contexts,
            "decisions": self.decisions,
            "assumptions": self.assumptions,
        });
        if self.kinds.len() < KINDS.len() {
            answer["kinds"] = self.kinds.iter().map(|kind| kind.as_str()).collect();
        }
        answer
    }
}
