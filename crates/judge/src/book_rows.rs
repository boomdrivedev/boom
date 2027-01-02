//! The pages of the design book as rows, for a reader that runs no judge:
//! the statements that one counted entry gives for the levels, the claims
//! of each level, and the paragraphs, the included claims, the notes, the
//! relationship and the tiers of each version of every claim, so that a
//! page opens with SQL alone
//! (a-stores-materializers-write-what-a-view-reads). The rows are what
//! `view::levels_of` and `page::page` compute from the other tables, which
//! boom's commands and `boom page` do.
//!
//! An entry writes only the rows that it changes. The tables are read as
//! they were before the entry, and `state` holds each claim that the entry
//! names as it is after.

use std::collections::{BTreeMap, BTreeSet};

use crate::binds;
use crate::claim::{Kind, Proposal};
use crate::db::{Db, SqlValue, Writes};
use crate::entry::{Act, Entry};
use crate::judge::{self, Claim, State};
use crate::notes::Shown;
use crate::page::{self, Tiers};
use crate::tables::{self, Before, Written};
use crate::tier::Tier;
use crate::view::{self, ClaimLevel};
use crate::Failure;

/// The most rows that one statement writes: a host charges for each
/// statement, and SQLite's oldest limit is 999 binds, which a hundred rows
/// of six columns keep to.
const ROWS: usize = 100;

/// The columns of `levels`.
const LEVELS: &str = "levels (level, repository, context, context_version)";

/// The columns of `level_claims`.
const LEVEL_CLAIMS: &str = "level_claims (level, claim, version)";

/// Writes the row of the whole system, for the log's first event.
pub(crate) fn write_system(writes: &mut Writes) {
    insert(
        writes,
        "INSERT OR IGNORE",
        LEVELS,
        &[level_row(&ClaimLevel::System, None)],
    );
}

/// Writes the rows that the counted `entry` changes. `before` is each
/// claim that it names as it was, `first` each repository that no entry
/// before it names, and `written` the version that it proposes, where it
/// proposes one.
pub(crate) fn write(
    db: &dyn Db,
    writes: &mut Writes,
    before: &Before,
    state: &State,
    entry: &Entry,
    first: &[&String],
    written: Option<&Written>,
) -> Result<(), Failure> {
    write_repositories(writes, first);
    let mut contexts = Contexts::new(db, state);
    if let (Act::Proposed { claim, attach, .. }, Some(written)) = (&entry.act, written) {
        write_paragraphs(writes, claim, written);
        write_includes(writes, claim, written);
        write_relationship(writes, claim);
        if view::LEVEL_KINDS.contains(&claim.kind) {
            let rows: Vec<Vec<SqlValue>> = contexts
                .bound(
                    judge::repositories(attach.as_ref()),
                    judge::contexts(attach.as_ref()),
                )?
                .iter()
                .map(|level| binds![level, &claim.name, &claim.version].to_vec())
                .collect();
            insert(writes, "INSERT OR IGNORE", LEVEL_CLAIMS, &rows);
        }
    }
    write_contexts(writes, &mut contexts, &entry.act)?;
    write_tiers(writes, before, state);
    write_notes(writes, before, state);
    Ok(())
}

/// Writes `rows`, each a value for each column that `into`, a table and
/// its columns, names, with statements that start with `verb`.
fn insert(writes: &mut Writes, verb: &str, into: &str, rows: &[Vec<SqlValue>]) {
    for rows in rows.chunks(ROWS) {
        let values: Vec<String> = rows
            .iter()
            .map(|row| format!("({})", vec!["?"; row.len()].join(", ")))
            .collect();
        writes.exec(
            &format!("{verb} INTO {into} VALUES {}", values.join(", ")),
            rows.concat(),
        );
    }
}

