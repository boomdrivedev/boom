//! A policy file, which says what each testing tier asks at each gate: the
//! one reader of it, and the one judge of its tiers
//! (boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set).
//!
//! [`Policy::read`] holds a text to the one format that Boom reads, by the
//! published schema in [`format`]. [`judge`] merges a policy with those that
//! it names and refuses a tier that asks less than the tier below it
//! (each-tier-asks-at-least-what-the-tier-below-it-asks). Both work on texts
//! alone: a caller reads the files, and puts a file's name before each
//! [`Fault`].
//!
//! No fault repeats a value that the format refused, and none names a key
//! that has a secret's form (no-tool-repeats-a-secret-or-a-private-name).

pub mod format;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::LazyLock;
use std::time::Duration;

use jsonschema::error::ValidationErrorKind;
use jsonschema::{ValidationError, Validator};
use serde::Deserialize;
use serde_json::{Map, Value};
use toml::de::{DeString, DeTable, DeValue};
use toml::Spanned;
use weir_duration::DurationOptions;

use crate::{layout, secret};
use format::{FORMAT, SCHEMA};

/// Each key that format 4 renamed: the key of formats 1 to 3, where it
/// stood, and the key to write in its place.
const RENAMED: [(&str, &str, &str); 3] = [
    ("default_tier", "", "testing_tier"),
    ("tier", " in [[paths]]", "testing_tier"),
    ("ran_for", "", "soak_time"),
];

/// How near a key of the format is to an undefined one, from 0 to 1, where
/// a refusal gives it as the key that was probably meant.
const CLOSE: f64 = 0.7;

/// The published schema, and the checker that holds a policy to it.
static CHECKER: LazyLock<(Value, Validator)> = LazyLock::new(|| {
    let schema = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
    let validator = jsonschema::options()
        .build(&schema)
        .expect("the published schema builds");
    (schema, validator)
});

/// What is wrong with a policy, in words that stand alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// The line of the text, counted from 1, where one line holds it.
    pub line: Option<usize>,
    /// The place in the policy: its keys joined by a full stop, an entry of a
    /// list by its number from 1. None for the policy as a whole.
    pub place: Option<String>,
    /// What is wrong, and what the format takes there.
    pub words: String,
    /// The two tiers, where one asks less than the one below it.
    pub less: Option<Box<Less>>,
}

/// A tier that asks less at a gate than the tier below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Less {
    /// The tier that asks less.
    pub tier: &'static str,
    /// The tier below it.
    pub below: &'static str,
    /// The gate.
    pub gate: &'static str,
    /// What is missing there: the check, or else the key that asks less.
    pub missing: String,
}

impl Fault {
    fn new(line: Option<usize>, place: &str, words: String) -> Fault {
        Fault {
            line,
            place: (!place.is_empty()).then(|| place.to_owned()),
            words,
            less: None,
        }
    }

    /// A fault of the policies together, which no one line holds.
    fn whole(words: String) -> Fault {
        Fault::new(None, "", words)
    }
}

/// The name of a released policy, `<owner>/<name>@<version>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(transparent)]
pub struct Reference(String);

impl Reference {
    /// Reads `text`, by the pattern that the published schema holds
    /// `extends` to; none where it is no such name.
    pub fn read(text: &str) -> Option<Reference> {
        let policy = serde_json::json!({"format": FORMAT, "extends": text});
        CHECKER
            .1
            .is_valid(&policy)
            .then(|| Reference(text.to_owned()))
    }

    /// Its text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What stands before its `/`: for a plugin's policy, the plugin.
    fn owner(&self) -> &str {
        self.0.split('/').next().unwrap_or_default()
    }
}

/// A testing tier, from the lightest to the strictest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Tier {
    Low,
    Standard,
    Critical,
}

impl Tier {
    fn name(self) -> &'static str {
        match self {
            Tier::Low => "low",
            Tier::Standard => "standard",
            Tier::Critical => "critical",
        }
    }
}

/// A gate, in the order that a change goes through them; `Flaky` is none of
/// these, and says how a flaky test reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Gate {
    Submit,
    Bolt,
    Main,
    Beta,
    Stable,
    Deploy,
    Flaky,
}

const GATES: [Gate; 7] = [
    Gate::Submit,
    Gate::Bolt,
    Gate::Main,
    Gate::Beta,
    Gate::Stable,
    Gate::Deploy,
    Gate::Flaky,
];

