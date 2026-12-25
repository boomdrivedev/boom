//! A context's two tiers: its testing tier, which decides what each gate
//! asks, and its planning tier, which decides whether a plan comes before a
//! build and whether a person reads it
//! (a-context-can-hold-its-own-planning-level). They are two types, so no
//! code sets one from the other. A context that gives no tier leaves its
//! paths the policy file's, which can be any tier, and never the planning
//! tier `none`. Boom reads no policy file and no repository, so it names
//! the globs whose paths can get a lighter tier, and computes no path's
//! tier (a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::claim::Proposal;

/// What a mistake costs in a context, which decides what each gate asks,
/// from the lightest to the strictest. With the feature `clap`, boom's
/// command line takes it as an argument.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[serde(rename_all = "lowercase")]
pub enum TestingTier {
    /// The lightest.
    Low,
    /// Between the two.
    Standard,
    /// The strictest.
    Critical,
}

/// Whether a plan comes before a build in a context, and whether a person
/// reads it, from the lightest to the strictest. With the feature `clap`,
/// boom's command line takes it as an argument.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[serde(rename_all = "lowercase")]
pub enum PlanningTier {
    /// No plan, the lightest.
    None,
    /// A plan that no person has to read.
    Auto,
    /// A plan that a person reads first, the strictest.
    Manual,
}

/// The words for a tier that a context does not give: the policy file's
/// counts for its paths.
pub const POLICY_FILES: &str = "the policy file's";

/// One of the two tiers: its name, its order and its words.
pub trait Tier: Copy + Ord + 'static {
    /// The field of a version that holds it.
    const FIELD: &'static str;
    /// The tier in words, `testing tier`.
    const WORDS: &'static str;
    /// The flag of `boom propose` that gives it.
    const FLAG: &'static str;
    /// Each tier, from the lightest to the strictest.
    const ALL: [Self; 3];

    /// What a tier of this kind says, in words that follow its name on a
    /// page.
    const SAYS: &'static str;

    /// The tier's word, as an entry writes it.
    fn as_str(self) -> &'static str;

    /// What the tier does, in one short phrase, for a person who has seen
    /// no tier before, as version 4 of the policy file's format says it.
    fn does(self) -> &'static str;

    /// The tier that `word` names: refused, naming each, where none has it.
    fn parse(word: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.as_str() == word)
            .ok_or_else(|| {
                let [low, middle, high] = Self::ALL.map(Self::as_str);
                format!(
                    "a {} is {low}, {middle} or {high}: {word:?} is none of them",
                    Self::WORDS
                )
            })
    }
}

impl Tier for TestingTier {
    const FIELD: &'static str = "testing_tier";
    const WORDS: &'static str = "testing tier";
    const FLAG: &'static str = "--testing-tier";
    const ALL: [Self; 3] = [Self::Low, Self::Standard, Self::Critical];
    const SAYS: &'static str = "what each gate requires of a change";

    fn as_str(self) -> &'static str {
        match self {
            TestingTier::Low => "low",
            TestingTier::Standard => "standard",
            TestingTier::Critical => "critical",
        }
    }

    fn does(self) -> &'static str {
        match self {
            TestingTier::Low => "each gate requires the least",
            TestingTier::Standard => "each gate requires at least what low does",
            TestingTier::Critical => "each gate requires the most",
        }
    }
}

impl Tier for PlanningTier {
    const FIELD: &'static str = "planning_tier";
    const WORDS: &'static str = "planning tier";
    const FLAG: &'static str = "--planning-tier";
    const ALL: [Self; 3] = [Self::None, Self::Auto, Self::Manual];
    const SAYS: &'static str = "what comes before a build";

    fn as_str(self) -> &'static str {
        match self {
            PlanningTier::None => "none",
            PlanningTier::Auto => "auto",
            PlanningTier::Manual => "manual",
        }
    }

    fn does(self) -> &'static str {
        match self {
            PlanningTier::None => "no plan",
            PlanningTier::Auto => "the agent writes a plan, and the build starts by itself",
            PlanningTier::Manual => "a person reads the plan and lets the build start",
        }
    }
}

/// A tier that a context gives, or none, in words: its word, or
/// [`POLICY_FILES`], so that no reader takes a tier that is not given for
/// the planning tier `none`.
pub fn words<T: Tier>(tier: Option<T>) -> &'static str {
    tier.map_or(POLICY_FILES, T::as_str)
}

/// What the tier that a context gives does, in one short phrase, or where
/// the tier comes from where the context gives none.
pub fn does<T: Tier>(tier: Option<T>) -> &'static str {
    tier.map_or("this version gives none", T::does)
}

/// A tier that a context gives, or none, as JSON: its word, or null.
pub fn json_of<T: Tier>(tier: Option<T>) -> Value {
    tier.map_or(Value::Null, |tier| Value::from(tier.as_str()))
}