/// The row of `level`, a context's at the version `shown`.
fn level_row(level: &ClaimLevel, shown: Option<&str>) -> Vec<SqlValue> {
    let context = match level {
        ClaimLevel::Context(_, context) => Some(context.as_str()),
        ClaimLevel::System | ClaimLevel::Repository(_) => None,
    };
    binds![level.id(), level.repository(), context, shown].to_vec()
}

/// Writes the row of each repository of `first`, which a registration or a
/// proposed version names first. No such row ever goes, since a version is
/// never taken out of the tables. A repository named `system` has the id of
/// the whole system, whose row stays.
fn write_repositories(writes: &mut Writes, first: &[&String]) {
    let rows: Vec<Vec<SqlValue>> = first
        .iter()
        .map(|repository| level_row(&ClaimLevel::Repository((*repository).clone()), None))
        .collect();
    insert(writes, "INSERT OR IGNORE", LEVELS, &rows);
}

/// Writes each paragraph of the version `claim`, its statement among
/// them, with each image that it names at `blob:sha256-` and its
/// fingerprint: the judge knows no host's address. Nothing else writes
/// `page_paragraphs`, so this module alone says which versions keep their
/// HTML, and each does.
fn write_paragraphs(writes: &mut Writes, claim: &Proposal, written: &Written) {
    let rows: Vec<Vec<SqlValue>> = written
        .paragraphs
        .iter()
        .map(|paragraph| {
            binds![
                &claim.name,
                &claim.version,
                paragraph.number,
                paragraph.kind,
                &paragraph.fingerprint,
                page::html_of(
                    paragraph,
                    &claim.statement,
                    &claim.images,
                    crate::narrative::BLOB
                )
            ]
            .to_vec()
        })
        .collect();
    insert(
        writes,
        "INSERT",
        "page_paragraphs (claim, version, number, kind, fingerprint, html)",
        &rows,
    );
}

/// Writes each claim that the version `claim` includes, with the
/// paragraph that names it first.
fn write_includes(writes: &mut Writes, claim: &Proposal, written: &Written) {
    let rows: Vec<Vec<SqlValue>> = claim
        .includes
        .iter()
        .filter_map(|edge| edge.split_once('@'))
        .enumerate()
        .map(|(position, (name, version))| {
            binds![
                &claim.name,
                &claim.version,
                position,
                name,
                version,
                page::first_naming(&written.paragraphs, &written.body, name)
            ]
            .to_vec()
        })
        .collect();
    insert(
        writes,
        "INSERT",
        "page_claims (claim, version, position, included, included_version, paragraph)",
        &rows,
    );
}

/// Writes how the two contexts of the version `claim` relate, where it is
/// one of a relationship. The map's rows hold only accepted versions, and a
/// page opens each.
fn write_relationship(writes: &mut Writes, claim: &Proposal) {
    let Some(relationship) = &claim.relationship else {
        return;
    };
    insert(
        writes,
        "INSERT",
        "page_relationships (claim, version, relationship, line)",
        &[binds![
            &claim.name,
            &claim.version,
            tables::to_json(relationship),
            relationship.line()
        ]
        .to_vec()],
    );
}

/// Writes the tiers of each version of each context of `state` that
/// `before` lacks, and of each whose globs that can get a lighter tier are
/// others than before: the accept of one version, or the end of its wait,
/// changes those of the versions that wait.
fn write_tiers(writes: &mut Writes, before: &Before, state: &State) {
    let mut rows: Vec<Vec<SqlValue>> = Vec::new();
    for (key, claim) in state.claims.iter().filter(|(_, claim)| claim.whole) {
        let was = before.get(key);
        for version in &claim.versions {
            let Some(tiers) = Tiers::of(claim, version) else {
                continue;
            };
            let held = was.and_then(|was| {
                let status = was.status(version)?;
                Tiers::at(claim, version, was.standing(), status)
            });
            if held.as_ref() == Some(&tiers) {
                continue;
            }
            rows.push(
                binds![
                    &claim.name,
                    &version.proposal.version,
                    tiers.testing.map(Tier::as_str),
                    tiers.planning.map(Tier::as_str),
                    tiers.lighter_json().to_string()
                ]
                .to_vec(),
            );
        }
    }
    insert(
        writes,
        "INSERT OR REPLACE",
        "page_tiers (claim, version, testing_tier, planning_tier, lighter)",
        &rows,
    );
}