impl Gate {
    fn name(self) -> &'static str {
        match self {
            Gate::Submit => "submit",
            Gate::Bolt => "bolt",
            Gate::Main => "main",
            Gate::Beta => "beta",
            Gate::Stable => "stable",
            Gate::Deploy => "deploy",
            Gate::Flaky => "flaky",
        }
    }
}

/// Whether a gate waits for a person.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Moves {
    #[default]
    Auto,
    Manual,
}

/// How a flaky test reads, the lighter first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Reads {
    Pass,
    Quarantine,
}

/// What a tier asks at one gate. It leaves `approvers` out: teams have no
/// order, and nothing compares them.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Asked {
    require: BTreeSet<String>,
    policy: Moves,
    approvals: Option<u64>,
    soak_time: Option<String>,
    /// The length of `soak_time`.
    #[serde(skip)]
    soak: Option<Duration>,
    canary: bool,
    reads: Option<Reads>,
}

impl Asked {
    /// How many approvals the gate waits for.
    fn approvals(&self) -> u64 {
        match self.policy {
            Moves::Auto => 0,
            Moves::Manual => self.approvals.unwrap_or(1),
        }
    }
}

/// How a flaky test reads at the gate `flaky`, where the policy gives it or
/// not.
fn reads(flaky: Option<&Asked>) -> Reads {
    flaky.map_or(Reads::Pass, |asked| {
        asked.reads.unwrap_or(Reads::Quarantine)
    })
}

/// A policy that holds to the format.
#[derive(Debug, Clone, Deserialize)]
pub struct Policy {
    extends: Option<Reference>,
    #[serde(default)]
    adds: Vec<Reference>,
    plugin: Option<String>,
    #[serde(default, rename = "tier")]
    tiers: BTreeMap<Tier, BTreeMap<Gate, Asked>>,
}

impl Policy {
    /// Reads `text`: its TOML, then its format, then the schema of that
    /// format. It gives every fault, in the order of their lines.
    pub fn read(text: &str) -> Result<Policy, Vec<Fault>> {
        let root = DeTable::parse(text).map_err(|error| {
            let line = error.span().map(|span| layout::line_at(text, span.start));
            let words = format!("it is no TOML: {}", error.message());
            vec![Fault::new(line, "", words)]
        })?;
        let source = Source {
            text,
            root: root.get_ref(),
        };
        source.format().map_err(|fault| vec![fault])?;
        let policy = json_of_table(source.root);
        let mut faults = Vec::new();
        for error in CHECKER.1.iter_errors(&policy) {
            source.faults_of(&error, &mut faults);
        }
        if faults.is_empty() {
            let mut policy: Policy =
                serde_json::from_value(policy).expect("a policy that holds to its schema reads");
            source.soaks(&mut policy, &mut faults);
            if faults.is_empty() {
                return Ok(policy);
            }
        }
        faults.sort_by(|a, b| (a.line, &a.place, &a.words).cmp(&(b.line, &b.place, &b.words)));
        faults.dedup();
        Err(faults)
    }

    /// Each policy that it names, in `extends` and in `adds`.
    pub fn names(&self) -> impl Iterator<Item = &Reference> {
        self.extends.iter().chain(&self.adds)
    }

    /// What it asks itself, by tier and gate.
    fn asks(&self) -> impl Iterator<Item = ((Tier, Gate), &Asked)> {
        self.tiers.iter().flat_map(|(tier, gates)| {
            gates
                .iter()
                .map(move |(gate, asked)| ((*tier, *gate), asked))
        })
    }

    /// Each policy that it names, itself or through one of `given` that it
    /// names.
    pub fn reaches<'a>(
        &'a self,
        given: &'a BTreeMap<Reference, Policy>,
    ) -> BTreeSet<&'a Reference> {
        let mut reached = BTreeSet::new();
        let mut next: Vec<&Reference> = self.names().collect();
        while let Some(name) = next.pop() {
            if reached.insert(name) {
                next.extend(given.get(name).into_iter().flat_map(Policy::names));
            }
        }
        reached
    }
}

/// What each tier asks at each gate, as a policy and those that it names stand
/// together.
#[derive(Debug, Clone)]
pub struct Tiers(BTreeMap<(Tier, Gate), Asked>);