/// A glob whose paths can get a lighter tier by a person's accept of a
/// version of a context that waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lighter {
    /// The tier's field, `testing_tier` or `planning_tier`.
    pub tier: &'static str,
    /// The tier in words, `testing tier` or `planning tier`.
    pub words: &'static str,
    /// The glob, `<repository>:<pattern>`.
    pub glob: String,
    /// The word of the tier that the accepted version gives the glob, or
    /// none for the policy file's.
    pub from: Option<&'static str>,
    /// What the tier `from` does, where a version gives it.
    pub from_does: Option<&'static str>,
    /// The word of the tier that the version that waits gives it, or none
    /// for the policy file's.
    pub to: Option<&'static str>,
    /// What the tier `to` does, where a version gives it.
    pub to_does: Option<&'static str>,
}

impl Lighter {
    /// The item in its one JSON form.
    pub fn json(&self) -> Value {
        json!({
            "tier": self.tier,
            "glob": self.glob,
            "from": self.from,
            "to": self.to,
        })
    }
}

/// The globs whose paths can get a lighter tier once a person accepts
/// `waiting` in place of `accepted`, the context's accepted version, where
/// it has one: the testing tier's first, then the planning tier's, each in
/// the order of the globs. A version that does not own a glob, or gives no
/// tier, counts as the policy file's, which can be any tier.
pub fn lighter(accepted: Option<&Proposal>, waiting: &Proposal) -> Vec<Lighter> {
    let mut globs = waiting.paths.clone();
    globs.extend(accepted.iter().flat_map(|version| version.paths.clone()));
    let globs = crate::context::globs(&globs);
    let mut found = lighter_of(&globs, accepted, waiting, |version| version.testing_tier);
    found.extend(lighter_of(&globs, accepted, waiting, |version| {
        version.planning_tier
    }));
    found
}

/// The items of [`lighter`] of the tier that `given` reads.
fn lighter_of<T: Tier>(
    globs: &[String],
    accepted: Option<&Proposal>,
    waiting: &Proposal,
    given: fn(&Proposal) -> Option<T>,
) -> Vec<Lighter> {
    let gives = |version: Option<&Proposal>, glob: &String| {
        version
            .filter(|version| version.paths.contains(glob))
            .and_then(given)
    };
    globs
        .iter()
        .filter_map(|glob| {
            let (from, to) = (gives(accepted, glob), gives(Some(waiting), glob));
            can_be_lighter(from, to).then(|| Lighter {
                tier: T::FIELD,
                words: T::WORDS,
                glob: glob.clone(),
                from: from.map(T::as_str),
                from_does: from.map(T::does),
                to: to.map(T::as_str),
                to_does: to.map(T::does),
            })
        })
        .collect()
}

