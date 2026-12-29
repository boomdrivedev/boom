//! How two contexts relate, as a claim of the kind `relationship` holds it:
//! its pattern of domain-driven design, its two equals or its upstream and
//! downstream sides with their roles, and the terms that cross it
//! (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind). It is
//! read and written here in the form of version 8 of the store's schema,
//! held to its form, and written as its one line, which each view gives. A
//! read passes over a field that it does not know, in the relationship, in
//! a side and in a crossing
//! (a-reader-ignores-properties-its-pinned-set-lacks).

use serde::{Deserialize, Serialize};

use crate::claim::edge;

/// A pattern of domain-driven design's context map. With the feature
/// `clap`, boom's command line takes it as an argument.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "clap",
    derive(clap::ValueEnum),
    clap(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    /// Two equals whose teams plan their changes together.
    Partnership,
    /// Two equals that own a part of the model together.
    SharedKernel,
    /// The upstream team plans for the needs of the downstream team.
    CustomerSupplier,
    /// The downstream side takes the upstream model as it is.
    Conformist,
    /// The downstream side translates the upstream model into its own.
    AnticorruptionLayer,
    /// The upstream side offers one way in for each context downstream.
    OpenHostService,
    /// The upstream side publishes the words that cross.
    PublishedLanguage,
}

/// The seven patterns, in the order that the schema gives them.
pub const PATTERNS: [Pattern; 7] = [
    Pattern::Partnership,
    Pattern::SharedKernel,
    Pattern::CustomerSupplier,
    Pattern::Conformist,
    Pattern::AnticorruptionLayer,
    Pattern::OpenHostService,
    Pattern::PublishedLanguage,
];

impl Pattern {
    /// The pattern as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Pattern::Partnership => "partnership",
            Pattern::SharedKernel => "shared_kernel",
            Pattern::CustomerSupplier => "customer_supplier",
            Pattern::Conformist => "conformist",
            Pattern::AnticorruptionLayer => "anticorruption_layer",
            Pattern::OpenHostService => "open_host_service",
            Pattern::PublishedLanguage => "published_language",
        }
    }

    /// The pattern in the words of its method.
    pub fn words(self) -> &'static str {
        match self {
            Pattern::Partnership => "partnership",
            Pattern::SharedKernel => "shared kernel",
            Pattern::CustomerSupplier => "customer and supplier",
            Pattern::Conformist => "conformist",
            Pattern::AnticorruptionLayer => "anticorruption layer",
            Pattern::OpenHostService => "open host service",
            Pattern::PublishedLanguage => "published language",
        }
    }

    /// Whether it joins two equals, with no side.
    pub fn joins_equals(self) -> bool {
        matches!(self, Pattern::Partnership | Pattern::SharedKernel)
    }

    /// The upstream role that the pattern names, where it names one.
    pub fn upstream_role(self) -> Option<UpstreamRole> {
        match self {
            Pattern::CustomerSupplier => Some(UpstreamRole::Supplier),
            Pattern::OpenHostService => Some(UpstreamRole::OpenHostService),
            Pattern::PublishedLanguage => Some(UpstreamRole::PublishedLanguage),
            _ => None,
        }
    }

    /// The downstream role that the pattern names, where it names one.
    pub fn downstream_role(self) -> Option<DownstreamRole> {
        match self {
            Pattern::CustomerSupplier => Some(DownstreamRole::Customer),
            Pattern::Conformist => Some(DownstreamRole::Conformist),
            Pattern::AnticorruptionLayer => Some(DownstreamRole::AnticorruptionLayer),
            _ => None,
        }
    }
}

/// The names of the seven patterns, for a refusal.
pub fn patterns_words() -> String {
    PATTERNS.map(Pattern::as_str).join(", ")
}

/// What the upstream side does for the other, in the order that a version
/// keeps them.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(
    feature = "clap",
    derive(clap::ValueEnum),
    clap(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum UpstreamRole {
    /// It plans for its customer.
    Supplier,
    /// It is one way in for each context downstream.
    OpenHostService,
    /// It publishes the words that cross.
    PublishedLanguage,
}

impl UpstreamRole {
    /// The role as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            UpstreamRole::Supplier => "supplier",
            UpstreamRole::OpenHostService => "open_host_service",
            UpstreamRole::PublishedLanguage => "published_language",
        }
    }
}