/// Judges `policy` with those that it names, which `given` holds by their
/// names. First comes the policy that extends none, then each that extends
/// it, and a gate that one gives replaces that gate of that tier whole
/// (a-policy-is-a-released-file-that-a-repository-extends). Last comes each
/// added policy, whose checks join their gate. It gives the tiers, or each
/// reason why not: a policy that it cannot judge whole never passes
/// (a-gate-check-fails-what-it-cannot-read).
pub fn judge(policy: &Policy, given: &BTreeMap<Reference, Policy>) -> Result<Tiers, Vec<Fault>> {
    let mut faults = Vec::new();
    // The policy itself, then each that it extends, with its name.
    let mut chain: Vec<(Option<&Reference>, &Policy)> = vec![(None, policy)];
    let mut extended: Vec<&Reference> = Vec::new();
    let mut next = policy.extends.as_ref();
    while let Some(name) = next {
        if let Some(at) = extended.iter().position(|before| *before == name) {
            let circle = extended[at..].iter().chain([&name]);
            let circle: Vec<&str> = circle.map(|name| name.as_str()).collect();
            faults.push(Fault::whole(format!(
                "the policies extend each other in a circle: {}",
                circle.join(" extends ")
            )));
            break;
        }
        let through = extended.last().copied();
        extended.push(name);
        let Some(base) = given.get(name) else {
            faults.push(not_given(name, through));
            break;
        };
        if let Some(plugin) = &base.plugin {
            faults.push(Fault::whole(format!(
                "the policy extends {}, which is a policy of the plugin {plugin}: write it under adds",
                name.as_str()
            )));
            break;
        }
        chain.push((Some(name), base));
        next = base.extends.as_ref();
    }
    let mut added = BTreeMap::new();
    for (through, policy) in &chain {
        for name in &policy.adds {
            match given.get(name) {
                None => faults.push(not_given(name, *through)),
                Some(adds) if adds.plugin.as_deref() == Some(name.owner()) => {
                    added.insert(name, adds);
                }
                Some(_) => faults.push(Fault::whole(format!(
                    "the policy adds {}, whose file is no policy of the plugin {owner}: such a file gives plugin = \"{owner}\"",
                    name.as_str(),
                    owner = name.owner()
                ))),
            }
        }
    }
    if !faults.is_empty() {
        return Err(faults);
    }
    let mut asks: BTreeMap<(Tier, Gate), Asked> = BTreeMap::new();
    for (_, policy) in chain.iter().rev() {
        for (at, asked) in policy.asks() {
            asks.insert(at, asked.clone());
        }
    }
    for policy in added.values() {
        for (at, asked) in policy.asks() {
            let joined = asks.entry(at).or_default();
            joined.require.extend(asked.require.iter().cloned());
        }
    }
    let tiers = Tiers(asks);
    let faults = tiers.faults();
    if faults.is_empty() {
        Ok(tiers)
    } else {
        Err(faults)
    }
}

/// The refusal of a policy that names `name`, itself or through the policy
/// `through`, where nothing gives it.
fn not_given(name: &Reference, through: Option<&Reference>) -> Fault {
    let name = name.as_str();
    let through = through.map_or_else(String::new, |through| {
        format!(" through {}", through.as_str())
    });
    Fault::whole(format!(
        "the policy names {name}{through}, which was not given: add --with {name}=<file>"
    ))
}

impl Tiers {
    /// Each place where a tier asks less than the tier below it
    /// (each-tier-asks-at-least-what-the-tier-below-it-asks).
    fn faults(&self) -> Vec<Fault> {
        let pairs = [
            (Tier::Low, Tier::Standard),
            (Tier::Standard, Tier::Critical),
        ];
        let mut faults = Vec::new();
        for (below, tier) in pairs {
            self.compare(below, tier, &mut faults);
        }
        faults
    }

