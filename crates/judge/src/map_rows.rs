//! The context map as rows, for a reader that runs no judge: the
//! statements that one counted entry gives for the tables of the map, so
//! that a page draws it, a context's panel and a selected line's panel
//! with SQL alone (a-stores-materializers-write-what-a-view-reads). The
//! rows are what `view::map` computes from every claim of the store, to
//! which boom's tests hold them after each event.
//!
//! The map holds what a person accepted, so an entry changes it only where
//! it changes the accepted version of a claim, or names a repository
//! first. It writes only the parts that the change reaches. The statements
//! that count and join run after the entry's own rows are written, so they
//! see the tables as the entry leaves them; what is read here is read as
//! the tables were before it.

use std::collections::{BTreeMap, BTreeSet};

use crate::binds;
use crate::claim::Kind;
use crate::db::{Bind, Db, SqlValue, Writes};
use crate::entry::{Act, Entry};
use crate::judge::{Claim, State, Version};
use crate::relationship::Relationship;
use crate::tables::{marks, texts, to_json, Before};
use crate::Failure;

/// A claim whose accepted version the entry changed, with the version that
/// was accepted before it and the one that is after it.
struct Changed<'a> {
    claim: &'a Claim,
    was: Option<&'a Version>,
    is: Option<&'a Version>,
}

impl Changed<'_> {
    /// The contexts that its accepted version bound before the entry or
    /// binds after it.
    fn contexts(&self) -> BTreeSet<&str> {
        self.was
            .iter()
            .chain(&self.is)
            .flat_map(|version| crate::context::names(&version.contexts))
            .collect()
    }

    /// The claims that its accepted version named as sources before the
    /// entry or names after it, by name.
    fn sources(&self) -> BTreeSet<&str> {
        self.was
            .iter()
            .chain(&self.is)
            .flat_map(|version| crate::context::names(&version.proposal.source))
            .collect()
    }
}

/// The claims of `state` whose accepted version is another than `before`
/// holds.
fn changed<'a>(before: &Before, state: &'a State) -> Vec<Changed<'a>> {
    state
        .claims
        .iter()
        .filter(|(_, claim)| claim.whole)
        .filter_map(|(key, claim)| {
            let was = before.get(key).and_then(|was| was.standing());
            let is = claim.standing.as_deref();
            (was != is).then(|| Changed {
                claim,
                was: was.and_then(|version| claim.version(version)),
                is: is.and_then(|version| claim.version(version)),
            })
        })
        .collect()
}

/// The column that counts the claims of `kind`, for a kind that the map
/// counts.
fn counted_in(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Invariant => Some("invariants"),
        Kind::Decision => Some("decisions"),
        Kind::Assumption => Some("assumptions"),
        Kind::Term => Some("terms"),
        Kind::Context | Kind::Narrative | Kind::Outline | Kind::Relationship => None,
    }
}

/// Writes the rows of the map that `entry`, a counted entry, changes.
/// `before` holds each claim that the entry named as it was, and `state`
/// as it is. Gives each repository that no entry before it names.
pub(crate) fn write<'a>(
    db: &dyn Db,
    writes: &mut Writes,
    before: &Before,
    state: &'a State,
    entry: &'a Entry,
) -> Result<Vec<&'a String>, Failure> {
    let changed = changed(before, state);
    let first = write_repositories(db, writes, state, entry, &changed)?;
    for change in &changed {
        match change.claim.kind {
            Kind::Context => write_context(writes, change),
            Kind::Relationship => write_relationship(writes, change),
            _ => {}
        }
    }
    write_counts(writes, &changed);
    write_narratives(db, writes, &changed)?;
    Ok(first)
}