/// How the downstream side takes what reaches it, in the order that a
/// version keeps them.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(
    feature = "clap",
    derive(clap::ValueEnum),
    clap(rename_all = "snake_case")
)]
#[serde(rename_all = "snake_case")]
pub enum DownstreamRole {
    /// Its needs are planned for.
    Customer,
    /// It takes the upstream model as it is.
    Conformist,
    /// It translates the upstream model into its own.
    AnticorruptionLayer,
}

impl DownstreamRole {
    /// The role as an entry writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            DownstreamRole::Customer => "customer",
            DownstreamRole::Conformist => "conformist",
            DownstreamRole::AnticorruptionLayer => "anticorruption_layer",
        }
    }
}

/// The three roles of a downstream side, for a refusal.
pub const DOWNSTREAM_ROLES: &str = "customer, conformist or anticorruption_layer";

/// One side of a relationship: its context and its roles.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Side<R> {
    /// The context, `<name>@<version>` of the version that it meant.
    pub context: String,
    /// Its roles, each one time, in their order.
    pub roles: Vec<R>,
}

/// The two contexts of a relationship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Parties {
    /// Two equals, each `<name>@<version>`, sorted by name.
    Equals(Vec<String>),
    /// An upstream and a downstream side.
    Sides {
        /// The side whose changes reach the other.
        upstream: Side<UpstreamRole>,
        /// The side that the changes reach.
        downstream: Side<DownstreamRole>,
    },
}

/// A term that crosses a relationship, and the context that defines it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Crossing {
    /// The term, `<name>@<version>`.
    pub term: String,
    /// The one of the relationship's contexts that defines it,
    /// `<name>@<version>`.
    pub context: String,
}

/// How two contexts relate.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(try_from = "Written", into = "Written")]
pub struct Relationship {
    /// Its pattern.
    pub pattern: Pattern,
    /// Its two contexts.
    pub parties: Parties,
    /// The terms that cross it, in the order given.
    pub terms: Vec<Crossing>,
}

/// A relationship as an entry writes it.
#[derive(Serialize, Deserialize)]
struct Written {
    pattern: Pattern,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contexts: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    upstream: Option<Side<UpstreamRole>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    downstream: Option<Side<DownstreamRole>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    terms: Vec<Crossing>,
}

impl TryFrom<Written> for Relationship {
    type Error = String;

    fn try_from(written: Written) -> Result<Self, String> {
        let pattern = written.pattern;
        let parties = match (written.contexts, written.upstream, written.downstream) {
            (Some(contexts), None, None) if pattern.joins_equals() => Parties::Equals(contexts),
            (None, Some(upstream), Some(downstream)) if !pattern.joins_equals() => Parties::Sides {
                upstream,
                downstream,
            },
            _ => return Err(shape(pattern)),
        };
        Ok(Relationship {
            pattern,
            parties,
            terms: written.terms,
        })
    }
}

impl From<Relationship> for Written {
    fn from(relationship: Relationship) -> Written {
        let (contexts, upstream, downstream) = match relationship.parties {
            Parties::Equals(contexts) => (Some(contexts), None, None),
            Parties::Sides {
                upstream,
                downstream,
            } => (None, Some(upstream), Some(downstream)),
        };
        Written {
            pattern: relationship.pattern,
            contexts,
            upstream,
            downstream,
            terms: relationship.terms,
        }
    }
}

/// What a relationship of `pattern` names, for a refusal of another shape.
fn shape(pattern: Pattern) -> String {
    if pattern.joins_equals() {
        format!("a {} joins two equals, and names no side", pattern.words())
    } else {
        format!(
            "a relationship of the pattern {} names an upstream and a downstream side",
            pattern.as_str()
        )
    }
}

/// `roles` as a version keeps them: with `named`, the pattern's own, each
/// one time and in their order.
pub fn roles<R: Ord + Copy>(given: &[R], named: Option<R>) -> Vec<R> {
    let mut roles: Vec<R> = given.iter().copied().chain(named).collect();
    roles.sort();
    roles.dedup();
    roles
}

/// The name in `<name>@<version>`.
fn name_of(stored: &str) -> &str {
    stored.split_once('@').map_or(stored, |(name, _)| name)
}

