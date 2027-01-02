//! The table `book`: the statements that one counted entry gives for the
//! rows of the design book, the outline's row and one for each narrative
//! ([`view::BOOK_ORDER`] puts them in the book's order).
//!
//! An entry writes the rows of the narratives that it names, reads no row
//! of the book for them, and writes none where what the book shows of them
//! stays: a new draft of a narrative that stands accepted, or a note on a
//! claim that is no narrative, costs nothing here. A context whose
//! repositories change moves the rows of its section in one statement, and
//! a version of the outline that the book comes to show gives the
//! narratives that it holds their places. So no entry costs more in a store
//! that holds more narratives.
//!
//! The tables are read as they were before the entry, the statements run
//! after those of the entry's own claims, and `state` holds each claim that
//! the entry names as it is after.

use std::collections::{BTreeMap, BTreeSet};

use crate::binds;
use crate::book_rows::Contexts;
use crate::claim::Kind;
use crate::db::{Db, SqlValue, Writes};
use crate::entry::Act;
use crate::judge::{Claim, State, Status, Version};
use crate::layout::Layout;
use crate::tables::{self, Before, Was};
use crate::view;
use crate::Failure;

/// Writes the rows of `book` that a counted entry of the act `act` changes.
/// `before` is each claim that it names as it was.
pub(crate) fn write(
    db: &dyn Db,
    writes: &mut Writes,
    before: &Before,
    state: &State,
    act: &Act,
) -> Result<(), Failure> {
    let names: BTreeSet<&str> = act.targets().into_iter().map(|(name, _)| name).collect();
    let named: Vec<&Claim> = names
        .into_iter()
        .flat_map(|name| state.named(name))
        .filter(|claim| claim.whole)
        .collect();
    let of_kind = |kind: Kind| {
        named
            .iter()
            .copied()
            .filter(move |claim| claim.kind == kind)
    };
    for context in of_kind(Kind::Context) {
        if let Some(was) = before.get(&context.key()) {
            move_section(writes, was, context);
        }
    }
    let mut contexts = Contexts::new(db, state);
    if of_kind(Kind::Outline).next().is_some() {
        write_outline(db, writes, &mut contexts, state, of_kind(Kind::Outline))?;
    }
    for narrative in of_kind(Kind::Narrative) {
        let was = before
            .get(&narrative.key())
            .map(|was| Shows::before(was, narrative));
        let is = Shows::of(state, narrative);
        if was.as_ref() == Some(&is) {
            continue;
        }
        if is.closed {
            // The book holds it no longer, but where its outline does.
            writes.exec(
                "DELETE FROM book WHERE name = ? AND place IS NULL",
                binds![&narrative.name],
            );
        }
        if was.is_some_and(|was| was.version == is.version) {
            writes.exec(
                "UPDATE book SET status = ?, open_notes = ? WHERE name = ?",
                binds![
                    is.status.map(Status::as_str),
                    is.open_notes,
                    &narrative.name
                ],
            );
        } else {
            write_narrative(writes, &mut contexts, state, narrative)?;
        }
    }
    Ok(())
}

/// What the book shows of a narrative, its title and its level aside, which
/// its version fixes: its shown version, that version's status, how many
/// notes on it are open, and whether each of its versions is closed.
#[derive(Debug, PartialEq, Eq)]
struct Shows<'a> {
    version: Option<&'a str>,
    status: Option<Status>,
    open_notes: usize,
    closed: bool,
}

impl<'a> Shows<'a> {
    /// What it shows of `claim`, of `state`.
    fn of(state: &State, claim: &'a Claim) -> Shows<'a> {
        let version = view::shown(claim);
        Shows {
            version: version.map(|version| version.proposal.version.as_str()),
            status: version.map(|version| version.status),
            open_notes: state.open_notes(&claim.name).len(),
            closed: view::closed(claim),
        }
    }

    /// What it showed of `claim` as `was` holds it.
    fn before(was: &Was, claim: &'a Claim) -> Shows<'a> {
        let version = shown_before(was, claim);
        Shows {
            version: version.map(|version| version.proposal.version.as_str()),
            status: version.and_then(|version| was.status(version)),
            open_notes: was.open_notes(),
            closed: was.closed(),
        }
    }
}

/// The version of `claim` that was shown before the entry: the accepted
/// one, or the newest that was there.
fn shown_before<'a>(was: &Was, claim: &'a Claim) -> Option<&'a Version> {
    was.standing()
        .and_then(|standing| claim.version(standing))
        .or_else(|| {
            claim
                .versions
                .iter()
                .rfind(|version| was.status(version).is_some())
        })
}