/// Writes a row for each repository that `entry` names first, by its
/// registration or in a version that it proposes, and gives them; and moves
/// the counts of each repository that a changed claim left or joined.
fn write_repositories<'a>(
    db: &dyn Db,
    writes: &mut Writes,
    state: &'a State,
    entry: &'a Entry,
    changed: &[Changed<'_>],
) -> Result<Vec<&'a String>, Failure> {
    let mut first: Vec<&'a String> = match &entry.act {
        Act::Repository { name, .. } => vec![name],
        Act::Proposed { claim, .. } => state
            .holding(&claim.name, &claim.version)
            .and_then(|held| held.version(&claim.version))
            .map(|version| version.repositories.iter().collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    if !first.is_empty() {
        let held = names(
            db,
            &format!(
                "SELECT repository FROM map_repositories WHERE repository IN ({})",
                marks(first.len())
            ),
            &texts(&first),
        )?;
        first.retain(|repository| !held.contains(repository));
    }
    for repository in &first {
        writes.exec(
            "INSERT INTO map_repositories (repository, invariants, decisions, assumptions, \
             terms) VALUES (?, 0, 0, 0, 0)",
            binds![*repository],
        );
    }
    let mut moved: BTreeMap<(&str, &'static str), i64> = BTreeMap::new();
    for change in changed {
        let Some(column) = counted_in(change.claim.kind) else {
            continue;
        };
        for (version, by) in [(change.was, -1), (change.is, 1)] {
            for repository in version
                .into_iter()
                .flat_map(|version| &version.repositories)
            {
                *moved.entry((repository.as_str(), column)).or_default() += by;
            }
        }
    }
    for ((repository, column), by) in moved {
        if by != 0 {
            writes.exec(
                &format!(
                    "UPDATE map_repositories SET {column} = {column} + ? WHERE repository = ?"
                ),
                binds![by, repository],
            );
        }
    }
    Ok(first)
}

/// Writes the row of a changed context, whose counts [`write_counts`] sets
/// after it.
fn write_context(writes: &mut Writes, change: &Changed<'_>) {
    let name = &change.claim.name;
    match change.is {
        Some(version) => writes.exec(
            "INSERT OR REPLACE INTO map_contexts (context, version, statement, repositories, \
             invariants, decisions, assumptions, terms) VALUES (?, ?, ?, ?, 0, 0, 0, 0)",
            binds![
                name,
                &version.proposal.version,
                &version.proposal.statement,
                to_json(&version.repositories)
            ],
        ),
        None => writes.exec("DELETE FROM map_contexts WHERE context = ?", binds![name]),
    }
}

/// Writes the row of a changed relationship, with a row for each claim that
/// it names as a source and for each term that crosses it, in place of
/// those of the version that was accepted before.
fn write_relationship(writes: &mut Writes, change: &Changed<'_>) {
    let name = &change.claim.name;
    if change.was.is_some() {
        for table in ["map_relationships", "map_claims", "map_terms"] {
            writes.exec(
                &format!("DELETE FROM {table} WHERE relationship = ?"),
                binds![name],
            );
        }
    }
    let Some((version, relationship)) = change
        .is
        .and_then(|version| Some((version, version.proposal.relationship.as_ref()?)))
    else {
        return;
    };
    let Relationship { pattern, terms, .. } = relationship;
    let contexts = relationship.context_names();
    let [first, second] = [0, 1].map(|at| contexts.get(at).copied().unwrap_or_default());
    let [first_roles, second_roles] = relationship.role_names();
    writes.exec(
        "INSERT INTO map_relationships (relationship, version, statement, pattern, words, line, \
         first_context, second_context, equals, first_roles, second_roles) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            name,
            &version.proposal.version,
            &version.proposal.statement,
            pattern.as_str(),
            pattern.words(),
            relationship.line(),
            first,
            second,
            pattern.joins_equals(),
            to_json(&first_roles),
            to_json(&second_roles)
        ],
    );
    writes.exec(
        "INSERT INTO map_claims (relationship, position, claim, version, kind, statement, \
         in_narrative) \
         SELECT edges.name, edges.position, versions.name, versions.version, claims.kind, \
         versions.statement, 0 \
         FROM edges JOIN versions ON versions.name = edges.target_name \
         AND versions.version = edges.target_version \
         JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
         WHERE edges.name = ? AND edges.version = ? AND edges.edge = 'source'",
        binds![name, &version.proposal.version],
    );
    for (position, crossing) in terms.iter().enumerate() {
        let (term, meant) = crossing
            .term
            .split_once('@')
            .unwrap_or((&crossing.term, ""));
        let context = crossing
            .context
            .split_once('@')
            .map_or(crossing.context.as_str(), |(context, _)| context);
        writes.exec(
            "INSERT INTO map_terms (relationship, position, term, version, statement, context) \
             SELECT ?, ?, name, version, statement, ? FROM versions \
             WHERE name = ? AND version = ?",
            binds![name, position, context, term, meant],
        );
    }
}