impl Relationship {
    /// Its two contexts, each `<name>@<version>`: the upstream one first,
    /// or two equals by name.
    pub fn contexts(&self) -> Vec<&str> {
        match &self.parties {
            Parties::Equals(contexts) => contexts.iter().map(String::as_str).collect(),
            Parties::Sides {
                upstream,
                downstream,
            } => vec![&upstream.context, &downstream.context],
        }
    }

    /// The names of its two contexts, in the order of
    /// [`Relationship::contexts`].
    pub fn context_names(&self) -> Vec<&str> {
        self.contexts().into_iter().map(name_of).collect()
    }

    /// The roles of each of its two contexts as an entry writes them, in
    /// the order of [`Relationship::contexts`]: none for two equals.
    pub fn role_names(&self) -> [Vec<&'static str>; 2] {
        match &self.parties {
            Parties::Equals(_) => [Vec::new(), Vec::new()],
            Parties::Sides {
                upstream,
                downstream,
            } => [
                upstream.roles.iter().map(|role| role.as_str()).collect(),
                downstream.roles.iter().map(|role| role.as_str()).collect(),
            ],
        }
    }

    /// The names of its two contexts, sorted, so that two relationships of
    /// the same two contexts have the same pair in whatever direction.
    pub fn pair(&self) -> Vec<&str> {
        let mut names = self.context_names();
        names.sort_unstable();
        names
    }

    /// The names of its contexts and of the terms that cross it, by which
    /// a search finds it.
    pub fn searched(&self) -> String {
        self.contexts()
            .into_iter()
            .chain(self.terms.iter().map(|crossing| crossing.term.as_str()))
            .map(name_of)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Its form: its pattern's shape, two contexts that differ, two equals
    /// by name, each role one time and in its order with the pattern's own
    /// among them, one downstream role at least, and each term one time,
    /// defined by one of the two contexts.
    pub fn check(&self) -> Result<(), String> {
        let contexts = self.contexts();
        for stored in &contexts {
            edge(stored)?;
        }
        match &self.parties {
            Parties::Equals(equals) => {
                if !self.pattern.joins_equals() {
                    return Err(shape(self.pattern));
                }
                let [first, second] = equals.as_slice() else {
                    return Err(format!(
                        "a relationship joins two contexts: this one names {}",
                        equals.len()
                    ));
                };
                if name_of(first) > name_of(second) {
                    return Err(format!(
                        "a relationship keeps its two equals by name: {second} comes before {first}"
                    ));
                }
            }
            Parties::Sides {
                upstream,
                downstream,
            } => {
                if self.pattern.joins_equals() {
                    return Err(shape(self.pattern));
                }
                check_roles(
                    "upstream",
                    &upstream.roles,
                    self.pattern,
                    self.pattern.upstream_role(),
                    UpstreamRole::as_str,
                )?;
                if downstream.roles.is_empty() {
                    return Err(format!(
                        "a downstream side has one role at least, {DOWNSTREAM_ROLES}: {} has none",
                        name_of(&downstream.context)
                    ));
                }
                check_roles(
                    "downstream",
                    &downstream.roles,
                    self.pattern,
                    self.pattern.downstream_role(),
                    DownstreamRole::as_str,
                )?;
            }
        }
        if let [first, second] = contexts.as_slice() {
            if name_of(first) == name_of(second) {
                return Err(format!(
                    "a relationship joins two contexts: this one names {} two times",
                    name_of(first)
                ));
            }
        }
        for (at, crossing) in self.terms.iter().enumerate() {
            edge(&crossing.term)?;
            if !contexts.contains(&crossing.context.as_str()) {
                return Err(format!(
                    "a term that crosses is defined by one of the relationship's contexts: {} is neither of them",
                    crossing.context
                ));
            }
            if self.terms[..at]
                .iter()
                .any(|before| before.term == crossing.term)
            {
                return Err(names_twice(name_of(&crossing.term)));
            }
        }
        Ok(())
    }

    /// The relationship in one line, the same words in each view: its two
    /// contexts, the words of its pattern, each role that the pattern does
    /// not name, and each term that crosses with the context that defines
    /// it.
    pub fn line(&self) -> String {
        self.pieces()
            .into_iter()
            .map(|piece| match piece {
                Piece::Words(words) => words,
                Piece::Claim(stored) => name_of(stored),
            })
            .collect()
    }

    /// The line in pieces, so that a page can make each name of a claim a
    /// link.
    pub fn pieces(&self) -> Vec<Piece<'_>> {
        use Piece::{Claim, Words};
        let mut pieces = Vec::new();
        match &self.parties {
            Parties::Equals(contexts) => {
                for (at, context) in contexts.iter().enumerate() {
                    if at > 0 {
                        pieces.push(Words(" -- "));
                    }
                    pieces.push(Claim(context));
                }
                pieces.extend([Words(": "), Words(self.pattern.words())]);
            }
            Parties::Sides {
                upstream,
                downstream,
            } => {
                pieces.extend([
                    Claim(&upstream.context),
                    Words(" -> "),
                    Claim(&downstream.context),
                    Words(": "),
                    Words(self.pattern.words()),
                ]);
                for role in &upstream.roles {
                    if Some(*role) != self.pattern.upstream_role() {
                        pieces.extend([
                            Words("; "),
                            Claim(&upstream.context),
                            Words(match role {
                                UpstreamRole::Supplier => " is a supplier",
                                UpstreamRole::OpenHostService => " offers an open host service",
                                UpstreamRole::PublishedLanguage => " offers a published language",
                            }),
                        ]);
                    }
                }
                for role in &downstream.roles {
                    if Some(*role) != self.pattern.downstream_role() {
                        pieces.extend([
                            Words("; "),
                            Claim(&downstream.context),
                            Words(match role {
                                DownstreamRole::Customer => " is a customer",
                                DownstreamRole::Conformist => " conforms",
                                DownstreamRole::AnticorruptionLayer => {
                                    " keeps an anticorruption layer"
                                }
                            }),
                        ]);
                    }
                }
            }
        }
        for crossing in &self.terms {
            pieces.extend([
                Words("; "),
                Claim(&crossing.term),
                Words(" crosses, "),
                Claim(&crossing.context),
                Words(" defines it"),
            ]);
        }
        pieces
    }
}