/// Moves the rows of the section of `context` to the part and the chapter
/// of its repositories, where its shown version gives it others.
fn move_section(writes: &mut Writes, was: &Was, context: &Claim) {
    let level = |version: Option<&Version>| {
        view::section_of(
            &context.name,
            version.map_or(&[][..], |version| version.repositories.as_slice()),
        )
    };
    let now = level(view::shown(context));
    if level(shown_before(was, context)) != now {
        let [part, chapter, section] = now;
        writes.exec(
            "UPDATE book SET part = ?, chapter = ? WHERE section = ?",
            binds![part, chapter, section],
        );
    }
}

/// The columns of a row of `book` but `place` and `heading`, which only the
/// outline changes.
const COLUMNS: [&str; 9] = [
    "name",
    "part",
    "chapter",
    "section",
    "version",
    "title",
    "status",
    "open_notes",
    "body",
];

/// Writes `row`, a value for each of [`COLUMNS`]. A row of its name that
/// stands keeps its place and its heading.
fn put(writes: &mut Writes, row: Vec<SqlValue>) {
    let set: Vec<String> = COLUMNS[1..]
        .iter()
        .map(|column| format!("{column} = excluded.{column}"))
        .collect();
    writes.exec(
        &format!(
            "INSERT INTO book ({}) VALUES ({}) ON CONFLICT (name) DO UPDATE SET {}",
            COLUMNS.join(", "),
            tables::marks(COLUMNS.len()),
            set.join(", ")
        ),
        row,
    );
}

/// Writes the row of the narrative `claim`, of `state`, at its shown
/// version.
fn write_narrative(
    writes: &mut Writes,
    contexts: &mut Contexts<'_>,
    state: &State,
    claim: &Claim,
) -> Result<(), Failure> {
    let Some(version) = view::shown(claim) else {
        return Ok(());
    };
    let [part, chapter, section] = match view::section_context(version) {
        Some(context) => view::section_of(context, contexts.of(context)?),
        None => view::chapter_of(version),
    };
    put(
        writes,
        binds![
            &claim.name,
            part,
            chapter,
            section,
            &version.proposal.version,
            &version.proposal.statement,
            version.status.as_str(),
            state.open_notes(&claim.name).len(),
            None::<String>
        ]
        .to_vec(),
    );
    Ok(())
}

/// The outline that the book shows: its name with its row, none where the
/// store has none, the place of each narrative that it holds with the
/// heading that it lists it under, and the rows of `book_headings`.
struct Outline {
    row: Option<(String, Vec<SqlValue>)>,
    places: BTreeMap<String, (usize, Option<String>)>,
    headings: Vec<Vec<SqlValue>>,
}

impl Outline {
    /// The outline that the book shows of `state`, which holds each outline
    /// of the store whole and the layout of the one that the book shows.
    fn of(state: &State) -> Outline {
        let shown = view::book_outline(state).and_then(|claim| Some((claim, view::shown(claim)?)));
        let layout = shown.and_then(|(_, version)| state.layout(version));
        let titles = layout.map(Layout::titles).unwrap_or_default();
        Outline {
            row: shown.map(|(claim, version)| {
                let row = binds![
                    &claim.name,
                    view::OUTLINE,
                    "",
                    "",
                    &version.proposal.version,
                    &version.proposal.statement,
                    version.status.as_str(),
                    0_u64,
                    &version.proposal.body
                ];
                (claim.name.clone(), row.to_vec())
            }),
            places: shown
                .map(|(_, version)| view::places(version))
                .unwrap_or_default()
                .into_iter()
                .map(|(name, place)| {
                    let title = titles.get(name.as_str()).map(|title| (*title).to_owned());
                    (name, (place, title))
                })
                .collect(),
            headings: layout
                .map(view::headings)
                .unwrap_or_default()
                .into_iter()
                .map(|(repository, at, heading)| {
                    binds![
                        repository,
                        at,
                        &heading.title,
                        &heading.description,
                        tables::to_json(&heading.sections)
                    ]
                    .to_vec()
                })
                .collect(),
        }
    }
}

