//! A made-up log of a whole drive: a person, repositories, contexts,
//! claims of each kind with bodies and includes, the outline of the book,
//! notes, answers, accepts, rejects and withdrawals, each act of the
//! person signed with a key made for the log. Of each hundred entries,
//! how many are of each act and each kind, how many versions a claim has,
//! how long a body is and how many claims a narrative includes follow the
//! averages of a working store. Each word is made up, and the same number
//! of entries gives the same bytes.

pub mod judged;

use std::collections::BTreeSet;

use boom::claim::{Answer, Binding, Kind, Proposal, BOOK};
use boom::entry::{Act, Actor, Attach, Blob, Entry, Event, Named, Read, ReadUpTo, Round};
use boom::ledger::{self, Logged};
use boom::relationship::{DownstreamRole, Parties, Pattern, Relationship, Side};

use super::SoftKey;

/// The person who signs, the first owner.
const PERSON: &str = "ada";

/// The repositories, registered one by one after the person.
const REPOSITORIES: [&str; 15] = [
    "orchard",
    "harbor",
    "lantern",
    "meadow",
    "quarry",
    "thicket",
    "foundry",
    "granary",
    "causeway",
    "aqueduct",
    "belfry",
    "cooperage",
    "dovecote",
    "gatehouse",
    "kiln",
];

/// The words of the statements and the bodies.
const WORDS: [&str; 24] = [
    "apple", "basket", "cart", "door", "ladder", "field", "gate", "hedge", "island", "jar",
    "kettle", "lamp", "market", "needle", "oven", "path", "quilt", "river", "stone", "table",
    "wagon", "well", "wheel", "window",
];

/// The versions that one accept names, at most.
const ACCEPTED_AT_ONCE: usize = 12;

/// The claims that a narrative includes, at most.
const INCLUDES: usize = 23;

/// Numbers drawn from a fixed seed, so that each log is the same.
struct Draws(u64);

impl Draws {
    /// The next number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % bound as u64) as usize
    }

    fn word(&mut self) -> &'static str {
        WORDS[self.below(WORDS.len())]
    }

    /// A sentence of `words` words.
    fn sentence(&mut self, words: usize) -> String {
        let mut said = String::from("The");
        for _ in 0..words {
            said.push(' ');
            said.push_str(self.word());
        }
        said.push('.');
        said
    }
}

/// A claim of the log.
struct Made {
    kind: Kind,
    name: String,
    attach: Option<Attach>,
    /// How its two contexts relate, where it is a relationship.
    relationship: Option<Relationship>,
    /// Its accepted version.
    standing: Option<String>,
    /// Its version that waits on the person.
    waiting: Option<String>,
    /// Its newest version, whatever became of it.
    newest: String,
    /// What its newest version includes, where it is a narrative.
    includes: Vec<String>,
    /// The names of its notes that no version answers.
    open: Vec<String>,
}

impl Made {
    fn named(&self, version: &str) -> Named {
        Named {
            name: self.name.clone(),
            version: version.to_owned(),
        }
    }
}

/// The log as it grows, with the tables that its events make.
struct Making<'a> {
    key: &'a SoftKey,
    draws: Draws,
    tables: boom::db::Sqlite,
    events: Vec<Logged>,
    claims: Vec<Made>,
    /// The claims with a version that waits, the oldest first.
    waiting: Vec<usize>,
    /// The claim that the last entry noted, where the next answers it.
    noted: Option<usize>,
    /// The outline whose rows the count of an entry's cost passes over.
    outline: Option<String>,
    /// What the last entry cost the judge.
    cost: judged::Cost,
}

/// The log of `entries` entries, each act of the person signed with `key`.
pub fn log(entries: usize, key: &SoftKey) -> Vec<Logged> {
    making(entries, key).events
}