    /// Adds each place where `tier` asks less than `below`. A check counts at
    /// its gate and at each gate after it, and is named at the first gate that
    /// lacks it. All else counts at its own gate alone.
    fn compare(&self, below: Tier, tier: Tier, faults: &mut Vec<Fault>) {
        let nothing = Asked::default();
        let mut required: BTreeSet<&String> = BTreeSet::new();
        let mut held: BTreeSet<&String> = BTreeSet::new();
        let mut named: BTreeSet<&String> = BTreeSet::new();
        for gate in GATES {
            let asked = self.0.get(&(below, gate));
            let given = self.0.get(&(tier, gate));
            let mut less = |missing: &str, how: String| {
                faults.push(Fault {
                    less: Some(Box::new(Less {
                        tier: tier.name(),
                        below: below.name(),
                        gate: gate.name(),
                        missing: missing.to_owned(),
                    })),
                    ..Fault::whole(format!(
                        "{} asks less than {} at {}: {how}",
                        tier.name(),
                        below.name(),
                        gate.name()
                    ))
                });
            };
            if gate == Gate::Flaky && reads(given) < reads(asked) {
                less(
                    "reads",
                    format!(
                        "a flaky test reads as a pass, where {} reads it as quarantine",
                        below.name()
                    ),
                );
            }
            let asked = asked.unwrap_or(&nothing);
            let given = given.unwrap_or(&nothing);
            required.extend(&asked.require);
            held.extend(&given.require);
            for check in required.difference(&held) {
                if named.insert(*check) {
                    less(check, format!("{check} is missing"));
                }
            }
            if given.approvals() < asked.approvals() {
                let count = match given.approvals() {
                    0 => "no approval".to_owned(),
                    1 => "1 approval".to_owned(),
                    count => format!("{count} approvals"),
                };
                less(
                    "approvals",
                    format!("{count}, where {} asks {}", below.name(), asked.approvals()),
                );
            }
            if given.soak < asked.soak {
                let soak = |asked: &Asked| asked.soak_time.clone().unwrap_or_default();
                let has = match given.soak {
                    None => "no soak_time".to_owned(),
                    Some(_) => format!("a soak_time of {}", soak(given)),
                };
                less(
                    "soak_time",
                    format!("{has}, where {} asks {}", below.name(), soak(asked)),
                );
            }
            if asked.canary && !given.canary {
                less(
                    "canary",
                    format!("no canary, where {} has one", below.name()),
                );
            }
        }
    }
}

/// The text of a policy, read as TOML.
struct Source<'a, 'i> {
    text: &'a str,
    root: &'a DeTable<'i>,
}

/// Where a place stands in the text, and its words.
struct Stands {
    line: Option<usize>,
    place: String,
}

impl Stands {
    /// The place as the subject of a sentence.
    fn subject(&self) -> &str {
        match self.place.as_str() {
            "" => "the policy",
            place => place,
        }
    }
}

impl Source<'_, '_> {
    fn line(&self, span: &Range<usize>) -> Option<usize> {
        Some(layout::line_at(self.text, span.start))
    }

    /// Refuses each format but the one that Boom reads, alone: nothing else
    /// of such a file is looked at
    /// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
    fn format(&self) -> Result<(), Fault> {
        let Some((key, value)) = entry(self.root, "format") else {
            return Err(Fault::whole(format!(
                "the policy names no format: write format = {FORMAT}"
            )));
        };
        let refused = |words: String| Err(Fault::new(self.line(&key.span()), "format", words));
        let number = match value.get_ref() {
            DeValue::Integer(number) => i64::from_str_radix(number.as_str(), number.radix()).ok(),
            _ => None,
        };
        let Some(number) = number else {
            return refused(format!(
                "format is not the number of a format: write format = {FORMAT}"
            ));
        };
        if u64::try_from(number) == Ok(FORMAT) {
            return Ok(());
        }
        let mut words =
            format!("the policy names format {number}, and this Boom reads format {FORMAT}");
        if (1..=3).contains(&number) {
            words.push_str(&format!(": write format = {FORMAT}"));
            for (old, stood, new) in RENAMED {
                words.push_str(&format!(", {new} in place of {old}{stood}"));
            }
        }
        refused(words)
    }