/// The repositories of each context at its shown version, after the entry:
/// from `state` where it holds the context, else from the tables, which
/// hold it as the entry left it.
pub(crate) struct Contexts<'a> {
    db: &'a dyn Db,
    state: &'a State,
    shown: BTreeMap<String, Vec<String>>,
}

impl<'a> Contexts<'a> {
    pub(crate) fn new(db: &'a dyn Db, state: &'a State) -> Contexts<'a> {
        Contexts {
            db,
            state,
            shown: BTreeMap::new(),
        }
    }

    /// The repositories of the context `name`, none where the store holds
    /// no such context.
    pub(crate) fn of(&mut self, name: &str) -> Result<&[String], Failure> {
        self.find(&[name])?;
        Ok(self.shown.get(name).map_or(&[], Vec::as_slice))
    }

    /// Finds the repositories of each context of `names`, in one read for
    /// all of those that `state` does not hold.
    fn find(&mut self, names: &[&str]) -> Result<(), Failure> {
        let mut lacking = tables::Cited::new();
        for name in names {
            if self.shown.contains_key(*name) {
                continue;
            }
            match context_of(self.state, name) {
                Some(context) => {
                    self.shown
                        .insert((*name).to_owned(), repositories_of(context));
                }
                None => {
                    lacking.insert(tables::shown_of(name));
                }
            }
        }
        let mut read = State::default();
        tables::load_cited(self.db, &mut read, &lacking)?;
        for (name, _) in lacking {
            let of = context_of(&read, &name)
                .map(repositories_of)
                .unwrap_or_default();
            self.shown.insert(name, of);
        }
        Ok(())
    }

    /// The ids of the levels that a version that names `repositories` and
    /// `contexts` binds.
    fn bound(
        &mut self,
        repositories: &[String],
        contexts: &[String],
    ) -> Result<BTreeSet<String>, Failure> {
        self.find(&crate::context::names(contexts))?;
        let levels = view::binds_at(repositories, contexts, |name| {
            self.shown.get(name).map(Vec::as_slice)
        });
        Ok(levels.iter().map(ClaimLevel::id).collect())
    }
}

/// The context `name`, where `state` holds it.
fn context_of<'a>(state: &'a State, name: &str) -> Option<&'a Claim> {
    state
        .named(name)
        .into_iter()
        .find(|claim| claim.kind == Kind::Context)
}

/// The repositories of the shown version of `context`.
fn repositories_of(context: &Claim) -> Vec<String> {
    view::shown(context)
        .map(|version| version.repositories.clone())
        .unwrap_or_default()
}

/// Writes the levels of each context that `act` proposes or decides a
/// version of, where they differ from the rows that stand, and, where the
/// context's repositories changed, the levels of each version that binds
/// it.
fn write_contexts(
    writes: &mut Writes,
    contexts: &mut Contexts<'_>,
    act: &Act,
) -> Result<(), Failure> {
    if matches!(act, Act::Noted { .. }) {
        return Ok(());
    }
    let named: BTreeSet<&str> = act.targets().into_iter().map(|(name, _)| name).collect();
    let mut moved = Vec::new();
    for name in named {
        let Some(context) = context_of(contexts.state, name) else {
            continue;
        };
        let Some(shown) = view::shown(context) else {
            continue;
        };
        let mut held: BTreeMap<String, String> = BTreeMap::new();
        for row in contexts.db.rows(
            "SELECT repository, context_version FROM levels WHERE context = ?",
            &binds![name],
        )? {
            held.insert(row.get(0)?, row.get(1)?);
        }
        let version = &shown.proposal.version;
        let level = |repository: &String| ClaimLevel::Context(repository.clone(), name.to_owned());
        for gone in held
            .keys()
            .filter(|held| !shown.repositories.contains(held))
        {
            writes.exec(
                "DELETE FROM levels WHERE level = ?",
                binds![level(gone).id()],
            );
        }
        let rows: Vec<Vec<SqlValue>> = shown
            .repositories
            .iter()
            .filter(|repository| held.get(*repository) != Some(version))
            .map(|repository| level_row(&level(repository), Some(version)))
            .collect();
        insert(writes, "INSERT OR REPLACE", LEVELS, &rows);
        let now: BTreeSet<&String> = shown.repositories.iter().collect();
        if held.keys().collect::<BTreeSet<_>>() != now {
            moved.push(name);
        }
    }
    write_bound(writes, contexts, &moved)
}