/// Whether `from` can be stricter than `to`, where none is the policy
/// file's, which can be any tier. The policy file's to the policy file's
/// is no change.
fn can_be_lighter<T: Tier>(from: Option<T>, to: Option<T>) -> bool {
    let [lightest, _, strictest] = T::ALL;
    match (from, to) {
        (Some(from), Some(to)) => to < from,
        (Some(from), None) => from != lightest,
        (None, Some(to)) => to != strictest,
        (None, None) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each tier's words, from the lightest to the strictest, read and
    /// given, and as an entry writes them.
    fn holds_its_words<T: Tier + std::fmt::Debug + Serialize>(given: [&str; 3]) {
        assert_eq!(T::ALL.map(T::as_str), given);
        for (tier, word) in T::ALL.into_iter().zip(given) {
            assert_eq!(T::parse(word), Ok(tier));
            assert_eq!(serde_json::to_value(tier).unwrap(), word);
            assert_eq!(words(Some(tier)), word);
            assert_eq!(json_of(Some(tier)), word);
        }
    }

    #[test]
    fn a_tier_is_read_from_its_word_and_given_as_it() {
        holds_its_words::<TestingTier>(["low", "standard", "critical"]);
        holds_its_words::<PlanningTier>(["none", "auto", "manual"]);
    }

    #[test]
    fn a_tier_is_ordered_from_the_lightest_to_the_strictest() {
        assert!(TestingTier::Low < TestingTier::Standard);
        assert!(TestingTier::Standard < TestingTier::Critical);
        assert!(PlanningTier::None < PlanningTier::Auto);
        assert!(PlanningTier::Auto < PlanningTier::Manual);
    }

    #[test]
    fn a_tier_that_is_none_is_refused_by_name() {
        for word in ["manual", "Low", "", "none"] {
            let why = TestingTier::parse(word).unwrap_err();
            assert!(why.contains("low, standard or critical"), "{why}");
            assert!(serde_json::from_value::<TestingTier>(word.into()).is_err());
        }
        let why = PlanningTier::parse("low").unwrap_err();
        assert!(why.contains("none, auto or manual"), "{why}");
        assert!(serde_json::from_value::<PlanningTier>("low".into()).is_err());
    }

    #[test]
    fn a_tier_that_a_context_does_not_give_is_the_policy_files() {
        assert_eq!(words(None::<TestingTier>), "the policy file's");
        assert_eq!(words(None::<PlanningTier>), "the policy file's");
        assert_ne!(words(None::<PlanningTier>), words(Some(PlanningTier::None)));
        assert_eq!(json_of(None::<PlanningTier>), Value::Null);
        assert_eq!(json_of(Some(PlanningTier::None)), "none");
    }

    /// A version of `payments` that owns `globs` and gives the two tiers.
    fn payments(
        globs: &[&str],
        testing: Option<TestingTier>,
        planning: Option<PlanningTier>,
    ) -> Proposal {
        let globs: Vec<String> = globs.iter().map(|glob| (*glob).to_owned()).collect();
        Proposal::context("payments", "Payments charges a card.", None, None, &globs)
            .giving_tiers(testing, planning)
    }

    const ONE: &str = "shop:src/payments/**";
    const OTHER: &str = "shop:src/refunds/**";

    /// The items as `(tier, glob, from, to)`.
    fn items(found: &[Lighter]) -> Vec<(&str, &str, Option<&'static str>, Option<&'static str>)> {
        found
            .iter()
            .map(|item| (item.tier, item.glob.as_str(), item.from, item.to))
            .collect()
    }

    /// One case for each pair of what the accepted and the waiting version
    /// give for one glob: the rows are `from`, the columns `to`, each the
    /// policy file's and then from the lightest to the strictest.
    const MOVES: [[bool; 4]; 4] = [
        [false, true, true, false],
        [false, false, false, false],
        [true, true, false, false],
        [true, true, true, false],
    ];

    /// The policy file's, then each tier.
    fn each<T: Tier>() -> [Option<T>; 4] {
        let [low, middle, high] = T::ALL.map(Some);
        [None, low, middle, high]
    }

    #[test]
    fn lighter_each_move_of_a_tier() {
        for (row, stands) in MOVES.iter().enumerate() {
            for (column, stands) in stands.iter().enumerate() {
                let (from, to) = (each::<TestingTier>()[row], each::<TestingTier>()[column]);
                let found = lighter(
                    Some(&payments(&[ONE], from, None)),
                    &payments(&[ONE], to, None),
                );
                let item = (
                    "testing_tier",
                    ONE,
                    from.map(Tier::as_str),
                    to.map(Tier::as_str),
                );
                let expected = if *stands { vec![item] } else { Vec::new() };
                assert_eq!(items(&found), expected, "{from:?} to {to:?}");

                let (from, to) = (each::<PlanningTier>()[row], each::<PlanningTier>()[column]);
                let found = lighter(
                    Some(&payments(&[ONE], None, from)),
                    &payments(&[ONE], None, to),
                );
                let item = (
                    "planning_tier",
                    ONE,
                    from.map(Tier::as_str),
                    to.map(Tier::as_str),
                );
                let expected = if *stands { vec![item] } else { Vec::new() };
                assert_eq!(items(&found), expected, "{from:?} to {to:?}");
            }
        }
    }

    #[test]
    fn lighter_the_first_version_of_a_context() {
        let first = payments(
            &[ONE, OTHER],
            Some(TestingTier::Low),
            Some(PlanningTier::Manual),
        );
        assert_eq!(
            items(&lighter(None, &first)),
            [
                ("testing_tier", ONE, None, Some("low")),
                ("testing_tier", OTHER, None, Some("low")),
            ]
        );
    }

    #[test]
    fn lighter_a_glob_that_the_version_drops() {
        let critical = Some(TestingTier::Critical);
        let found = lighter(
            Some(&payments(&[ONE, OTHER], critical, None)),
            &payments(&[ONE], critical, None),
        );
        assert_eq!(
            items(&found),
            [("testing_tier", OTHER, Some("critical"), None)]
        );
        assert_eq!(
            found[0].json(),
            json!({"tier": "testing_tier", "glob": OTHER, "from": "critical", "to": null})
        );
    }

    #[test]
    fn lighter_one_tier_lighter_and_the_other_stricter() {
        let found = lighter(
            Some(&payments(
                &[ONE, OTHER],
                Some(TestingTier::Critical),
                Some(PlanningTier::None),
            )),
            &payments(
                &[ONE, OTHER],
                Some(TestingTier::Low),
                Some(PlanningTier::Manual),
            ),
        );
        assert_eq!(
            items(&found),
            [
                ("testing_tier", ONE, Some("critical"), Some("low")),
                ("testing_tier", OTHER, Some("critical"), Some("low")),
            ]
        );
    }

    #[test]
    fn lighter_both_tiers_the_testing_tier_first() {
        let found = lighter(
            Some(&payments(
                &[OTHER, ONE],
                Some(TestingTier::Critical),
                Some(PlanningTier::Manual),
            )),
            &payments(&[ONE, OTHER], None, Some(PlanningTier::Auto)),
        );
        assert_eq!(
            items(&found),
            [
                ("testing_tier", ONE, Some("critical"), None),
                ("testing_tier", OTHER, Some("critical"), None),
                ("planning_tier", ONE, Some("manual"), Some("auto")),
                ("planning_tier", OTHER, Some("manual"), Some("auto")),
            ]
        );
    }
}
