//! What one entry costs boom's judge, counted: how often its materializer
//! reads the tables, the rows that it is handed, the rows that it writes
//! and the steps that SQLite takes for each statement, which a scan that
//! gives few rows shows in. One entry of each kind is folded onto a made-up log, on claims,
//! persons and intents that the log knows nothing of, so what they cost on
//! a log of another length is the same, or it grows with the log.

use std::cell::{Cell, RefCell};

use boom::claim::{Answer, Binding, Kind, Proposal, Supersedes, Supersession, BOOK};
use boom::db::{Db, Row, SqlValue, Sqlite};
use boom::entry::{
    self, Act, Actor, Attach, Blob, Change, ChangeFile, Event, File, Form, Imported, IntentAnswer,
    Named, Round,
};
use boom::relationship::{Crossing, Parties, Pattern, Relationship};
use boom::Failure;
use rusqlite::StatementStatus;

use super::{agent, Making, PERSON};
use crate::SoftKey;

/// The repository that the entries set and bind.
const REPOSITORY: &str = "probe-shop";

/// The statements of the tree, whose rows the length of the log gives.
const OF_THE_TREE: [&str; 3] = ["INTO tree ", "INTO tree_edge", "FROM tree_edge"];

/// What one entry cost.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cost {
    /// How often the judge read the tables.
    pub reads: usize,
    /// The rows that the reads gave, but those of the tree's edge and those
    /// that name the log's outline, which only an entry of it reads.
    pub rows: usize,
    /// The rows of the tree's edge, one for each perfect subtree.
    pub edge: usize,
    /// The rows that its statements wrote, but those of the tree.
    pub written: u64,
    /// The steps of SQLite's machine for each read and each write, in their
    /// order, each with its SQL, but those of the tree and of a read that
    /// names the log's outline.
    pub steps: Vec<(String, i32)>,
}

impl Cost {
    /// The steps of all its statements.
    pub fn stepped(&self) -> i32 {
        self.steps.iter().map(|(_, steps)| steps).sum()
    }
}

/// The tables, read through a count of what each read gives.
pub(super) struct Counting<'a> {
    tables: &'a Sqlite,
    outline: Option<&'a str>,
    reads: Cell<usize>,
    rows: Cell<usize>,
    edge: Cell<usize>,
    steps: RefCell<Vec<(String, i32)>>,
}

impl<'a> Counting<'a> {
    /// Reads `tables`, and passes over the rows that name `outline`.
    pub(super) fn new(tables: &'a Sqlite, outline: Option<&'a str>) -> Counting<'a> {
        Counting {
            tables,
            outline,
            reads: Cell::new(0),
            rows: Cell::new(0),
            edge: Cell::new(0),
            steps: RefCell::default(),
        }
    }

    /// What the entry `number` cost, whose statements changed `changed`
    /// rows. Those of the tree are its own row, the rows of the edge that
    /// it joins and the one that they make.
    pub(super) fn cost(&self, number: u64, changed: u64) -> Cost {
        let edge = self.edge.get();
        let joined = edge as u64 + 1 - u64::from(number.count_ones());
        Cost {
            reads: self.reads.get(),
            rows: self.rows.get(),
            edge,
            written: changed - (joined + 2),
            steps: self.steps.take(),
        }
    }

    /// Does `work`, which runs `sql` one time on the tables, and keeps the
    /// steps that SQLite took for it.
    pub(super) fn stepped<T>(
        &self,
        sql: &str,
        work: impl FnOnce() -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let steps = || {
            let statement = self.tables.prepare_cached(sql).map_err(boom::db::sqlite)?;
            Ok::<_, Failure>(statement.reset_status(StatementStatus::VmStep))
        };
        steps()?;
        let done = work()?;
        let taken = steps()?;
        if !OF_THE_TREE.iter().any(|table| sql.contains(table)) {
            self.steps.borrow_mut().push((sql.to_owned(), taken));
        }
        Ok(done)
    }
}