/// Counts anew the claims that bind each changed context, and each context
/// that a changed claim bound before the entry or binds after it. A context
/// with no accepted version has no row, and gets none.
fn write_counts(writes: &mut Writes, changed: &[Changed<'_>]) {
    let mut contexts: BTreeSet<&str> = BTreeSet::new();
    for change in changed {
        if change.claim.kind == Kind::Context {
            contexts.insert(&change.claim.name);
        } else if counted_in(change.claim.kind).is_some() {
            contexts.extend(change.contexts());
        }
    }
    for context in contexts {
        writes.exec(
            "UPDATE map_contexts SET (invariants, decisions, assumptions, terms) = \
             (SELECT COUNT(CASE WHEN claims.kind = 'invariant' THEN 1 END), \
             COUNT(CASE WHEN claims.kind = 'decision' THEN 1 END), \
             COUNT(CASE WHEN claims.kind = 'assumption' THEN 1 END), \
             COUNT(CASE WHEN claims.kind = 'term' THEN 1 END) \
             FROM bindings JOIN claims ON claims.name = bindings.name \
             AND claims.term = bindings.term AND claims.standing = bindings.version \
             WHERE bindings.context = ?) WHERE context = ?",
            binds![context, context],
        );
    }
}

/// The names, one in each row, that `sql` reads.
fn names(db: &dyn Db, sql: &str, binds: &[SqlValue]) -> Result<Vec<String>, Failure> {
    db.rows(sql, binds)?
        .into_iter()
        .map(|row| row.get(0))
        .collect()
}

/// Writes the rows of each narrative whose crossings the entry changed: a
/// changed narrative, and an accepted one that includes a claim through
/// which it now crosses another context or relationship, or that binds a
/// context accepted for the first time or taken out of force. Then says of
/// each claim behind a relationship whether a narrative includes it, where
/// that changed.
fn write_narratives(
    db: &dyn Db,
    writes: &mut Writes,
    changed: &[Changed<'_>],
) -> Result<(), Failure> {
    let mut narratives: BTreeSet<String> = BTreeSet::new();
    let mut included: BTreeSet<String> = BTreeSet::new();
    let mut reaches_a_claim = false;
    for change in changed {
        let name = &change.claim.name;
        match change.claim.kind {
            Kind::Narrative => {
                narratives.insert(name.clone());
                reaches_a_claim = true;
            }
            Kind::Relationship => {
                included.insert(name.clone());
                included.extend(change.sources().into_iter().map(str::to_owned));
                reaches_a_claim = true;
            }
            // A context accepted for the first time: each accepted claim
            // that binds it, a narrative among them, was accepted before
            // it had a row to cross. One that a person took out of force
            // has a row no longer, and the same claims stand.
            Kind::Context if change.was.is_none() || change.is.is_none() => {
                included.insert(name.clone());
                for row in db.rows(
                    "SELECT claims.name AS name, claims.kind AS kind FROM bindings \
                     JOIN claims ON claims.name = bindings.name \
                     AND claims.term = bindings.term AND claims.standing = bindings.version \
                     WHERE bindings.context = ?",
                    &binds![name],
                )? {
                    let kind: String = row.get(1)?;
                    if kind == Kind::Narrative.as_str() {
                        narratives.insert(row.get(0)?);
                    } else {
                        included.insert(row.get(0)?);
                    }
                }
            }
            Kind::Context => {}
            _ if !change.contexts().is_empty() => {
                included.insert(name.clone());
            }
            _ => {}
        }
    }
    if !included.is_empty() {
        let binds: Vec<SqlValue> = included.iter().map(Bind::bind).collect();
        narratives.extend(names(
            db,
            &format!(
                "SELECT DISTINCT claims.name AS name FROM edges \
                 JOIN claims ON claims.name = edges.name AND claims.term = edges.term \
                 AND claims.standing = edges.version \
                 WHERE edges.edge = 'includes' AND claims.kind = 'narrative' \
                 AND edges.target_name IN ({})",
                marks(included.len())
            ),
            &binds,
        )?);
    }
    for narrative in &narratives {
        write_narrative(writes, narrative);
    }
    if reaches_a_claim {
        write_in_narrative(writes);
    }
    Ok(())
}

/// Writes the rows of the accepted version of `narrative`, in place of
/// those that it had. An include finds its claim by the name and the
/// version that it meant, since two repositories can each have a term of
/// one name, and then the claim's accepted version, whatever it meant. The
/// `+` keeps SQLite from the index of the kinds, by which it walks each
/// narrative of the store to find the one.
fn write_narrative(writes: &mut Writes, narrative: &str) {
    writes.exec(
        "DELETE FROM map_narratives WHERE narrative = ?",
        binds![narrative],
    );
    writes.exec(
        "INSERT INTO map_narratives (crossed, narrative, kind, version, title) \
         WITH told (name, version, title) AS (SELECT claims.name, versions.version, versions.statement \
         FROM claims JOIN versions ON versions.name = claims.name \
         AND versions.version = claims.standing \
         WHERE claims.name = ? AND +claims.kind = 'narrative'), \
         included (name, term, standing) AS (SELECT claims.name, claims.term, claims.standing FROM told \
         JOIN edges ON edges.name = told.name AND edges.version = told.version \
         AND edges.edge = 'includes' \
         JOIN versions ON versions.name = edges.target_name \
         AND versions.version = edges.target_version \
         JOIN claims ON claims.name = versions.name AND claims.term = versions.term), \
         crossing (crossed, kind) AS (\
         SELECT map_contexts.context, 'context' FROM told \
         JOIN bindings ON bindings.name = told.name AND bindings.version = told.version \
         JOIN map_contexts ON map_contexts.context = bindings.context \
         UNION SELECT map_contexts.context, 'context' FROM included \
         JOIN map_contexts ON map_contexts.context = included.name \
         AND map_contexts.version = included.standing \
         UNION SELECT map_contexts.context, 'context' FROM included \
         JOIN bindings ON bindings.name = included.name \
         AND bindings.version = included.standing \
         JOIN map_contexts ON map_contexts.context = bindings.context \
         UNION SELECT map_contexts.context, 'context' FROM included \
         JOIN map_relationships ON map_relationships.relationship = included.name \
         AND map_relationships.version = included.standing \
         JOIN map_contexts ON map_contexts.context \
         IN (map_relationships.first_context, map_relationships.second_context) \
         UNION SELECT map_relationships.relationship, 'relationship' FROM included \
         JOIN map_relationships ON map_relationships.relationship = included.name \
         AND map_relationships.version = included.standing \
         UNION SELECT map_claims.relationship, 'relationship' FROM included \
         JOIN map_claims ON map_claims.claim = included.name \
         JOIN versions ON versions.name = map_claims.claim \
         AND versions.version = map_claims.version AND versions.term = included.term) \
         SELECT crossing.crossed, told.name, crossing.kind, told.version, told.title \
         FROM told JOIN crossing",
        binds![narrative],
    );
}

/// Sets `in_narrative` of each claim behind a relationship where it is
/// otherwise than the accepted narratives say, and writes no other row.
fn write_in_narrative(writes: &mut Writes) {
    let told = "EXISTS (SELECT 1 FROM versions AS named \
         JOIN edges ON edges.target_name = named.name AND edges.edge = 'includes' \
         JOIN versions AS meant ON meant.name = edges.target_name \
         AND meant.version = edges.target_version AND meant.term = named.term \
         JOIN claims ON claims.name = edges.name AND claims.term = edges.term \
         AND claims.standing = edges.version AND claims.kind = 'narrative' \
         WHERE named.name = map_claims.claim AND named.version = map_claims.version)";
    writes.exec(
        &format!("UPDATE map_claims SET in_narrative = {told} WHERE in_narrative <> {told}"),
        Vec::new(),
    );
}