/// Writes the outline's row, its headings, and the place and the heading of
/// each narrative that the outline puts elsewhere than before, where the
/// entry changed one of `changed`, outlines as they are after it. A
/// narrative that it comes to hold gets its row, though each version of it
/// is closed, and one that it leaves loses its row where each is.
fn write_outline<'a>(
    db: &dyn Db,
    writes: &mut Writes,
    contexts: &mut Contexts<'_>,
    state: &State,
    changed: impl Iterator<Item = &'a Claim>,
) -> Result<(), Failure> {
    let mut outlines = State::default();
    tables::load_claims(db, &mut outlines, "WHERE kind = 'outline'", &[])?;
    // The layout of a version that the entry proposes, which the store does
    // not hold yet.
    outlines.layouts.clone_from(&state.layouts);
    tables::load_layouts(db, &mut outlines);
    let old = Outline::of(&outlines);
    for claim in changed {
        outlines.claims.insert(claim.key(), claim.clone());
    }
    tables::load_layouts(db, &mut outlines);
    let new = Outline::of(&outlines);
    if old.headings != new.headings {
        writes.exec("DELETE FROM book_headings", &[]);
        for row in &new.headings {
            writes.exec(
                "INSERT INTO book_headings (repository, position, title, description, sections) \
                 VALUES (?, ?, ?, ?, ?)",
                row.clone(),
            );
        }
    }
    if old.row != new.row {
        if let Some((name, _)) = &old.row {
            if new.row.as_ref().is_none_or(|(other, _)| other != name) {
                writes.exec("DELETE FROM book WHERE name = ?", binds![name]);
            }
        }
        if let Some((_, row)) = new.row {
            put(writes, row);
        }
    }
    for name in old
        .places
        .keys()
        .filter(|name| !new.places.contains_key(*name))
    {
        writes.exec(
            "UPDATE book SET place = NULL, heading = NULL WHERE name = ?",
            binds![name],
        );
        writes.exec(
            "DELETE FROM book WHERE name = ? AND (NOT EXISTS (SELECT 1 FROM versions \
             WHERE versions.name = book.name \
             AND versions.status NOT IN ('rejected', 'withdrawn')) \
             OR (NOT EXISTS (SELECT 1 FROM versions WHERE versions.name = book.name \
             AND versions.status IN ('proposed', 'accepted')) \
             AND EXISTS (SELECT 1 FROM versions WHERE versions.name = book.name \
             AND versions.status IN ('superseded', 'deprecated') \
             AND versions.decided_in IS NOT NULL)))",
            binds![name],
        );
    }
    let joined: Vec<&str> = new
        .places
        .keys()
        .filter(|name| !old.places.contains_key(*name))
        .map(String::as_str)
        .collect();
    write_lacking(db, writes, contexts, &joined)?;
    for (name, at) in &new.places {
        if old.places.get(name) != Some(at) {
            let (place, heading) = at;
            writes.exec(
                "UPDATE book SET place = ?, heading = ? WHERE name = ?",
                binds![*place, heading, name],
            );
        }
    }
    Ok(())
}

/// Writes the row of each narrative of `names` that `book` has none of:
/// each version of it is closed, so the entry changed none.
fn write_lacking(
    db: &dyn Db,
    writes: &mut Writes,
    contexts: &mut Contexts<'_>,
    names: &[&str],
) -> Result<(), Failure> {
    let mut lacking: BTreeSet<&str> = names.iter().copied().collect();
    for names in names.chunks(tables::NAMES) {
        for row in db.rows(
            &format!(
                "SELECT name FROM book WHERE name IN ({})",
                tables::marks(names.len())
            ),
            &tables::texts(names),
        )? {
            lacking.remove(row.get::<String>(0)?.as_str());
        }
    }
    let lacking: Vec<&str> = lacking.into_iter().collect();
    let mut state = State::default();
    tables::load_whole(db, &mut state, &lacking)?;
    tables::load_notes_on(db, &mut state, &lacking)?;
    for claim in state.claims.values() {
        if claim.kind == Kind::Narrative {
            write_narrative(writes, contexts, &state, claim)?;
        }
    }
    Ok(())
}