/// A version of a claim, by the claim's name and the version.
type Named = (String, String);

/// Writes the levels of each version that binds one of `moved`, contexts
/// whose repositories changed, where they differ from the rows that stand.
fn write_bound(
    writes: &mut Writes,
    contexts: &mut Contexts<'_>,
    moved: &[&str],
) -> Result<(), Failure> {
    let mut wanted: BTreeMap<Named, BTreeSet<String>> = BTreeMap::new();
    let mut held: BTreeMap<Named, BTreeSet<String>> = BTreeMap::new();
    for context in moved {
        for row in contexts.db.rows(
            "SELECT versions.name, versions.version, claims.kind, versions.repositories, \
             versions.contexts FROM bindings JOIN versions ON versions.name = bindings.name \
             AND versions.version = bindings.version JOIN claims ON claims.name = versions.name \
             AND claims.term = versions.term WHERE bindings.context = ?",
            &binds![*context],
        )? {
            if !view::LEVEL_KINDS.contains(&tables::kind_of(row.get(2)?)?) {
                continue;
            }
            let repositories: Vec<String> = tables::from_json(&row.get::<String>(3)?)?;
            let bound: Vec<String> = tables::from_json(&row.get::<String>(4)?)?;
            let levels = contexts.bound(&repositories, &bound)?;
            wanted.insert((row.get(0)?, row.get(1)?), levels);
        }
        for row in contexts.db.rows(
            "SELECT claim, version, level FROM level_claims \
             WHERE claim IN (SELECT name FROM bindings WHERE context = ?)",
            &binds![*context],
        )? {
            held.entry((row.get(0)?, row.get(1)?))
                .or_default()
                .insert(row.get(2)?);
        }
    }
    let mut rows = Vec::new();
    for (named, levels) in &wanted {
        let (claim, version) = named;
        let stood = held.remove(named).unwrap_or_default();
        for gone in stood.difference(levels) {
            writes.exec(
                "DELETE FROM level_claims WHERE level = ? AND claim = ? AND version = ?",
                binds![gone, claim, version],
            );
        }
        for new in levels.difference(&stood) {
            rows.push(binds![new, claim, version].to_vec());
        }
    }
    insert(writes, "INSERT OR IGNORE", LEVEL_CLAIMS, &rows);
    Ok(())
}

/// Writes each note of `state` that `before` lacks, and each that another
/// version answers than did before, or none.
fn write_notes(writes: &mut Writes, before: &Before, state: &State) {
    for (key, claim) in state.claims.iter().filter(|(_, claim)| claim.whole) {
        for (note, answer) in tables::answers(state, claim) {
            if before
                .get(key)
                .is_some_and(|was| was.answered_by(&note.name, answer))
            {
                continue;
            }
            writes.exec(
                "INSERT OR REPLACE INTO page_notes (note, claim, version, paragraph, entry, \
                 open, shown) VALUES (?, ?, ?, ?, ?, ?, ?)",
                binds![
                    &note.name,
                    &note.claim,
                    &note.version,
                    note.paragraph,
                    note.noted_in,
                    answer.is_none(),
                    Shown::of(state, note).json().to_string()
                ],
            );
        }
    }
}