/// The log of [`log`] with the tables that its events make.
fn making(entries: usize, key: &SoftKey) -> Making<'_> {
    let mut making = Making {
        key,
        draws: Draws(29),
        tables: ledger::in_memory().unwrap(),
        events: Vec::with_capacity(entries),
        claims: Vec::new(),
        waiting: Vec::new(),
        noted: None,
        outline: None,
        cost: judged::Cost::default(),
    };
    for number in 1..=entries {
        making.entry(number);
    }
    making
}

impl Making<'_> {
    /// Makes the entry `number`. Where the act that its number asks for
    /// has nothing to act on, it is a proposal.
    fn entry(&mut self, number: usize) {
        if number == 1 {
            let key = self.key.public_key().to_openssh().unwrap();
            return self.signed(Act::Registered {
                person: PERSON.to_owned(),
                key,
                owner: true,
            });
        }
        if let Some(name) = REPOSITORIES.get(number - 2) {
            let remote = format!("https://example.com/{name}");
            return self.signed(Act::Repository {
                name: (*name).to_owned(),
                remote: boom::repository::remote_form(&remote).unwrap(),
                session: true,
            });
        }
        if let Some(claim) = self.noted.take() {
            return self.next_version(claim);
        }
        if matches!(number % 560, 17 | 18) {
            return self.proposal(Kind::Context);
        }
        if number % 560 == 20 && self.relationship() {
            return;
        }
        if number % 22 == 19 && !self.waiting.is_empty() {
            return self.accept();
        }
        if number % 600 == 130 && !self.waiting.is_empty() {
            return self.reject(number / 600);
        }
        if number % 1400 == 100 && !self.waiting.is_empty() {
            return self.note(number / 1400);
        }
        if number % 13 == 7 && !self.waiting.is_empty() {
            return self.withdraw();
        }
        let kind = match (number % 1000, number % 1250) {
            (30, _) => Kind::Narrative,
            (50, _) => Kind::Outline,
            (_, 60) => Kind::Assumption,
            _ => match self.draws.below(993) {
                0..438 => Kind::Decision,
                438..836 => Kind::Invariant,
                836..946 => Kind::Narrative,
                _ => Kind::Term,
            },
        };
        self.proposal(kind);
    }

    /// An agent's proposal of `kind`: of a new claim, or of a new version
    /// of one that the log holds, as often as in a working store.
    fn proposal(&mut self, kind: Kind) {
        let held: Vec<usize> = (0..self.claims.len())
            .filter(|at| self.claims[*at].kind == kind)
            .collect();
        let new = match kind {
            Kind::Decision => self.draws.below(100) < 38,
            Kind::Invariant => self.draws.below(100) < 40,
            Kind::Term => self.draws.below(100) < 45,
            Kind::Narrative => self.draws.below(100) < 16,
            Kind::Context => held.len() < 17,
            Kind::Outline => false,
            Kind::Assumption | Kind::Relationship => true,
        };
        if !new && !held.is_empty() {
            let claim = held[self.draws.below(held.len())];
            return self.next_version(claim);
        }
        let attach = self.attach(kind);
        self.claims.push(Made {
            kind,
            name: format!("{}-{}", kind.as_str(), held.len() + 1),
            attach,
            relationship: None,
            standing: None,
            waiting: None,
            newest: String::new(),
            includes: Vec::new(),
            open: Vec::new(),
        });
        self.next_version(self.claims.len() - 1);
    }

    /// An agent's proposal of a relationship of two contexts that no other
    /// joins, each accepted at its newest version; whether there are two.
    fn relationship(&mut self) -> bool {
        let contexts: Vec<&Made> = self
            .claims
            .iter()
            .filter(|claim| claim.kind == Kind::Context)
            .filter(|claim| claim.standing.as_ref() == Some(&claim.newest))
            .collect();
        let joined: Vec<Vec<&str>> = self
            .claims
            .iter()
            .filter_map(|claim| Some(claim.relationship.as_ref()?.pair()))
            .collect();
        let pair = contexts.windows(2).find(|pair| {
            let mut names = [pair[0].name.as_str(), pair[1].name.as_str()];
            names.sort_unstable();
            !joined.iter().any(|held| held[..] == names)
        });
        let Some([up, down]) = pair else {
            return false;
        };
        let bound: BTreeSet<String> = [up, down]
            .into_iter()
            .filter_map(|context| context.attach.as_ref())
            .flat_map(|attach| attach.repositories.iter().cloned())
            .collect();
        let relationship = Relationship {
            pattern: Pattern::Conformist,
            parties: Parties::Sides {
                upstream: Side {
                    context: format!("{}@{}", up.name, up.newest),
                    roles: Vec::new(),
                },
                downstream: Side {
                    context: format!("{}@{}", down.name, down.newest),
                    roles: vec![DownstreamRole::Conformist],
                },
            },
            terms: Vec::new(),
        };
        self.claims.push(Made {
            kind: Kind::Relationship,
            name: format!("relationship-{}", joined.len() + 1),
            attach: Some(Attach {
                repositories: bound.into_iter().collect(),
                contexts: Vec::new(),
            }),
            relationship: Some(relationship),
            standing: None,
            waiting: None,
            newest: String::new(),
            includes: Vec::new(),
            open: Vec::new(),
        });
        self.next_version(self.claims.len() - 1);
        true
    }

    /// What a new claim of `kind` binds, none for the whole system.
    fn attach(&mut self, kind: Kind) -> Option<Attach> {
        let contexts: Vec<String> = self
            .claims
            .iter()
            .filter(|claim| claim.kind == Kind::Context)
            .map(|claim| format!("{}@{}", claim.name, claim.newest))
            .collect();
        let drawn = self.draws.below(100);
        // Of each hundred: those of one repository, of two and of a
        // context.
        let (one, two, context) = match kind {
            Kind::Context | Kind::Outline | Kind::Relationship => return None,
            Kind::Term => (90, 0, 0),
            Kind::Narrative => (45, 0, 5),
            _ => (69, 15, 2),
        };
        let mut bound = Attach {
            repositories: Vec::new(),
            contexts: Vec::new(),
        };
        if drawn < one {
            bound.repositories = self.repositories(1);
        } else if drawn < one + two {
            bound.repositories = self.repositories(2);
        } else if drawn < one + two + context && !contexts.is_empty() {
            let at = self.draws.below(contexts.len());
            bound.contexts = vec![contexts[at].clone()];
        } else {
            return None;
        }
        Some(bound)
    }

    /// `count` repositories, sorted.
    fn repositories(&mut self, count: usize) -> Vec<String> {
        let mut drawn = BTreeSet::new();
        while drawn.len() < count {
            drawn.insert(REPOSITORIES[self.draws.below(REPOSITORIES.len())].to_owned());
        }
        drawn.into_iter().collect()
    }

    /// An agent's proposal of the next version of the claim at `at`, on
    /// its newest draft or its accepted version, which answers each open
    /// note of the claim.
    fn next_version(&mut self, at: usize) {
        let number = self.events.len() + 1;
        let (kind, name) = (self.claims[at].kind, self.claims[at].name.clone());
        let base = self.claims[at]
            .waiting
            .clone()
            .or_else(|| self.claims[at].standing.clone());
        let words = 8 + self.draws.below(12);
        let statement = format!("{} Entry {number} says so.", self.draws.sentence(words));
        let includes = match kind {
            Kind::Narrative => self.includes(),
            _ => Vec::new(),
        };
        // The paragraphs of a body, near the average of its kind.
        let paragraphs = match kind {
            Kind::Decision => 11 + self.draws.below(23),
            Kind::Invariant => 6 + self.draws.below(13),
            Kind::Narrative => 30 + self.draws.below(43),
            Kind::Term | Kind::Context | Kind::Outline | Kind::Assumption | Kind::Relationship => 0,
        };
        let body = (paragraphs > 0).then(|| {
            let text = self.body(number, paragraphs, &includes);
            Blob::of(text.as_bytes())
        });
        let fingerprint = body.as_ref().map(|blob| blob.fingerprint.clone());
        let mut proposal = if kind == Kind::Context {
            let count = 1 + self.draws.below(2);
            let globs: Vec<String> = self
                .repositories(count)
                .iter()
                .map(|repository| format!("{repository}:src/{name}/**"))
                .collect();
            let proposal = Proposal::context(&name, &statement, fingerprint, base, &globs);
            self.claims[at].attach = Some(Attach {
                repositories: boom::context::repositories(&proposal.paths),
                contexts: Vec::new(),
            });
            proposal
        } else {
            Proposal::new(kind, &name, &statement, Vec::new(), fingerprint, base, None)
        };
        self.claims[at].includes.clone_from(&includes);
        proposal.includes = includes;
        proposal.relationship = self.claims[at].relationship.clone();
        if kind == Kind::Outline {
            proposal.view = Some(BOOK.to_owned());
            proposal.narratives = self
                .claims
                .iter()
                .filter(|claim| claim.kind == Kind::Narrative)
                .map(|claim| format!("{}@{}", claim.name, claim.newest))
                .collect();
        }
        for note in std::mem::take(&mut self.claims[at].open) {
            let words = self.draws.sentence(6);
            proposal.answers.push(Answer { note, words });
        }
        let attach = self.claims[at].attach.clone();
        // A term's version names the repository that it binds.
        let repository = attach
            .as_ref()
            .filter(|_| kind == Kind::Term)
            .and_then(|attach| attach.repositories.first());
        let binding = repository.map(|name| Binding::Repository(name.clone()));
        proposal.version = proposal.fingerprint(binding.as_ref());
        let version = proposal.version.clone();
        let act = Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach,
            correlation: None,
        };
        let blobs: Vec<Blob> = body.into_iter().collect();
        self.append(agent(), act, &blobs);
        self.waiting.retain(|waiting| *waiting != at);
        self.waiting.push(at);
        self.claims[at].newest.clone_from(&version);
        self.claims[at].waiting = Some(version);
    }

    /// Claims for a narrative to include, each one time at its newest
    /// version.
    fn includes(&mut self) -> Vec<String> {
        let held: Vec<usize> = (0..self.claims.len())
            .filter(|at| {
                matches!(
                    self.claims[*at].kind,
                    Kind::Decision | Kind::Invariant | Kind::Term | Kind::Assumption
                )
            })
            .collect();
        let mut drawn = BTreeSet::new();
        while drawn.len() < INCLUDES.min(held.len()) {
            drawn.insert(held[self.draws.below(held.len())]);
        }
        drawn
            .into_iter()
            .map(|at| format!("{}@{}", self.claims[at].name, self.claims[at].newest))
            .collect()
    }

    /// A body of `paragraphs` paragraphs, which name `included`, one in
    /// each second paragraph.
    fn body(&mut self, number: usize, paragraphs: usize, included: &[String]) -> String {
        let mut text = format!("# Part {number}\n");
        let mut names = included
            .iter()
            .filter_map(|target| target.split_once('@'))
            .map(|(name, _)| name);
        for at in 1..paragraphs {
            let words = 24 + self.draws.below(14);
            let said = self.draws.sentence(words);
            let mark = match at % 10 {
                0 => {
                    text.push_str(&format!("\n## The {} part\n", self.draws.word()));
                    continue;
                }
                6..=8 => "- ",
                _ => "",
            };
            let named = match at % 2 {
                1 => names.next(),
                _ => None,
            };
            let cited = named.map_or(String::new(), |name| format!(" See `{name}`."));
            text.push_str(&format!("\n{mark}{said}{cited}\n"));
        }
        text
    }

    /// Whether the accept of the waiting version of the claim at `amended`
    /// takes out of force a version that the waiting narrative at
    /// `narrative` includes, so that no one accept takes the two.
    fn takes_an_include(&self, amended: usize, narrative: usize) -> bool {
        let claim = &self.claims[amended];
        claim.standing.as_ref().is_some_and(|standing| {
            let target = format!("{}@{standing}", claim.name);
            self.claims[narrative].includes.contains(&target)
        })
    }

    /// The person's accept of the versions that have waited longest. Of a
    /// narrative and a newer version of a claim that it includes, the one
    /// that has waited longer goes, and the other waits for the next accept.
    fn accept(&mut self) {
        let mut accepted: Vec<usize> = Vec::new();
        for &at in &self.waiting {
            if accepted.len() == ACCEPTED_AT_ONCE {
                break;
            }
            let apart = accepted
                .iter()
                .any(|&with| self.takes_an_include(at, with) || self.takes_an_include(with, at));
            if !apart {
                accepted.push(at);
            }
        }
        self.waiting.retain(|at| !accepted.contains(at));
        let mut versions = Vec::new();
        for at in accepted {
            let claim = &mut self.claims[at];
            let version = claim.waiting.take().unwrap();
            versions.push(claim.named(&version));
            claim.standing = Some(version);
        }
        self.signed(Act::Accepted { versions });
    }

    /// The newest version that waits, taken from those that do.
    fn newest_waiting(&mut self) -> (usize, Named) {
        let at = self.waiting.pop().unwrap();
        let version = self.claims[at].waiting.take().unwrap();
        (at, self.claims[at].named(&version))
    }

    /// The person's reject of the newest version that waits: in turn a
    /// reject alone, a send back and a drop.
    fn reject(&mut self, turn: usize) {
        let (at, version) = self.newest_waiting();
        let round = match turn % 3 {
            0 => None,
            1 => Some(Round::SendBack {
                notes: self.claims[at].open.clone(),
            }),
            _ => Some(Round::Drop),
        };
        let reason = self.draws.sentence(5);
        self.signed(Act::Rejected {
            versions: vec![version],
            reason,
            round,
        });
    }

    /// The withdrawal of the newest version that waits.
    fn withdraw(&mut self) {
        let (_, version) = self.newest_waiting();
        let reason = self.draws.sentence(5);
        let act = Act::Withdrawn {
            versions: vec![version],
            reason,
        };
        self.append(agent(), act, &[]);
    }

    /// The person's note on the statement of the newest version that
    /// waits. The next entry answers each second one, and the claim's next
    /// version each other.
    fn note(&mut self, turn: usize) {
        use boom::db::Db as _;
        let at = *self.waiting.last().unwrap();
        let name = self.claims[at].name.clone();
        let version = self.claims[at].waiting.clone().unwrap();
        let fingerprint = self
            .tables
            .row(
                "SELECT fingerprint FROM page_paragraphs \
                 WHERE claim = ? AND version = ? AND number = 0",
                &[
                    boom::db::SqlValue::Text(name.clone()),
                    boom::db::SqlValue::Text(version.clone()),
                ],
            )
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap();
        let words = self.draws.sentence(9);
        let note = boom::narrative::note_name(&name, &version, 0, &words, PERSON, None);
        self.claims[at].open.push(note);
        self.noted = turn.is_multiple_of(2).then_some(at);
        let act = Act::Noted {
            name,
            version,
            paragraph: 0,
            fingerprint,
            words,
            selected: None,
        };
        self.append(Actor::Person(PERSON.to_owned()), act, &[]);
    }

    /// Adds the person's act `act`, signed, which names the log's last
    /// event, the tree's head there and the person's last signed act.
    fn signed(&mut self, act: Act) {
        let last = self.events.len() as u64;
        let read = Read {
            read_up_to: ReadUpTo {
                number: last,
                head: boom::store::head_at(&self.tables, last).unwrap().unwrap(),
            },
            signers_last_act: boom::store::last_signed(&self.tables, PERSON).unwrap(),
        };
        let signed = self.written(Actor::Person(PERSON.to_owned()), Some(read), act);
        let signature = self.key.sign(boom::sign::NAMESPACE, signed.as_bytes());
        self.commit(&Event::of(&signed, Some(&signature), &[]));
    }

    /// Adds the act `act` of `actor`, unsigned, which carries `blobs`.
    fn append(&mut self, actor: Actor, act: Act, blobs: &[Blob]) {
        let signed = self.written(actor, None, act);
        self.commit(&Event::of(&signed, None, blobs));
    }

    /// The signed part of the next entry.
    fn written(&self, actor: Actor, read: Option<Read>, act: Act) -> String {
        Entry {
            at: 1_763_424_000 + 60 * self.events.len() as u64,
            rules: boom::judge::RULES,
            read,
            actor,
            act,
        }
        .signed_part()
    }

    /// Adds `event` to the log and folds it onto the tables. An entry that
    /// does not count is a fault of this generator, and ends it.
    fn commit(&mut self, event: &Event) {
        let last = self.events.len() as u64;
        let logged = Logged {
            number: last + 1,
            parent: last,
            name: event.name.clone(),
            client: "made-up".to_owned(),
            session: "made-up-1".to_owned(),
            args: event.args(),
        };
        let counting = judged::Counting::new(&self.tables, self.outline.as_deref());
        let writes = ledger::materialize(&logged, &counting).unwrap();
        let before = self.tables.total_changes();
        for write in &writes {
            let run = || boom::db::run(&self.tables, std::slice::from_ref(write));
            counting.stepped(&write.sql, run).unwrap();
        }
        self.cost = counting.cost(logged.number, self.tables.total_changes() - before);
        let (counted, why): (bool, Option<String>) = self
            .tables
            .query_row(
                "SELECT counted, reason FROM judgments WHERE seq = ?1",
                [logged.number],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert!(counted, "the entry {}: {why:?}", logged.number);
        self.events.push(logged);
    }
}

