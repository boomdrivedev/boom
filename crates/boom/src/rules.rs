//! `boom rules`: each accepted rule that binds a repository, one line
//! each, for an agent to start with
//! (boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with).
//!
//! [`read`] reads the tables one time into [`Rules`]. The text and the
//! JSON are both written from it, so they cannot differ. It cuts nothing,
//! and it names the entry that last changed what it holds in place of the
//! log's last entry, so its bytes stay the same until a claim that it
//! gives changes.

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::context;
use crate::db::Db;
use crate::judge::{Claim, Version};
use crate::{store, Failure};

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

/// What `boom rules` gives for one repository, in the order of its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The repository.
    pub repository: String,
    /// The newest entry that changed what this holds:
    /// [`store::rules_changed_in`].
    pub entry: u64,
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

/// Reads what `boom rules` gives for `repository` from the store's tables.
pub fn read(db: &dyn Db, repository: &str) -> Result<Rules, Failure> {
    let contexts = store::contexts_in(db, repository)?;
    let claims = store::accepted_for(db, Some(repository), &contexts)?;
    let entry = store::rules_changed_in(db, repository, &contexts)?;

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
    let of_repository = |version: &Version| version.repositories.iter().any(|to| to == repository);
    let both = [Kind::Invariant, Kind::Term];
    Ok(Rules {
        system: rules(&both, &Version::binds_the_whole_system),
        rules: rules(&both, &of_repository),
        contexts: contexts
            .iter()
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

impl Rules {
    /// The text: the three fixed lines, then each part after an empty
    /// line.
    pub fn words(&self) -> String {
        let mut text = format!("{OPENING}{HELD}\n{WHOLE}\n{NAMED}\n");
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
        part(
            format!(
                "The rules of {}, {}, as of entry {} of the log{end}",
                self.repository,
                self.rules.len(),
                self.entry,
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
        json!({
            "format": "boom-rules/1",
            "repository": self.repository,
            "entry": self.entry,
            "system": rules(&self.system),
            "rules": rules(&self.rules),
            "contexts": contexts,
            "decisions": self.decisions,
            "assumptions": self.assumptions,
        })
    }
}