    /// Where `path` stands. Its line is that of its last key or entry that
    /// has one. Refused, without the name, where a key on the way has a
    /// secret's form.
    fn stands(&self, path: &[String]) -> Result<Stands, Fault> {
        let mut stands = Stands {
            line: None,
            place: String::new(),
        };
        let mut table = Some(self.root);
        let mut list: Option<&[Spanned<DeValue<'_>>]> = None;
        for part in path {
            let value = if let Some((key, value)) = table.and_then(|table| entry(table, part)) {
                stands.line = self.line(&key.span());
                if secret::first(part).is_some() {
                    return Err(hidden(&stands));
                }
                join(&mut stands.place, &shown(part));
                value
            } else if let Some((number, value)) = list.and_then(|list| {
                let at = part.parse::<usize>().ok()?;
                Some((at + 1, list.get(at)?))
            }) {
                stands.line = self.line(&value.span());
                join(&mut stands.place, &number.to_string());
                value
            } else {
                break;
            };
            table = value.get_ref().as_table();
            list = value.get_ref().as_array().map(|list| &list[..]);
        }
        Ok(stands)
    }

    /// Where the key `key` of the table at `path` stands, for a refusal that
    /// names it. Refused, without the name, where the key has a secret's
    /// form, whole or with the keys that a full stop joins to it.
    fn names_key(&self, path: &[String], table: &Stands, key: &str) -> Result<Stands, Fault> {
        let whole = [path, &[key.to_owned()]].concat();
        let stands = self.stands(&whole)?;
        let Some(at) = self.start_of(&whole) else {
            return Ok(stands);
        };
        let written = self.text[at..].split(['=', ']', '\n']).next();
        let written = written.unwrap_or_default();
        let held = |words: &str| secret::first(words).is_some();
        if held(written) {
            return Err(hidden(&Stands {
                line: stands.line,
                place: table.place.clone(),
            }));
        }
        // The keys before it are then a part of the secret too.
        if held(&format!("{}.{written}", table.place)) {
            return Err(hidden(&Stands {
                line: stands.line,
                place: path.first().map(|first| shown(first)).unwrap_or_default(),
            }));
        }
        Ok(stands)
    }

    /// The byte at which the last key of `path` begins, where tables alone
    /// lead to it.
    fn start_of(&self, path: &[String]) -> Option<usize> {
        let (last, before) = path.split_last()?;
        let mut value: Option<&DeValue> = None;
        for part in before {
            value = Some(match value {
                None => entry(self.root, part)?.1.get_ref(),
                Some(DeValue::Table(table)) => entry(table, part)?.1.get_ref(),
                Some(DeValue::Array(list)) => list.get(part.parse::<usize>().ok()?)?.get_ref(),
                Some(_) => return None,
            });
        }
        let table = value.map_or(Some(self.root), DeValue::as_table)?;
        Some(entry(table, last)?.0.span().start)
    }

    /// Adds what `error` says, in the words of the schema and with no value
    /// of the file, which the error's own words quote.
    fn faults_of(&self, error: &ValidationError<'_>, faults: &mut Vec<Fault>) {
        let path = steps(error.instance_path().as_str());
        let at = error.schema_path().as_str();
        let stands = match self.stands(&path) {
            Ok(stands) => stands,
            Err(fault) => return faults.push(fault),
        };
        let subject = stands.subject();
        let words = match error.kind() {
            ValidationErrorKind::AdditionalProperties { unexpected } => {
                for key in unexpected {
                    faults.push(match self.names_key(&path, &stands, key) {
                        Ok(named) => {
                            let words =
                                format!("{subject} has no key {}{}", shown(key), instead(key, at));
                            Fault::new(named.line, &stands.place, words)
                        }
                        Err(fault) => fault,
                    });
                }
                return;
            }
            ValidationErrorKind::PropertyNames { error: of_name } => {
                let key = of_name.instance().as_str().unwrap_or_default();
                faults.push(match self.names_key(&path, &stands, key) {
                    Ok(named) => {
                        let mut words = format!("{subject} takes no {}", shown(key));
                        if let Some(why) = description(at) {
                            words.push_str(&format!(": {why}"));
                        }
                        Fault::new(named.line, &stands.place, words)
                    }
                    Err(fault) => fault,
                });
                return;
            }
            ValidationErrorKind::Required { property } => {
                format!("{subject} lacks {}", property.as_str().unwrap_or_default())
            }
            ValidationErrorKind::Enum { options } => {
                format!("{subject} takes {}", either(&texts(Some(&**options))))
            }
            ValidationErrorKind::AnyOf { .. } if !one_of_these(at).is_empty() => {
                format!("{subject} takes {}, or both", either(&one_of_these(at)))
            }
            _ => match description(at) {
                Some(takes) => format!("{subject} does not hold: {takes}"),
                None if schema_at(at).and_then(Value::as_str) == Some("object") => {
                    format!("{subject} takes a table")
                }
                None => format!("{subject} is not what the format takes"),
            },
        };
        faults.push(Fault::new(stands.line, &stands.place, words));
    }

    /// Reads the length of each `soak_time` of `policy`
    /// (a-length-of-time-is-a-whole-number-and-one-unit). The schema holds
    /// its form, so only one too long to count is refused.
    fn soaks(&self, policy: &mut Policy, faults: &mut Vec<Fault>) {
        for (tier, gates) in &mut policy.tiers {
            for (gate, asked) in gates {
                let Some(written) = &asked.soak_time else {
                    continue;
                };
                if let Ok(soak) = weir_duration::parse_duration(written, &DurationOptions::new()) {
                    asked.soak = Some(soak);
                    continue;
                }
                let path = ["tier", tier.name(), gate.name(), "soak_time"].map(str::to_owned);
                faults.push(match self.stands(&path) {
                    Ok(stands) => {
                        let words = format!("{} is too long a time to count", stands.subject());
                        Fault::new(stands.line, &stands.place, words)
                    }
                    Err(fault) => fault,
                });
            }
        }
    }
}

/// The key `name` of `table` and its value.
fn entry<'a, 'i>(
    table: &'a DeTable<'i>,
    name: &str,
) -> Option<(&'a Spanned<DeString<'i>>, &'a Spanned<DeValue<'i>>)> {
    table.iter().find(|(key, _)| **key.get_ref() == *name)
}

/// The refusal of a key that has a secret's form, in the table and on the
/// line of `stands`.
fn hidden(stands: &Stands) -> Fault {
    let words = format!(
        "{} has a key that the format does not define, whose name has the form of a secret",
        stands.subject()
    );
    Fault::new(stands.line, &stands.place, words)
}

fn join(place: &mut String, part: &str) {
    if !place.is_empty() {
        place.push('.');
    }
    place.push_str(part);
}

/// The key `key` as TOML writes it: in quotes where it is no bare key, so
/// that none breaks a line or controls a terminal.
fn shown(key: &str) -> String {
    let bare = |letter: u8| letter.is_ascii_alphanumeric() || matches!(letter, b'_' | b'-');
    if !key.is_empty() && key.bytes().all(bare) {
        key.to_owned()
    } else {
        format!("{key:?}")
    }
}

/// The steps of the JSON Pointer `pointer`.
fn steps(pointer: &str) -> Vec<String> {
    let steps = pointer.split('/').skip(1);
    steps
        .map(|step| step.replace("~1", "/").replace("~0", "~"))
        .collect()
}

/// The part of the published schema at `pointer`.
fn schema_at(pointer: &str) -> Option<&'static Value> {
    CHECKER.0.pointer(pointer)
}