/// The agent that proposes and withdraws.
fn agent() -> Actor {
    Actor::Agent {
        provenance: "a made-up run".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(entries: usize) -> Vec<Logged> {
        log(entries, &SoftKey { secret: [1; 32] })
    }

    /// Each entry of a log counts, and the log comes to each kind of claim,
    /// each act and each table of the book's pages.
    #[test]
    fn a_made_up_log_counts() {
        let events = made(500);
        assert_eq!(events.len(), 500);
        let tables = ledger::replay(&events).unwrap();
        let count = |sql: &str| -> u64 { tables.query_row(sql, [], |row| row.get(0)).unwrap() };
        assert_eq!(
            count("SELECT count(*) FROM judgments WHERE counted = 1"),
            500
        );
        for kind in [
            "invariant",
            "decision",
            "assumption",
            "term",
            "narrative",
            "context",
            "outline",
            "relationship",
        ] {
            let sql = format!("SELECT count(*) FROM claims WHERE kind = '{kind}'");
            assert!(count(&sql) > 0, "no {kind}");
        }
        let acts: BTreeSet<String> = events
            .iter()
            .map(|event| {
                let entry = Entry::parse(&Event::signed_of(&event.args)).unwrap();
                entry.act.name().to_owned()
            })
            .collect();
        for act in [
            "registered",
            "repository",
            "proposed",
            "accepted",
            "rejected",
            "withdrawn",
            "noted",
        ] {
            assert!(acts.contains(act), "no act {act}: {acts:?}");
        }
        let answered = "SELECT count(*) FROM page_notes WHERE open = 0";
        assert!(count(answered) > 0, "no answer");
        for table in super::super::PAGES {
            let sql = format!("SELECT count(*) FROM {table}");
            assert!(count(&sql) > 0, "no row of {table}");
        }
    }

    #[test]
    fn the_same_log_twice() {
        let written = || serde_json::to_string(&made(200)).unwrap();
        assert_eq!(written(), written());
    }
}