impl Db for Counting<'_> {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let rows = self.stepped(sql, || self.tables.rows(sql, binds))?;
        let named = |name| {
            let mut values = rows.iter().flat_map(|row| &row.0);
            values.any(|value| value.as_str() == Some(name))
        };
        if self.outline.is_some_and(named) {
            self.steps.borrow_mut().pop();
        }
        self.reads.set(self.reads.get() + 1);
        if sql.contains("FROM tree_edge") {
            self.edge.set(self.edge.get() + rows.len());
        } else {
            let of_the_outline = |row: &&Row| {
                self.outline
                    .is_some_and(|name| row.0.iter().any(|value| value.as_str() == Some(name)))
            };
            let others = rows.len() - rows.iter().filter(of_the_outline).count();
            self.rows.set(self.rows.get() + others);
        }
        Ok(rows)
    }
}

/// What one entry of each kind costs on a log of `entries` entries, each
/// kind in words.
pub fn costs(entries: usize, key: &SoftKey) -> Vec<(&'static str, Cost)> {
    let mut probe = Probe {
        making: super::making(entries, key),
        counted: Vec::new(),
    };
    probe.behind();
    probe.persons();
    let contexts = probe.contexts();
    let held = probe.claims(&contexts);
    probe.narrative(&held);
    probe.decision();
    let successor = probe.supersession(&held.invariant);
    probe.context(&contexts[0]);
    probe.intents();
    probe.lineage(&successor);
    probe.outline();
    probe.counted
}

/// The entries that are counted, as they are added to the log.
struct Probe<'a> {
    making: Making<'a>,
    counted: Vec<(&'static str, Cost)>,
}

/// Versions of claims that the entries propose, each `<name>@<version>`.
struct Held {
    invariant: String,
    decision: String,
    assumption: String,
    term: String,
}

/// The version `stored`, `<name>@<version>`.
fn named(stored: &str) -> Named {
    let (name, version) = stored.split_once('@').unwrap();
    Named {
        name: name.to_owned(),
        version: version.to_owned(),
    }
}

/// The version alone of `stored`, `<name>@<version>`.
fn version(stored: &str) -> Option<String> {
    Some(named(stored).version)
}

/// What a version of [`REPOSITORY`] binds.
fn of_the_repository() -> Option<Attach> {
    Some(Attach {
        repositories: vec![REPOSITORY.to_owned()],
        contexts: Vec::new(),
    })
}

/// A version of `kind` `name` that says `statement`, on `base`.
fn proposal(kind: Kind, name: &str, statement: &str, base: Option<String>) -> Proposal {
    Proposal::new(kind, name, statement, Vec::new(), None, base, None)
}