/// What stands beside the keyword at `pointer` of the published schema,
/// under the keyword `name`.
fn beside(pointer: &str, name: &str) -> Option<&'static Value> {
    let (above, _) = pointer.rsplit_once('/')?;
    schema_at(above)?.get(name)
}

/// The nearest description above the keyword at `pointer` of the published
/// schema. The schema's own, at its root, says nothing of one place, so it
/// is none.
fn description(pointer: &str) -> Option<&'static str> {
    let mut at = pointer;
    while let Some((above, _)) = at.rsplit_once('/').filter(|(above, _)| !above.is_empty()) {
        let found = schema_at(above).and_then(|part| part.get("description")?.as_str());
        if found.is_some() {
            return found;
        }
        at = above;
    }
    None
}

/// The texts of the list `list`.
fn texts(list: Option<&Value>) -> Vec<&str> {
    let list = list.and_then(Value::as_array).into_iter().flatten();
    list.filter_map(Value::as_str).collect()
}

/// The keys of which the `anyOf` at `pointer` requires one, where it is of
/// that form.
fn one_of_these(pointer: &str) -> Vec<&'static str> {
    let forms = schema_at(pointer).and_then(Value::as_array);
    forms
        .into_iter()
        .flatten()
        .flat_map(|form| texts(form.get("required")))
        .collect()
}

/// `words` with `or` before the last.
fn either(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [word] => (*word).to_owned(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
    }
}

/// What to write in place of the undefined key `key`, which the
/// `additionalProperties` at `pointer` of the schema refused: the key that
/// the format renamed it to, else the closest that the table takes, else
/// nothing
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn instead(key: &str, pointer: &str) -> String {
    let Some(takes) = beside(pointer, "properties").and_then(Value::as_object) else {
        return String::new();
    };
    let renamed = RENAMED
        .iter()
        .find(|(old, _, new)| *old == key && takes.contains_key(*new));
    if let Some((_, _, new)) = renamed {
        return format!(": write {new} in its place");
    }
    takes
        .keys()
        .map(|known| (known, strsim::normalized_damerau_levenshtein(key, known)))
        .filter(|(_, near)| *near >= CLOSE)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or_else(String::new, |(known, _)| format!(": did you mean {known}?"))
}