/// A piece of a relationship's line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    /// Words of the line.
    Words(&'a str),
    /// A context or a term, `<name>@<version>`, which the line gives by
    /// its name.
    Claim(&'a str),
}

/// A refusal of a relationship that names the term `name` two times.
pub fn names_twice(name: &str) -> String {
    format!("a relationship names each term one time: it names {name} two times")
}

/// The roles of the side `side`: each one time, in their order, with the
/// role that `pattern` names, `named`, among them.
fn check_roles<R: Ord + Copy>(
    side: &str,
    held: &[R],
    pattern: Pattern,
    named: Option<R>,
    word: fn(R) -> &'static str,
) -> Result<(), String> {
    for pair in held.windows(2) {
        if pair[0] == pair[1] {
            return Err(format!(
                "a side names each role one time: the {side} side names {} two times",
                word(pair[0])
            ));
        }
        if pair[0] > pair[1] {
            return Err(format!(
                "a side keeps its roles in their order: {} comes before {}",
                word(pair[1]),
                word(pair[0])
            ));
        }
    }
    match named {
        Some(role) if !held.contains(&role) => Err(format!(
            "a relationship of the pattern {} has the {side} role {}: this one lacks it",
            pattern.as_str(),
            word(role)
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOG: &str = "catalog@aaaaaaaaaaaa";
    const CHECKOUT: &str = "checkout@bbbbbbbbbbbb";
    const KERNEL: &str = "core-utils@cccccccccccc";
    const PRICE: &str = "price@dddddddddddd";

    fn sides(pattern: Pattern, up: &[UpstreamRole], down: &[DownstreamRole]) -> Relationship {
        Relationship {
            pattern,
            parties: Parties::Sides {
                upstream: Side {
                    context: CATALOG.to_owned(),
                    roles: roles(up, pattern.upstream_role()),
                },
                downstream: Side {
                    context: CHECKOUT.to_owned(),
                    roles: roles(down, pattern.downstream_role()),
                },
            },
            terms: Vec::new(),
        }
    }

    fn equals(pattern: Pattern, contexts: &[&str]) -> Relationship {
        Relationship {
            pattern,
            parties: Parties::Equals(contexts.iter().map(|&name| name.to_owned()).collect()),
            terms: Vec::new(),
        }
    }

    fn crossing(term: &str, context: &str) -> Crossing {
        Crossing {
            term: term.to_owned(),
            context: context.to_owned(),
        }
    }

    /// A relationship of each pattern, with a term.
    fn each() -> Vec<Relationship> {
        PATTERNS
            .into_iter()
            .map(|pattern| {
                let mut one = if pattern.joins_equals() {
                    equals(pattern, &[CHECKOUT, KERNEL])
                } else {
                    sides(pattern, &[], &[DownstreamRole::Conformist])
                };
                let context = one.contexts()[0].to_owned();
                one.terms = vec![crossing(PRICE, &context)];
                one
            })
            .collect()
    }

    #[test]
    fn each_pattern_reads_and_writes_back() {
        for one in each() {
            assert_eq!(one.check(), Ok(()), "{one:?}");
            let written = serde_json::to_string(&one).unwrap();
            assert_eq!(serde_json::from_str::<Relationship>(&written).unwrap(), one);
        }
        assert_eq!(
            serde_json::to_string(&equals(Pattern::SharedKernel, &[CHECKOUT, KERNEL])).unwrap(),
            r#"{"pattern":"shared_kernel","contexts":["checkout@bbbbbbbbbbbb","core-utils@cccccccccccc"]}"#
        );
        assert_eq!(
            serde_json::to_string(&sides(Pattern::Conformist, &[], &[])).unwrap(),
            r#"{"pattern":"conformist","upstream":{"context":"catalog@aaaaaaaaaaaa","roles":[]},"downstream":{"context":"checkout@bbbbbbbbbbbb","roles":["conformist"]}}"#
        );
    }

    #[test]
    fn a_shape_that_is_not_the_patterns_does_not_read() {
        for written in [
            r#"{"pattern":"partnership"}"#,
            r#"{"pattern":"conformist","contexts":["a@aaaaaaaaaaaa","b@bbbbbbbbbbbb"]}"#,
            r#"{"pattern":"conformist","upstream":{"context":"a@aaaaaaaaaaaa","roles":[]}}"#,
            r#"{"pattern":"separate_ways","contexts":["a@aaaaaaaaaaaa","b@bbbbbbbbbbbb"]}"#,
        ] {
            assert!(
                serde_json::from_str::<Relationship>(written).is_err(),
                "{written}"
            );
        }
    }

    /// A field that the judge does not know, in the relationship, in each
    /// side and in a crossing, is read past
    /// (a-reader-ignores-properties-its-pinned-set-lacks). No such field is
    /// lost from the log, which keeps the signed part as written, and boom
    /// commits none ([`crate::entry::fields_not_known`]).
    #[test]
    fn a_field_that_the_judge_does_not_know_is_read_past() {
        let mut one = sides(Pattern::Conformist, &[], &[]);
        one.terms = vec![crossing(PRICE, CATALOG)];
        for place in ["", "/upstream", "/downstream", "/terms/0"] {
            let mut written = serde_json::to_value(&one).unwrap();
            written.pointer_mut(place).unwrap()["colour"] = "red".into();
            assert_eq!(
                serde_json::from_value::<Relationship>(written).unwrap(),
                one,
                "{place}"
            );
        }
    }

    #[test]
    fn each_refusal_of_a_form() {
        let mut out_of_order = sides(Pattern::OpenHostService, &[], &[DownstreamRole::Conformist]);
        let mut twice = out_of_order.clone();
        let mut lacking = out_of_order.clone();
        for (one, given) in [
            (
                &mut out_of_order,
                vec![
                    UpstreamRole::PublishedLanguage,
                    UpstreamRole::OpenHostService,
                ],
            ),
            (
                &mut twice,
                vec![UpstreamRole::OpenHostService, UpstreamRole::OpenHostService],
            ),
            (&mut lacking, vec![UpstreamRole::Supplier]),
        ] {
            if let Parties::Sides { upstream, .. } = &mut one.parties {
                upstream.roles = given;
            }
        }
        let mut third = sides(Pattern::Conformist, &[], &[]);
        third.terms = vec![crossing(PRICE, KERNEL)];
        let mut two_terms = sides(Pattern::Conformist, &[], &[]);
        two_terms.terms = vec![crossing(PRICE, CATALOG), crossing(PRICE, CHECKOUT)];
        let mut unversioned = equals(Pattern::Partnership, &["catalog", CHECKOUT]);
        unversioned.terms = Vec::new();
        for (one, words) in [
            (
                equals(Pattern::Partnership, &[CHECKOUT]),
                "a relationship joins two contexts: this one names 1",
            ),
            (
                equals(Pattern::Partnership, &[CATALOG, CHECKOUT, KERNEL]),
                "a relationship joins two contexts: this one names 3",
            ),
            (
                equals(Pattern::Partnership, &[CHECKOUT, CATALOG]),
                "a relationship keeps its two equals by name",
            ),
            (
                equals(Pattern::Partnership, &[CHECKOUT, "checkout@eeeeeeeeeeee"]),
                "names checkout two times",
            ),
            (
                equals(Pattern::Conformist, &[CATALOG, CHECKOUT]),
                "names an upstream and a downstream side",
            ),
            (sides(Pattern::Partnership, &[], &[]), "joins two equals"),
            (
                sides(Pattern::PublishedLanguage, &[], &[]),
                "one role at least, customer, conformist or anticorruption_layer",
            ),
            (out_of_order, "keeps its roles in their order"),
            (twice, "names open_host_service two times"),
            (lacking, "has the upstream role open_host_service"),
            (third, "is neither of them"),
            (two_terms, "it names price two times"),
            (unversioned, "<name>@<version>"),
        ] {
            let why = one.check().unwrap_err();
            assert!(why.contains(words), "{words}: {why}");
        }
    }

    #[test]
    fn roles_are_kept_in_their_order() {
        let given = [UpstreamRole::PublishedLanguage, UpstreamRole::Supplier];
        assert_eq!(
            roles(&given, Some(UpstreamRole::OpenHostService)),
            [
                UpstreamRole::Supplier,
                UpstreamRole::OpenHostService,
                UpstreamRole::PublishedLanguage
            ]
        );
        assert_eq!(roles(&given, Some(UpstreamRole::Supplier)).len(), 2);
    }

    #[test]
    fn a_pair_has_no_direction() {
        let one = sides(Pattern::Conformist, &[], &[]);
        assert_eq!(one.pair(), ["catalog", "checkout"]);
        let turned = Relationship {
            parties: Parties::Sides {
                upstream: Side {
                    context: CHECKOUT.to_owned(),
                    roles: Vec::new(),
                },
                downstream: Side {
                    context: CATALOG.to_owned(),
                    roles: vec![DownstreamRole::Conformist],
                },
            },
            ..one.clone()
        };
        assert_eq!(turned.pair(), one.pair());
        assert_ne!(turned.contexts(), one.contexts());
    }

    #[test]
    fn the_line_of_each_pattern_and_each_role() {
        let mut full = sides(
            Pattern::OpenHostService,
            &[UpstreamRole::PublishedLanguage],
            &[DownstreamRole::Conformist],
        );
        full.terms = vec![crossing(PRICE, CATALOG)];
        assert_eq!(full.searched(), "catalog checkout price");
        for (one, line) in [
            (full, "catalog -> checkout: open host service; catalog offers a published language; checkout conforms; price crosses, catalog defines it"),
            (equals(Pattern::SharedKernel, &[CHECKOUT, KERNEL]), "checkout -- core-utils: shared kernel"),
            (equals(Pattern::Partnership, &[CATALOG, CHECKOUT]), "catalog -- checkout: partnership"),
            (sides(Pattern::CustomerSupplier, &[], &[]), "catalog -> checkout: customer and supplier"),
            (sides(Pattern::Conformist, &[], &[]), "catalog -> checkout: conformist"),
            (
                sides(Pattern::AnticorruptionLayer, &[UpstreamRole::Supplier, UpstreamRole::OpenHostService], &[]),
                "catalog -> checkout: anticorruption layer; catalog is a supplier; catalog offers an open host service",
            ),
            (
                sides(Pattern::PublishedLanguage, &[], &[DownstreamRole::Customer, DownstreamRole::AnticorruptionLayer]),
                "catalog -> checkout: published language; checkout is a customer; checkout keeps an anticorruption layer",
            ),
        ] {
            assert_eq!(one.line(), line);
        }
    }
}