impl Probe<'_> {
    /// Keeps what the last entry cost, as `kind`.
    fn count(&mut self, kind: &'static str) {
        self.counted.push((kind, self.making.cost.clone()));
    }

    /// The person's signed act `act`.
    fn signed(&mut self, kind: &'static str, act: Act) {
        self.making.signed(act);
        self.count(kind);
    }

    /// An agent's proposal of `proposal`, which binds `attach`, with the
    /// text `body` for its body; its `<name>@<version>`.
    fn proposed(
        &mut self,
        kind: &'static str,
        mut proposal: Proposal,
        attach: Option<Attach>,
        body: Option<String>,
    ) -> String {
        let blobs: Vec<Blob> = body.iter().map(|text| Blob::of(text.as_bytes())).collect();
        proposal.body = blobs.first().map(|blob| blob.fingerprint.clone());
        // A term's version names the repository that it binds.
        let binding = attach
            .as_ref()
            .filter(|_| proposal.kind == Kind::Term)
            .and_then(|attach| attach.repositories.first())
            .map(|name| Binding::Repository(name.clone()));
        proposal.version = proposal.fingerprint(binding.as_ref());
        let stored = format!("{}@{}", proposal.name, proposal.version);
        let act = Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach,
            correlation: None,
        };
        self.making.append(agent(), act, &blobs);
        self.count(kind);
        stored
    }

    /// The person's accept of `versions`.
    fn accepted(&mut self, kind: &'static str, versions: &[&str]) {
        let versions = versions.iter().map(|stored| named(stored)).collect();
        self.signed(kind, Act::Accepted { versions });
    }

    /// The person's note on the paragraph `paragraph` of `stored`; its name.
    fn noted(&mut self, kind: &'static str, stored: &str, paragraph: u64) -> String {
        let Named { name, version } = named(stored);
        let fingerprint = self
            .making
            .tables
            .row(
                "SELECT fingerprint FROM page_paragraphs \
                 WHERE claim = ? AND version = ? AND number = ?",
                &[
                    SqlValue::Text(name.clone()),
                    SqlValue::Text(version.clone()),
                    SqlValue::Integer(i64::try_from(paragraph).unwrap()),
                ],
            )
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap();
        let words = "Say what a basket is.".to_owned();
        let note = boom::narrative::note_name(&name, &version, paragraph, &words, PERSON, None);
        let act = Act::Noted {
            name,
            version,
            paragraph,
            fingerprint,
            words,
            selected: None,
        };
        self.making
            .append(Actor::Person(PERSON.to_owned()), act, &[]);
        self.count(kind);
        note
    }

    /// The act hash of the log's last entry.
    fn last(&self) -> String {
        let event = self.making.events.last().unwrap();
        entry::act_hash(&Event::signed_of(&event.args))
    }

    /// A claim that waits on the person, whose name sorts behind the name of
    /// each claim that the entries add. SQLite takes one step more for a seek
    /// that ends at a greater key than for one that ends with the index, and
    /// whether a claim of the log that waits sorts behind them turns on the
    /// log's length. Its cost is not kept.
    fn behind(&mut self) {
        let behind = proposal(Kind::Invariant, "zebra", "A zebra waits behind.", None);
        self.proposed("a claim behind the others", behind, None, None);
        self.counted.clear();
    }

    /// A person, their second key, the removal of their first, and a
    /// repository.
    fn persons(&mut self) {
        let person = "probe-bea".to_owned();
        let [first, second] =
            [[2; 32], [3; 32]].map(|secret| SoftKey { secret }.public_key().to_openssh().unwrap());
        self.signed(
            "a person registered",
            Act::Registered {
                person: person.clone(),
                key: first.clone(),
                owner: false,
            },
        );
        self.signed(
            "a key added",
            Act::KeyAdded {
                person: person.clone(),
                key: second,
            },
        );
        self.signed("a key removed", Act::KeyRemoved { person, key: first });
        self.signed(
            "a repository set",
            Act::Repository {
                name: REPOSITORY.to_owned(),
                remote: boom::repository::remote_form("https://example.com/probe-shop").unwrap(),
                session: true,
            },
        );
    }

    /// A version of the context `name` of `globs`.
    fn proposed_context(
        &mut self,
        kind: &'static str,
        name: &str,
        base: Option<String>,
        globs: &[&str],
    ) -> String {
        let globs: Vec<String> = globs.iter().map(|glob| (*glob).to_owned()).collect();
        let proposal = Proposal::context(name, "It answers for its files.", None, base, &globs);
        let attach = Attach {
            repositories: boom::context::repositories(&proposal.paths),
            contexts: Vec::new(),
        };
        self.proposed(kind, proposal, Some(attach), None)
    }

    /// Two accepted contexts.
    fn contexts(&mut self) -> [String; 2] {
        let first = self.proposed_context(
            "a context",
            "probe-baskets",
            None,
            &["probe-shop:src/baskets/**"],
        );
        let second = self.proposed_context(
            "a second context",
            "probe-tills",
            None,
            &["probe-shop:src/tills/**"],
        );
        self.accepted("an accept of two contexts", &[&first, &second]);
        [first, second]
    }

    /// A claim of each kind but a narrative and an outline, each accepted
    /// but those that the narrative includes, which wait for it.
    fn claims(&mut self, contexts: &[String; 2]) -> Held {
        let term = proposal(Kind::Term, "probe-basket", "What a buyer holds.", None);
        let term = self.proposed("a term", term, of_the_repository(), None);
        let invariant = proposal(
            Kind::Invariant,
            "probe-invariant",
            "A basket names its buyer.",
            None,
        );
        let bound = Attach {
            repositories: Vec::new(),
            contexts: vec![contexts[0].clone()],
        };
        let body = self.making.body(1, 9, &[]);
        let invariant = self.proposed(
            "an invariant of a context",
            invariant,
            Some(bound),
            Some(body),
        );
        let mut decision = proposal(
            Kind::Decision,
            "probe-decision",
            "A basket is kept a day.",
            None,
        );
        decision.source = vec![invariant.clone(), term.clone()];
        decision.changes = vec![invariant.clone()];
        let body = self.making.body(2, 21, &[]);
        let decision = self.proposed(
            "a decision that cites two claims",
            decision,
            of_the_repository(),
            Some(body),
        );
        let assumption = proposal(
            Kind::Assumption,
            "probe-assumption",
            "A buyer holds one basket.",
            None,
        );
        let assumption = self.proposed("an assumption", assumption, None, None);
        let mut relationship = proposal(
            Kind::Relationship,
            "probe-relationship",
            "Baskets and tills plan together.",
            None,
        );
        relationship.relationship = Some(Relationship {
            pattern: Pattern::Partnership,
            parties: Parties::Equals(contexts.to_vec()),
            terms: vec![Crossing {
                term: term.clone(),
                context: contexts[0].clone(),
            }],
        });
        let relationship = self.proposed("a relationship", relationship, of_the_repository(), None);
        self.accepted("an accept of a relationship", &[&relationship]);
        Held {
            invariant,
            decision,
            assumption,
            term,
        }
    }

    /// A version of the narrative of [`Probe::narrative`], which includes
    /// `includes` and gives `answers`.
    fn proposed_narrative(
        &mut self,
        kind: &'static str,
        base: Option<String>,
        includes: &[String],
        answers: Vec<Answer>,
    ) -> String {
        let statement = format!("Baskets, version {} of them", self.counted.len());
        let mut narrative = proposal(Kind::Narrative, "probe-narrative", &statement, base);
        narrative.includes = includes.to_vec();
        narrative.answers = answers;
        let body = self.making.body(3, 40, includes);
        self.proposed(kind, narrative, of_the_repository(), Some(body))
    }

    /// The person's reject of `stored`.
    fn rejected(&mut self, kind: &'static str, stored: &str, round: Option<Round>) {
        self.signed(
            kind,
            Act::Rejected {
                versions: vec![named(stored)],
                reason: "Too long.".to_owned(),
                round,
            },
        );
    }

    /// A narrative accepted with the claims that it includes, then drafts
    /// of it with a note, a send back, an answer, a withdrawal and a send.
    fn narrative(&mut self, held: &Held) {
        let includes = [
            held.invariant.clone(),
            held.decision.clone(),
            held.assumption.clone(),
            held.term.clone(),
        ];
        let first = self.proposed_narrative(
            "a narrative that includes four claims",
            None,
            &includes,
            Vec::new(),
        );
        self.accepted(
            "an accept of a narrative and its four claims",
            &[
                &first,
                &held.invariant,
                &held.decision,
                &held.assumption,
                &held.term,
            ],
        );
        let draft = self.proposed_narrative(
            "a draft of an accepted narrative",
            version(&first),
            &includes,
            Vec::new(),
        );
        let note = self.noted("a note on a paragraph of a draft", &draft, 1);
        self.rejected(
            "a send back that names a note",
            &draft,
            Some(Round::SendBack {
                notes: vec![note.clone()],
            }),
        );
        let answer = Answer {
            note,
            words: "The basket is said.".to_owned(),
        };
        let answering = self.proposed_narrative(
            "a draft that answers a note",
            version(&first),
            &includes,
            vec![answer],
        );
        self.making.append(
            agent(),
            Act::Withdrawn {
                versions: vec![named(&answering)],
                reason: "Said twice.".to_owned(),
            },
            &[],
        );
        self.count("a withdrawal");
        let note = self.noted("a note on an accepted narrative", &first, 0);
        self.making.append(
            Actor::Person(PERSON.to_owned()),
            Act::Sent { notes: vec![note] },
            &[],
        );
        self.count("a send");
    }

    /// Two decisions, one dropped and one rejected, and one that an import
    /// brings.
    fn decision(&mut self) {
        let dropped = proposal(Kind::Decision, "probe-dropped", "A basket is red.", None);
        let dropped = self.proposed(
            "a decision of the whole system",
            dropped,
            None,
            Some("A basket is red, since it is seen.\n".to_owned()),
        );
        self.rejected("a drop", &dropped, Some(Round::Drop));
        let rejected = proposal(Kind::Decision, "probe-rejected", "A basket is blue.", None);
        let rejected = self.proposed(
            "a decision",
            rejected,
            of_the_repository(),
            Some("A basket is blue, since it is seen.\n".to_owned()),
        );
        self.rejected("a reject", &rejected, None);
        let mut imported = proposal(Kind::Decision, "probe-imported", "A till is grey.", None);
        let body = Blob::of(b"A till is grey, since it is seen.\n");
        imported.body = Some(body.fingerprint.clone());
        imported.version = imported.fingerprint(None);
        let act = Act::Proposed {
            claim: Box::new(imported),
            imported: Some(Box::new(Imported {
                repository: REPOSITORY.to_owned(),
                from: "0001-a-till-is-grey.md".to_owned(),
                form: Form::Madr,
                legacy: Some("0001".to_owned()),
                status: Some("accepted".to_owned()),
                date: None,
                deciders: Vec::new(),
                section: None,
                drafted: false,
            })),
            attach: of_the_repository(),
            correlation: None,
        };
        self.making.append(agent(), act, &[body]);
        self.count("a decision that an import brings");
    }

    /// An invariant that supersedes the accepted `target`, accepted.
    fn supersession(&mut self, target: &str) -> String {
        let mut successor = proposal(
            Kind::Invariant,
            "probe-successor",
            "A basket names its holder.",
            None,
        );
        successor.supersedes = Some(Supersedes::List(vec![Supersession {
            claim: target.to_owned(),
            reason: Some("A holder need not buy.".to_owned()),
        }]));
        let successor = self.proposed(
            "an invariant that supersedes",
            successor,
            of_the_repository(),
            None,
        );
        self.accepted("an accept that supersedes", &[&successor]);
        successor
    }

    /// The next version of the context `held`, with a repository more.
    fn context(&mut self, held: &str) {
        let next = self.proposed_context(
            "a draft of an accepted context",
            &named(held).name,
            version(held),
            &["orchard:src/baskets/**", "probe-shop:src/baskets/**"],
        );
        self.accepted("an accept that moves a context", &[&next]);
    }

    /// An intent through each of its states, and a claim that names it.
    fn intents(&mut self) {
        let intent = boom::intent::version("probe-intent", None, "Baskets at the till", None, None);
        let Named { name, version } = Named {
            name: intent.name.clone(),
            version: intent.version.clone(),
        };
        let act = Act::IntentProposed {
            intent: Box::new(intent),
        };
        self.making.append(agent(), act, &[]);
        self.count("an intent");
        self.signed(
            "an accept of an intent",
            Act::IntentAnswered {
                name: name.clone(),
                version: version.clone(),
                answer: IntentAnswer::Accept,
                starts: None,
                into: Vec::new(),
            },
        );
        let mut claim = proposal(
            Kind::Invariant,
            "probe-intended",
            "A till takes a basket.",
            None,
        );
        claim.intents = vec![format!("{name}@{version}")];
        self.proposed(
            "an invariant that names an intent",
            claim,
            of_the_repository(),
            None,
        );
        self.signed(
            "an intent marked done",
            Act::IntentMarkedDone {
                name: name.clone(),
                version: version.clone(),
            },
        );
        self.signed(
            "an intent reopened",
            Act::IntentReopened {
                name: name.clone(),
                version: version.clone(),
            },
        );
        self.signed("an intent canceled", Act::IntentCanceled { name, version });
    }

    /// The approval of a plan that covers the accepted `covered`, a change
    /// record of it, and its landing, another tool's entry.
    fn lineage(&mut self, covered: &str) {
        let Named { name, version } = named(covered);
        let proposed = self
            .making
            .events
            .iter()
            .rev()
            .map(|event| Event::signed_of(&event.args))
            .find(|signed| {
                let entry = entry::Entry::parse(signed).unwrap();
                matches!(&entry.act, Act::Proposed { claim, .. }
                    if claim.name == name && claim.version == version)
            })
            .unwrap();
        self.signed(
            "an approval of a plan",
            Act::Approved {
                plan: boom::sha256_hex(b"a made-up plan"),
                links: vec![entry::act_hash(&proposed)],
                outputs: Vec::new(),
                covers: vec![covered.to_owned()],
            },
        );
        let file = File::of(b"a made-up proposal");
        let mut change = Change {
            repository: REPOSITORY.to_owned(),
            name: "probe-change".to_owned(),
            version: String::new(),
            base: None,
            approval: self.last(),
            unit: "baskets".to_owned(),
            bolt: "first".to_owned(),
            covers: vec![covered.to_owned()],
            files: vec![ChangeFile {
                path: "proposal.md".to_owned(),
                sha256: file.fingerprint.clone(),
            }],
        };
        change.version = change.fingerprint();
        let act = Act::Recorded {
            change: Box::new(change),
            origin: None,
        };
        let signed = self.making.written(agent(), None, act);
        self.making
            .commit(&Event::of(&signed, None, &[]).listing(&[file]));
        self.count("a change record");
        let act = Act::Other {
            act: "sluice.landed".to_owned(),
            links: vec![self.last()],
            content: "{}".to_owned(),
        };
        self.making.append(agent(), act, &[]);
        self.count("another tool's entry");
    }

    /// Two versions of the log's outline, which hold narratives of these
    /// entries alone. The first takes the place of a version that holds
    /// each narrative of the log, so its cost is what that version names,
    /// and is not kept.
    fn outline(&mut self) {
        let outline = self
            .making
            .claims
            .iter()
            .find(|claim| claim.kind == Kind::Outline)
            .expect("the log holds an outline");
        let base = outline.waiting.clone().or_else(|| outline.standing.clone());
        let name = outline.name.clone();
        let answers: Vec<Answer> = outline
            .open
            .iter()
            .map(|note| Answer {
                note: note.clone(),
                words: "It is said.".to_owned(),
            })
            .collect();
        let other = proposal(Kind::Narrative, "probe-second", "Tills", None);
        let other = self.proposed(
            "a narrative that includes nothing",
            other,
            of_the_repository(),
            Some("A till counts.\n".to_owned()),
        );
        let narrative = self
            .making
            .tables
            .row(
                "SELECT version FROM book WHERE name = 'probe-narrative'",
                &[],
            )
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap();
        let narrative = format!("probe-narrative@{narrative}");
        self.making.outline = Some(name.clone());
        let kept = self.counted.len();
        let mut outline = proposal(Kind::Outline, &name, "The made-up book", base);
        outline.view = Some(BOOK.to_owned());
        outline.narratives = vec![narrative.clone(), other.clone()];
        outline.answers = answers;
        let first = self.proposed("the first version", outline, None, None);
        self.accepted("the accept of the first version", &[&first]);
        self.counted.truncate(kept);
        let mut outline = proposal(
            Kind::Outline,
            &name,
            "The made-up book again",
            version(&first),
        );
        outline.view = Some(BOOK.to_owned());
        outline.narratives = vec![other, narrative];
        let second = self.proposed("a version of the outline", outline, None, None);
        self.accepted("an accept of the outline", &[&second]);
    }
}