fn json_of_table(table: &DeTable<'_>) -> Value {
    let keys = table
        .iter()
        .map(|(key, value)| (key.get_ref().to_string(), json_of(value.get_ref())));
    Value::Object(keys.collect::<Map<_, _>>())
}

/// `value` as JSON, for the schema. No key of the format takes a number with
/// a fraction or a time, so each is null, which none takes either. A whole
/// number past what JSON's reader holds is the nearest that it holds.
fn json_of(value: &DeValue<'_>) -> Value {
    match value {
        DeValue::String(text) => Value::String(text.to_string()),
        DeValue::Integer(number) => match i64::from_str_radix(number.as_str(), number.radix()) {
            Ok(number) => number.into(),
            Err(_) if number.as_str().starts_with('-') => i64::MIN.into(),
            Err(_) => u64::MAX.into(),
        },
        DeValue::Boolean(yes) => Value::Bool(*yes),
        DeValue::Float(_) | DeValue::Datetime(_) => Value::Null,
        DeValue::Array(list) => list.iter().map(|value| json_of(value.get_ref())).collect(),
        DeValue::Table(table) => json_of_table(table),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The checker builds from the schema, and a policy with every key of
    /// format 4 reads.
    #[test]
    fn the_schema_builds() {
        let own = r##"
format = 4
extends = "acme/strict@1.2.3"
adds = ["acme-accessibility/checks@0.1.0"]
testing_tier = "standard"
planning_tier = "auto"

[[paths]]
match = ["docs/**"]
testing_tier = "low"
planning_tier = "none"

[tier.standard.submit]
require = ["#check-fast"]

[tier.standard.stable]
require = ["#check-slow"]
policy = "manual"
approvers = ["@release"]
approvals = 2
soak_time = "2d"

[tier.standard.deploy]
canary = true
soak_time = "90m"

[tier.standard.flaky]
reads = "quarantine"
policy = "manual"
approvers = ["@release"]
approvals = 1
"##;
        let policy = Policy::read(own).unwrap();
        let named: Vec<&str> = policy.names().map(Reference::as_str).collect();
        assert_eq!(
            named,
            ["acme/strict@1.2.3", "acme-accessibility/checks@0.1.0"]
        );
        let stable = &policy.tiers[&Tier::Standard][&Gate::Stable];
        assert_eq!(stable.approvals(), 2);
        assert_eq!(stable.soak, Some(Duration::from_secs(2 * 24 * 60 * 60)));

        let plugins = r##"
format = 4
plugin = "acme-accessibility"

[tier.critical.main]
require = ["#check-accessibility"]
"##;
        let policy = Policy::read(plugins).unwrap();
        assert_eq!(policy.plugin.as_deref(), Some("acme-accessibility"));
    }
    /// A check at each gate, or at none, in `standard` and in `critical`:
    /// `critical` asks less in exactly the policies where it requires the
    /// check at a later gate or never, and there at the gate of `standard`.
    #[test]
    fn each_place_of_a_check() {
        let gates = &GATES[..6];
        let none = gates.len();
        let at = |tier: Tier, place: usize| {
            gates.get(place).map_or_else(String::new, |gate| {
                let (tier, gate) = (tier.name(), gate.name());
                format!("[tier.{tier}.{gate}]\nrequire = [\"#check-contract\"]\n")
            })
        };
        for lower in 0..=none {
            for higher in 0..=none {
                let text = format!(
                    "format = 4\n{}{}",
                    at(Tier::Standard, lower),
                    at(Tier::Critical, higher)
                );
                let policy = Policy::read(&text).unwrap();
                let faults = judge(&policy, &BTreeMap::new()).err().unwrap_or_default();
                let found: Vec<Less> = faults
                    .into_iter()
                    .filter_map(|fault| fault.less.map(|less| *less))
                    .collect();
                let expected: Vec<Less> = gates
                    .get(lower)
                    .filter(|_| higher > lower)
                    .map(|gate| Less {
                        tier: "critical",
                        below: "standard",
                        gate: gate.name(),
                        missing: "#check-contract".to_owned(),
                    })
                    .into_iter()
                    .collect();
                assert_eq!(found, expected, "{text}");
            }
        }
    }
}
