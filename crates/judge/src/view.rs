//! The views that boom computes from the log: the design book, whose
//! parts come from the level that each narrative binds and whose order
//! comes from the outline of the view `book`. Nothing stores a view:
//! each is computed from the views of the store for each read
//! (`views-computed-from-the-ledger`). The judge reads the design book
//! back from the table `book`, and gives the book of another outline
//! from the tables, for `boom show`, `boom page` and the WebAssembly
//! module alike
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
//! `book` has a row for each narrative, by its name, and [`BOOK_ORDER`]
//! puts the rows in the book's order. An event writes only the rows that
//! it changes. The materializer writes the levels as rows too, `levels` and
//! `level_claims`, for a reader that runs no judge
//! (a-stores-materializers-write-what-a-view-reads); [`levels_of`]
//! computes them, and no command and no page of `boom page` reads those
//! rows.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::claim::{self, Kind};
use crate::db::Db;
use crate::judge::{Claim, State, Status, Version};
use crate::layout::{Heading, Layout};
use crate::tables;
use crate::Failure;

/// The outline a book is computed from: its name, the version shown, its
/// status, its title and the fingerprint of its body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Head {
    /// The outline's name.
    pub name: String,
    /// Its accepted version, or its newest where none is accepted.
    pub version: String,
    /// That version's status.
    pub status: &'static str,
    /// Its title.
    pub title: String,
    /// The fingerprint of its body, where it has one.
    pub body: Option<String>,
}

/// A narrative in the book, at its shown version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// The narrative's name.
    pub narrative: String,
    /// Its accepted version, or its newest where none is accepted.
    pub version: String,
    /// That version's title.
    pub title: String,
    /// That version's status.
    pub status: &'static str,
    /// The count of its open notes.
    pub open_notes: usize,
    /// Whether the outline holds it.
    pub held: bool,
    /// The heading of its level's template that it stands under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The heading that the outline lists it under and that its level's
    /// template lacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lacks: Option<String>,
}

impl Entry {
    /// The entry with `heading`, the title that the outline lists it under,
    /// which its level's template has where `there`.
    fn under(mut self, heading: Option<String>, there: bool) -> Entry {
        if there {
            self.heading = heading;
        } else {
            self.lacks = heading;
        }
        self
    }

    /// Why it stands last in its level, in words: the outline does not hold
    /// it, or its level has no heading of the title that the outline lists
    /// it under.
    pub fn mark(&self) -> Option<String> {
        match &self.lacks {
            _ if !self.held => Some("not in the outline".to_owned()),
            Some(title) => Some(format!("no heading {title} here")),
            None => None,
        }
    }
}

/// `entries`, a level's in order, by the heading that they stand under:
/// first those under none, then a group for each heading that has one, and
/// last those that are marked. No group is empty.
pub fn by_heading(entries: &[Entry]) -> Vec<(Option<&str>, &[Entry])> {
    entries
        .chunk_by(|one, next| {
            one.heading == next.heading && one.mark().is_some() == next.mark().is_some()
        })
        .map(|group| (group[0].heading.as_deref(), group))
        .collect()
}

/// A section: a context and the narratives that bind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Section {
    /// The context's name.
    pub context: String,
    /// The narratives that bind it, in the book's order.
    pub narratives: Vec<Entry>,
}

/// A chapter of Part II: a repository, the narratives that bind it, and a
/// section for each context of that repository alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chapter {
    /// The repository's name.
    pub repository: String,
    /// The narratives that bind the repository, in the book's order.
    pub narratives: Vec<Entry>,
    /// Its sections, in the book's order.
    pub sections: Vec<Section>,
}

/// Part I: the narratives that bind the whole system, then a section for
/// each context of two repositories or more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct System {
    /// The narratives that bind the whole system, in the book's order.
    pub narratives: Vec<Entry>,
    /// Its sections, in the book's order.
    pub sections: Vec<Section>,
}

/// The design book of a store, its parts from the level that each
/// narrative binds (the-design-book-follows-the-three-binding-levels).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Book {
    /// The outline it is computed from; none where the store has none.
    pub outline: Option<Head>,
    /// Part I. The system.
    pub system: System,
    /// Part II. The repositories: a chapter for each.
    pub repositories: Vec<Chapter>,
}

/// The title of Part I.
pub const PART_I: &str = "Part I. The system";

/// The title of Part II.
pub const PART_II: &str = "Part II. The repositories";

/// A claim's shown version: its accepted version, or its newest where
/// none is accepted.
pub fn shown(claim: &Claim) -> Option<&Version> {
    claim
        .standing
        .as_deref()
        .and_then(|standing| claim.version(standing))
        .or_else(|| claim.versions.last())
}

/// The outline of the design book: the outline with a version of the
/// view `book` that is not rejected or withdrawn, the first by name; none
/// that left force.
pub fn book_outline(state: &State) -> Option<&Claim> {
    state.claims.values().find(|claim| {
        claim.kind == Kind::Outline
            && !closed(claim)
            && claim.versions.iter().any(|version| {
                !matches!(version.status, Status::Rejected | Status::Withdrawn)
                    && version.proposal.view.as_deref() == Some(claim::BOOK)
            })
    })
}

/// Where a narrative sits in the book.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum BookLevel {
    /// The whole system.
    System,
    /// A context of two repositories or more, in Part I.
    SystemSection(String),
    /// A repository.
    Repository(String),
    /// A context of one repository, in that repository's chapter.
    RepositorySection(String, String),
}

impl BookLevel {
    /// The repository whose chapter it is in, whose template it takes; none
    /// in Part I.
    fn repository(&self) -> Option<&str> {
        match self {
            BookLevel::System | BookLevel::SystemSection(_) => None,
            BookLevel::Repository(repository) | BookLevel::RepositorySection(repository, _) => {
                Some(repository)
            }
        }
    }

    /// The part, the chapter and the section of a row of the table `book`.
    fn columns(self) -> [String; 3] {
        let (part, chapter, section) = match self {
            BookLevel::System => (SYSTEM, String::new(), String::new()),
            BookLevel::SystemSection(context) => (SYSTEM, String::new(), context),
            BookLevel::Repository(repository) => (REPOSITORIES, repository, String::new()),
            BookLevel::RepositorySection(repository, context) => {
                (REPOSITORIES, repository, context)
            }
        };
        [part.to_owned(), chapter, section]
    }
}

/// The part, the chapter and the section of the narratives that bind the
/// context `context` of the repositories `repositories`.
pub(crate) fn section_of(context: &str, repositories: &[String]) -> [String; 3] {
    context_level(context.to_owned(), repositories).columns()
}

/// The part, the chapter and the section of a narrative at its shown
/// version, which binds a repository, or no context.
pub(crate) fn chapter_of(version: &Version) -> [String; 3] {
    match version.repositories.first() {
        Some(repository) => BookLevel::Repository(repository.clone()),
        None => BookLevel::System,
    }
    .columns()
}

/// The context whose section holds a narrative at its shown version: the
/// first context that it binds, where it binds no repository.
pub(crate) fn section_context(version: &Version) -> Option<&str> {
    if version.repositories.is_empty() {
        crate::context::names(&version.contexts).first().copied()
    } else {
        None
    }
}

/// The level of the context `context` of the repositories `repositories`.
fn context_level(context: String, repositories: &[String]) -> BookLevel {
    match repositories {
        [one] => BookLevel::RepositorySection(one.clone(), context),
        _ => BookLevel::SystemSection(context),
    }
}

/// The level of `version`: the first repository it binds, else the first
/// context with its repositories, else the whole system.
fn level(state: &State, version: &Version) -> BookLevel {
    if let Some(repository) = version.repositories.first() {
        return BookLevel::Repository(repository.clone());
    }
    let Some(context) = crate::context::names(&version.contexts)
        .first()
        .map(|name| (*name).to_owned())
    else {
        return BookLevel::System;
    };
    let repositories: Vec<String> = state
        .named(&context)
        .first()
        .and_then(|claim| shown(claim))
        .map(|version| version.repositories.clone())
        .unwrap_or_default();
    context_level(context, &repositories)
}

/// The place of each narrative that the outline's version `outline` holds,
/// by the narrative's name, whatever version of it the outline meant.
pub(crate) fn places(outline: &Version) -> BTreeMap<String, usize> {
    outline
        .proposal
        .narratives
        .iter()
        .enumerate()
        .filter_map(|(at, edge)| edge.split_once('@').map(|(name, _)| (name.to_owned(), at)))
        .collect()
}

/// Whether no version of `claim` stands, waits or gave way to another: a
/// person rejected each, or its author withdrew it, or the claim left force
/// and no version of it waits. The book holds such a narrative only where
/// its outline does.
pub(crate) fn closed(claim: &Claim) -> bool {
    let waits = claim
        .versions
        .iter()
        .any(|version| version.status == Status::Proposed);
    (claim.left_force() && !waits)
        || claim
            .versions
            .iter()
            .all(|version| matches!(version.status, Status::Rejected | Status::Withdrawn))
}

/// The headings of the book that `layout` says, as the rows of the table
/// `book_headings`: those of Part I and of each repository that the outline
/// names no template for, whose repository is empty, then those of each
/// other repository.
pub(crate) fn headings(layout: &Layout) -> Vec<(&str, usize, &Heading)> {
    std::iter::once(None)
        .chain(
            layout
                .repositories
                .iter()
                .filter(|(_, of)| of.template.is_some())
                .map(|(name, _)| Some(name.as_str())),
        )
        .flat_map(|repository| {
            let (_, template) = layout.template_of(repository);
            template
                .headings
                .iter()
                .enumerate()
                .map(move |(at, heading)| (repository.unwrap_or_default(), at, heading))
        })
        .collect()
}

/// The place of a narrative in its level: those that the outline holds
/// under no heading, those under a heading by the heading's place, `under`,
/// those whose heading the level lacks, and those that the outline does not
/// hold; and in each by the outline's place, `at`, then by name.
fn entry_key(
    at: Option<usize>,
    under: Option<usize>,
    entry: &Entry,
) -> (bool, u8, usize, usize, String) {
    let part = match (&entry.heading, &entry.lacks) {
        (None, None) => 0,
        (Some(_), _) => 1,
        (None, Some(_)) => 2,
    };
    (
        at.is_none(),
        part,
        under.unwrap_or(0),
        at.unwrap_or(0),
        entry.narrative.clone(),
    )
}

/// The order of a group: by the outline's first narrative in it, then by
/// its name.
fn group_key(first: Option<usize>, name: &str) -> (bool, usize, String) {
    (first.is_none(), first.unwrap_or(0), name.to_owned())
}

/// The design book of `state`, computed from the outline `outline`, or
/// from the outline of the view `book` where none is named. `state`
/// holds the narratives, the contexts and the outlines of the store, and
/// every note.
pub fn book(state: &State, outline: Option<&str>) -> Book {
    let outline = match outline {
        Some(name) => state
            .named(name)
            .into_iter()
            .find(|claim| claim.kind == Kind::Outline),
        None => book_outline(state),
    };
    let head = outline.and_then(|claim| {
        let version = shown(claim)?;
        Some((claim, version))
    });
    let positions: BTreeMap<String, usize> =
        head.map(|(_, version)| places(version)).unwrap_or_default();
    let layout = head.and_then(|(_, version)| state.layout(version));
    let titles = layout.map(Layout::titles).unwrap_or_default();
    // Each narrative with its place in the outline and the place of its
    // heading in its level's template.
    type InLevel = (Option<usize>, Option<usize>, Entry);
    let mut placed: BTreeMap<BookLevel, Vec<InLevel>> = BTreeMap::new();
    for claim in state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Narrative)
    {
        let Some(version) = shown(claim) else {
            continue;
        };
        let position = positions.get(&claim.name).copied();
        if position.is_none() && closed(claim) {
            continue;
        }
        let entry = Entry {
            narrative: claim.name.clone(),
            version: version.proposal.version.clone(),
            title: version.proposal.statement.clone(),
            status: version.status.as_str(),
            open_notes: state.open_notes(&claim.name).len(),
            held: position.is_some(),
            heading: None,
            lacks: None,
        };
        let level = level(state, version);
        let title = titles
            .get(claim.name.as_str())
            .filter(|_| position.is_some());
        let under = title
            .zip(layout)
            .and_then(|(title, layout)| layout.template_of(level.repository()).1.place(title));
        let entry = entry.under(title.map(|title| (*title).to_owned()), under.is_some());
        placed
            .entry(level)
            .or_default()
            .push((position, under, entry));
    }
    let mut first: BTreeMap<BookLevel, Option<usize>> = BTreeMap::new();
    let mut levels: BTreeMap<BookLevel, Vec<Entry>> = BTreeMap::new();
    for (level, mut entries) in placed {
        entries.sort_by_key(|(at, under, entry)| entry_key(*at, *under, entry));
        first.insert(
            level.clone(),
            entries.iter().filter_map(|(at, _, _)| *at).min(),
        );
        levels.insert(
            level,
            entries.into_iter().map(|(_, _, entry)| entry).collect(),
        );
    }
    let earliest = |a: Option<usize>, b: Option<usize>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let mut system = System::default();
    let mut system_sections: Vec<(Option<usize>, Section)> = Vec::new();
    let mut chapters: BTreeMap<String, (Option<usize>, Chapter)> = BTreeMap::new();
    for (level, narratives) in levels {
        let at = first.get(&level).copied().flatten();
        match level {
            BookLevel::System => system.narratives = narratives,
            BookLevel::SystemSection(context) => {
                system_sections.push((
                    at,
                    Section {
                        context,
                        narratives,
                    },
                ));
            }
            BookLevel::Repository(repository) => {
                let (chapter_at, chapter) = chapters
                    .entry(repository.clone())
                    .or_insert_with(|| (None, empty_chapter(&repository)));
                *chapter_at = earliest(*chapter_at, at);
                chapter.narratives = narratives;
            }
            BookLevel::RepositorySection(repository, context) => {
                let (chapter_at, chapter) = chapters
                    .entry(repository.clone())
                    .or_insert_with(|| (None, empty_chapter(&repository)));
                *chapter_at = earliest(*chapter_at, at);
                chapter.sections.push(Section {
                    context,
                    narratives,
                });
            }
        }
    }
    system.sections = in_order(system_sections, |section| &section.context);
    let chapters: Vec<(Option<usize>, Chapter)> = chapters
        .into_values()
        .map(|(at, mut chapter)| {
            let sections = std::mem::take(&mut chapter.sections)
                .into_iter()
                .map(|section| (first_held(&section.narratives, &positions), section))
                .collect();
            chapter.sections = in_order(sections, |section| &section.context);
            (at, chapter)
        })
        .collect();
    Book {
        outline: head.map(|(claim, version)| Head {
            name: claim.name.clone(),
            version: version.proposal.version.clone(),
            status: version.status.as_str(),
            title: version.proposal.statement.clone(),
            body: version.proposal.body.clone(),
        }),
        system,
        repositories: in_order(chapters, |chapter| &chapter.repository),
    }
}

/// Adds `entry` to the section of `context` that ends `sections`, or to a
/// new section of it.
fn push_section(sections: &mut Vec<Section>, context: &str, entry: Entry) {
    if sections
        .last()
        .is_none_or(|section| section.context != context)
    {
        sections.push(Section {
            context: context.to_owned(),
            narratives: Vec::new(),
        });
    }
    sections
        .last_mut()
        .expect("a section")
        .narratives
        .push(entry);
}

fn empty_chapter(repository: &str) -> Chapter {
    Chapter {
        repository: repository.to_owned(),
        narratives: Vec::new(),
        sections: Vec::new(),
    }
}

/// The outline's first position among `entries`.
fn first_held(entries: &[Entry], positions: &BTreeMap<String, usize>) -> Option<usize> {
    entries
        .iter()
        .filter_map(|entry| positions.get(&entry.narrative).copied())
        .min()
}

/// `groups` by the outline's first narrative in each, then by name.
fn in_order<T>(mut groups: Vec<(Option<usize>, T)>, name: impl Fn(&T) -> &String) -> Vec<T> {
    groups.sort_by_key(|(a, x)| group_key(*a, name(x)));
    groups.into_iter().map(|(_, group)| group).collect()
}

/// The design book as the table `book` of `db` keeps it.
pub fn kept(db: &dyn Db) -> Result<Book, Failure> {
    Ok(Book::of_rows(kept_rows(db)?))
}

/// The place of the heading of a row of `book` in the template of its
/// chapter: null where the outline lists the narrative under none, or under
/// one that the template lacks.
macro_rules! under {
    () => {
        "(SELECT headings.position FROM book_headings AS headings \
         WHERE headings.title = book.heading AND headings.repository = \
         CASE WHEN EXISTS (SELECT 1 FROM book_headings AS own \
         WHERE own.repository = book.chapter) THEN book.chapter ELSE '' END)"
    };
}

/// The order of the book over the rows of the table `book`, for any reader
/// of them: the outline's row, Part I and then Part II; the chapters, and
/// inside each the narratives of no section and then the sections, each by
/// the first place that the outline gives a narrative in it, then by name,
/// those with no such place last. Inside a level, the narratives under no
/// heading, then those under each heading in the order of the level's
/// template, then those whose heading the template lacks, each by its place,
/// and last by name those that the outline does not hold.
pub const BOOK_ORDER: &str = concat!(
    "part <> 'outline', part <> 'system', \
     MIN(place) OVER (PARTITION BY part, chapter) IS NULL, \
     MIN(place) OVER (PARTITION BY part, chapter), chapter, section <> '', \
     MIN(place) OVER (PARTITION BY part, chapter, section) IS NULL, \
     MIN(place) OVER (PARTITION BY part, chapter, section), section, \
     place IS NULL, heading IS NOT NULL, ",
    under!(),
    " IS NULL, ",
    under!(),
    ", place, name"
);

/// The rows that the table `book` of `db` holds, in the book's order.
fn kept_rows(db: &dyn Db) -> Result<Vec<Placed>, Failure> {
    let rows = db.rows(
        &format!(
            "SELECT part, chapter, section, name, version, title, status, open_notes, place, \
             body, heading, {} IS NOT NULL AS under FROM book ORDER BY {BOOK_ORDER}",
            under!()
        ),
        &[],
    )?;
    let mut placed = Vec::with_capacity(rows.len());
    for row in rows {
        let status: String = row.get(6)?;
        placed.push(Placed {
            part: row.get(0)?,
            chapter: row.get(1)?,
            section: row.get(2)?,
            name: row.get(3)?,
            version: row.get(4)?,
            title: row.get(5)?,
            status: Status::from_name(&status)
                .ok_or_else(|| Failure::not_run(format!("the book holds no status {status}")))?
                .as_str(),
            open_notes: usize::try_from(row.get::<u64>(7)?).unwrap_or(0),
            place: row.get::<Option<u64>>(8)?.map(|place| place as usize),
            body: row.get(9)?,
            heading: row.get(10)?,
            there: row.get(11)?,
        });
    }
    Ok(placed)
}

/// The design book of the tables of `db`, from the outline `outline`:
/// the book that the table `book` keeps where no outline is named or the
/// named one is its own; else the book of that outline, computed from the
/// tables. None where the tables hold no outline of that name.
pub fn book_of(db: &dyn Db, outline: Option<&str>) -> Result<Option<Book>, Failure> {
    let kept = kept(db)?;
    let Some(name) = outline else {
        return Ok(Some(kept));
    };
    if kept.outline.as_ref().is_some_and(|head| head.name == name) {
        return Ok(Some(kept));
    }
    let state = tables::view_state(db)?;
    let is_outline = state
        .named(name)
        .iter()
        .any(|claim| claim.kind == Kind::Outline);
    Ok(is_outline.then(|| book(&state, Some(name))))
}

/// A row of the design book as the store's table `book` keeps it: the
/// outline's, or a narrative's, with its part, its chapter and its section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// `outline` for the outline's row, `system` for Part I, and
    /// `repositories` for Part II.
    pub part: String,
    /// The repository of a chapter of Part II, else empty.
    pub chapter: String,
    /// The context of a section, else empty.
    pub section: String,
    /// The narrative's name, or the outline's.
    pub name: String,
    /// Its shown version.
    pub version: String,
    /// Its title.
    pub title: String,
    /// The shown version's status.
    pub status: &'static str,
    /// The count of its open notes.
    pub open_notes: usize,
    /// Its place among the narratives that the outline holds; none where the
    /// outline does not hold it, and for the outline.
    pub place: Option<usize>,
    /// The fingerprint of the outline's body.
    pub body: Option<String>,
    /// The heading that the outline lists the narrative under.
    pub heading: Option<String>,
    /// Whether the template of its level has that heading.
    pub there: bool,
}

/// The part of the outline's row of the book.
pub(crate) const OUTLINE: &str = "outline";

/// The part of Part I's rows.
const SYSTEM: &str = "system";

/// The part of Part II's rows.
const REPOSITORIES: &str = "repositories";

/// The rows of the design book of `state`, which holds each narrative,
/// context and outline of the store and every note, in the book's order,
/// computed anew from them: what the table `book` holds after every event,
/// to which boom's tests hold it.
pub fn book_rows(state: &State) -> Vec<Placed> {
    let places = book_outline(state)
        .and_then(shown)
        .map(places)
        .unwrap_or_default();
    book(state, None).rows(&places)
}

impl Book {
    /// The book's rows: its outline's, then each narrative in the book's
    /// order, with its place in `places`, those of the outline.
    fn rows(&self, places: &BTreeMap<String, usize>) -> Vec<Placed> {
        let entry = |part: &str, chapter: &str, section: &str, entry: &Entry| Placed {
            part: part.to_owned(),
            chapter: chapter.to_owned(),
            section: section.to_owned(),
            name: entry.narrative.clone(),
            version: entry.version.clone(),
            title: entry.title.clone(),
            status: entry.status,
            open_notes: entry.open_notes,
            place: places.get(&entry.narrative).copied(),
            body: None,
            heading: entry.heading.clone().or_else(|| entry.lacks.clone()),
            there: entry.heading.is_some(),
        };
        let mut rows = Vec::new();
        if let Some(head) = &self.outline {
            rows.push(Placed {
                part: OUTLINE.to_owned(),
                chapter: String::new(),
                section: String::new(),
                name: head.name.clone(),
                version: head.version.clone(),
                title: head.title.clone(),
                status: head.status,
                open_notes: 0,
                place: None,
                body: head.body.clone(),
                heading: None,
                there: false,
            });
        }
        for narrative in &self.system.narratives {
            rows.push(entry(SYSTEM, "", "", narrative));
        }
        for section in &self.system.sections {
            for narrative in &section.narratives {
                rows.push(entry(SYSTEM, "", &section.context, narrative));
            }
        }
        for chapter in &self.repositories {
            for narrative in &chapter.narratives {
                rows.push(entry(REPOSITORIES, &chapter.repository, "", narrative));
            }
            for section in &chapter.sections {
                for narrative in &section.narratives {
                    rows.push(entry(
                        REPOSITORIES,
                        &chapter.repository,
                        &section.context,
                        narrative,
                    ));
                }
            }
        }
        rows
    }

    /// The book that `rows`, in order, keep.
    fn of_rows(rows: Vec<Placed>) -> Book {
        let mut book = Book {
            outline: None,
            system: System::default(),
            repositories: Vec::new(),
        };
        for row in rows {
            let entry = Entry {
                narrative: row.name.clone(),
                version: row.version.clone(),
                title: row.title.clone(),
                status: row.status,
                open_notes: row.open_notes,
                held: row.place.is_some(),
                heading: None,
                lacks: None,
            }
            .under(row.heading, row.there);
            match row.part.as_str() {
                OUTLINE => {
                    book.outline = Some(Head {
                        name: row.name,
                        version: row.version,
                        status: row.status,
                        title: row.title,
                        body: row.body,
                    });
                }
                SYSTEM if row.section.is_empty() => book.system.narratives.push(entry),
                SYSTEM => push_section(&mut book.system.sections, &row.section, entry),
                _ => {
                    if book
                        .repositories
                        .last()
                        .is_none_or(|chapter| chapter.repository != row.chapter)
                    {
                        book.repositories.push(empty_chapter(&row.chapter));
                    }
                    let chapter = book.repositories.last_mut().expect("a chapter");
                    if row.section.is_empty() {
                        chapter.narratives.push(entry);
                    } else {
                        push_section(&mut chapter.sections, &row.section, entry);
                    }
                }
            }
        }
        book
    }
}

impl Book {
    /// Each narrative in the book's order: Part I, then each chapter of
    /// Part II, each level before its sections.
    pub fn order(&self) -> Vec<&Entry> {
        let mut order: Vec<&Entry> = self.system.narratives.iter().collect();
        for section in &self.system.sections {
            order.extend(&section.narratives);
        }
        for chapter in &self.repositories {
            order.extend(&chapter.narratives);
            for section in &chapter.sections {
                order.extend(&section.narratives);
            }
        }
        order
    }

    /// The narratives that bind the whole system, or `repository`, in the
    /// book's order, with none of a context's.
    pub fn level(&self, repository: Option<&str>) -> &[Entry] {
        match repository {
            None => &self.system.narratives,
            Some(name) => self
                .repositories
                .iter()
                .find(|chapter| chapter.repository == name)
                .map_or(&[], |chapter| &chapter.narratives),
        }
    }

    /// Each narrative of the book that the outline does not hold, in the
    /// book's order.
    pub fn unheld(&self) -> Vec<&Entry> {
        self.order()
            .into_iter()
            .filter(|entry| !entry.held)
            .collect()
    }

    /// The book in words: its outline, then each part, chapter and
    /// section, and each narrative as `<name>@<version>` with its status.
    pub fn words(&self) -> String {
        let mut words = match &self.outline {
            Some(head) => format!(
                "book: {}, outline {}@{} {}\n",
                head.title, head.name, head.version, head.status
            ),
            None => "book: no outline of the view book; propose one with boom propose outline <name> \"<title>\" --view book --narrative <name>\n".to_owned(),
        };
        let entries = |words: &mut String, entries: &[Entry], indent: &str| {
            for (heading, group) in by_heading(entries) {
                let mut indent = indent.to_owned();
                if let Some(title) = heading {
                    words.push_str(&format!("{indent}{title}:\n"));
                    indent.push_str("  ");
                }
                for entry in group {
                    words.push_str(&format!(
                        "{indent}{}@{} {}",
                        entry.narrative, entry.version, entry.status
                    ));
                    if let Some(mark) = entry.mark() {
                        words.push_str(&format!(", {mark}"));
                    }
                    words.push('\n');
                }
            }
        };
        words.push_str(PART_I);
        words.push('\n');
        entries(&mut words, &self.system.narratives, "  ");
        for section in &self.system.sections {
            words.push_str(&format!("  {}\n", section.context));
            entries(&mut words, &section.narratives, "    ");
        }
        words.push_str(PART_II);
        words.push('\n');
        for chapter in &self.repositories {
            words.push_str(&format!("  {}\n", chapter.repository));
            entries(&mut words, &chapter.narratives, "    ");
            for section in &chapter.sections {
                words.push_str(&format!("    {}\n", section.context));
                entries(&mut words, &section.narratives, "      ");
            }
        }
        let unheld = self.unheld();
        if !unheld.is_empty() {
            let names: Vec<&str> = unheld
                .iter()
                .map(|entry| entry.narrative.as_str())
                .collect();
            words.push_str(&format!("not held: {}\n", names.join(", ")));
        }
        words
    }
}

// The claims' views: the levels of the book, each with the claims of
// some kinds that bind it.

/// A level of the claims' views: the whole system, a repository, or a
/// context under a repository of its globs.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimLevel {
    /// The whole system.
    System,
    /// A repository.
    Repository(String),
    /// A context, under one repository of its globs: the repository, then
    /// the context.
    Context(String, String),
}

impl ClaimLevel {
    /// Its id in a page and in the filter `level`: `system`,
    /// `<repository>` or `<repository>/<context>`.
    pub fn id(&self) -> String {
        match self {
            ClaimLevel::System => "system".to_owned(),
            ClaimLevel::Repository(repository) => repository.clone(),
            ClaimLevel::Context(repository, context) => format!("{repository}/{context}"),
        }
    }

    /// Its repository, where it has one.
    pub fn repository(&self) -> Option<&str> {
        match self {
            ClaimLevel::System => None,
            ClaimLevel::Repository(repository) | ClaimLevel::Context(repository, _) => {
                Some(repository)
            }
        }
    }
}

/// A claim and one of its versions.
pub type Held<'a> = (&'a Claim, &'a Version);

/// A level and the claims that bind it: its accepted versions, and its
/// proposed versions, each in the order of the claims' names.
#[derive(Debug, Clone)]
pub struct LevelClaims<'a> {
    /// The level.
    pub level: ClaimLevel,
    /// The accepted globs of a context's level; none for another.
    pub globs: Vec<String>,
    /// The accepted versions that bind it.
    pub accepted: Vec<Held<'a>>,
    /// The proposed versions that bind it.
    pub proposed: Vec<Held<'a>>,
}

/// The repositories of a context, from its accepted version, else its
/// newest, and the globs of its accepted version.
fn context_of(claim: &Claim) -> (Vec<String>, Vec<String>) {
    let repositories = shown(claim)
        .map(|version| version.repositories.clone())
        .unwrap_or_default();
    let globs = claim
        .standing
        .as_deref()
        .and_then(|standing| claim.version(standing))
        .map(|version| version.proposal.paths.clone())
        .unwrap_or_default();
    (repositories, globs)
}

/// The levels that a version binds, one that names `repositories` and
/// `contexts`, each context `<name>@<version>`: each repository, and each
/// context under each repository that `of` gives for it, its shown
/// version's; the whole system where the version names neither, or a
/// context of no repository. [`claim_levels`] and the rows of
/// `level_claims` both take it.
pub(crate) fn binds_at<'a>(
    repositories: &[String],
    contexts: &[String],
    of: impl Fn(&str) -> Option<&'a [String]>,
) -> BTreeSet<ClaimLevel> {
    let mut found: BTreeSet<ClaimLevel> = repositories
        .iter()
        .map(|repository| ClaimLevel::Repository(repository.clone()))
        .collect();
    for context in crate::context::names(contexts) {
        match of(context) {
            Some(of) if !of.is_empty() => found.extend(
                of.iter()
                    .map(|repository| ClaimLevel::Context(repository.clone(), context.to_owned())),
            ),
            _ => {
                found.insert(ClaimLevel::System);
            }
        }
    }
    if found.is_empty() {
        found.insert(ClaimLevel::System);
    }
    found
}

/// The levels of the claims' views of `state`: the whole system, then
/// each repository of `repositories`, of a version or of a context, by
/// name, each followed by its contexts by name; each with the accepted
/// and the proposed versions of `kinds` that bind it. A version binds
/// each repository it names and each context it names, under each
/// repository of that context, and the whole system where it names
/// neither, or a context of no repository.
pub fn claim_levels<'a>(
    state: &'a State,
    kinds: &[Kind],
    repositories: &[String],
) -> Vec<LevelClaims<'a>> {
    let contexts: BTreeMap<&str, (Vec<String>, Vec<String>)> = state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Context && shown(claim).is_some())
        .map(|claim| (claim.name.as_str(), context_of(claim)))
        .collect();
    let mut named: BTreeSet<String> = repositories.iter().cloned().collect();
    for claim in state.claims.values() {
        for version in &claim.versions {
            named.extend(version.repositories.iter().cloned());
        }
    }
    for (found, _) in contexts.values() {
        named.extend(found.iter().cloned());
    }
    let mut levels = vec![LevelClaims {
        level: ClaimLevel::System,
        globs: Vec::new(),
        accepted: Vec::new(),
        proposed: Vec::new(),
    }];
    for repository in &named {
        levels.push(LevelClaims {
            level: ClaimLevel::Repository(repository.clone()),
            globs: Vec::new(),
            accepted: Vec::new(),
            proposed: Vec::new(),
        });
        for (context, (of, globs)) in &contexts {
            if of.contains(repository) {
                levels.push(LevelClaims {
                    level: ClaimLevel::Context(repository.clone(), (*context).to_owned()),
                    globs: globs.clone(),
                    accepted: Vec::new(),
                    proposed: Vec::new(),
                });
            }
        }
    }
    let at: BTreeMap<ClaimLevel, usize> = levels
        .iter()
        .enumerate()
        .map(|(place, level)| (level.level.clone(), place))
        .collect();
    let places = |version: &Version| -> Vec<usize> {
        binds_at(&version.repositories, &version.contexts, |context| {
            contexts.get(context).map(|(of, _)| of.as_slice())
        })
        .iter()
        .filter_map(|level| at.get(level).copied())
        .collect()
    };
    for claim in state
        .claims
        .values()
        .filter(|claim| kinds.contains(&claim.kind))
    {
        if let Some(version) = claim
            .standing
            .as_deref()
            .and_then(|standing| claim.version(standing))
        {
            for place in places(version) {
                levels[place].accepted.push((claim, version));
            }
        }
        for version in claim
            .versions
            .iter()
            .filter(|version| version.status == Status::Proposed)
        {
            for place in places(version) {
                levels[place].proposed.push((claim, version));
            }
        }
    }
    levels
}

// The levels of the store, each with the claims that bind it, in one form
// for `boom page`, the machine and the WebAssembly module
// (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).

/// The kinds of the claims that a level gives.
pub const LEVEL_KINDS: [Kind; 4] = [
    Kind::Invariant,
    Kind::Decision,
    Kind::Assumption,
    Kind::Term,
];

/// The context of a context's level, at its shown version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelContext {
    /// The context's name.
    pub name: String,
    /// Its accepted version, or its newest where none is accepted.
    pub version: String,
    /// That version's status.
    pub status: &'static str,
    /// That version's statement.
    pub statement: String,
    /// The globs of its accepted version, each `<repository>:<pattern>`
    /// as written; none where no version is accepted.
    pub globs: Vec<String>,
}

/// A version of a claim that binds a level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelClaim {
    /// The claim's name.
    pub claim: String,
    /// Its kind.
    pub kind: Kind,
    /// The version.
    pub version: String,
    /// That version's statement.
    pub statement: String,
    /// The narratives of the design book whose version there includes a
    /// version of the claim, by name.
    pub narratives: Vec<String>,
    /// The count of the notes on any version of the claim that no version
    /// answers.
    pub open_notes: usize,
}

/// A level of the store: the whole system, a repository, or a context
/// under a repository of its globs, with the accepted and the proposed
/// versions of each invariant, decision, assumption and term that bind
/// it, each in the order of the claims' names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    /// The level.
    pub level: ClaimLevel,
    /// The context of a context's level; none for another.
    pub context: Option<LevelContext>,
    /// The accepted versions that bind it.
    pub accepted: Vec<LevelClaim>,
    /// The proposed versions that bind it.
    pub proposed: Vec<LevelClaim>,
}

impl LevelContext {
    /// The context as JSON: its `name`, `version`, `status`, `statement`
    /// and `globs`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "version": self.version,
            "status": self.status,
            "statement": self.statement,
            "globs": self.globs,
        })
    }
}

impl LevelClaim {
    /// The claim as JSON: its `claim`, `kind`, `version`, `statement`,
    /// `narratives` and `open_notes`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "claim": self.claim,
            "kind": self.kind.as_str(),
            "version": self.version,
            "statement": self.statement,
            "narratives": self.narratives,
            "open_notes": self.open_notes,
        })
    }
}

impl Level {
    /// The level as JSON: its `level`, `system`, `<repository>` or
    /// `<repository>/<context>`, its `repository` or null, its `context`
    /// or null, then `accepted` and `proposed`.
    pub fn json(&self) -> serde_json::Value {
        let claims = |list: &[LevelClaim]| list.iter().map(LevelClaim::json).collect::<Vec<_>>();
        serde_json::json!({
            "level": self.level.id(),
            "repository": self.level.repository(),
            "context": self.context.as_ref().map(LevelContext::json),
            "accepted": claims(&self.accepted),
            "proposed": claims(&self.proposed),
        })
    }
}

/// The levels of `state`, as [`claim_levels`] places the invariants, the
/// decisions, the assumptions and the terms with the repositories
/// `repositories`, each claim with the narratives of `book` that include
/// it and the count of its open notes. `state` holds the claims of those
/// kinds, the contexts and the narratives with their versions, and every
/// note.
pub fn levels(state: &State, repositories: &[String], book: &Book) -> Vec<Level> {
    // The narratives of the book that include each claim, by the claim's
    // name, from each narrative's version there.
    let mut including: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for entry in book.order() {
        let Some(version) = state
            .holding(&entry.narrative, &entry.version)
            .filter(|claim| claim.kind == Kind::Narrative)
            .and_then(|claim| claim.version(&entry.version))
        else {
            continue;
        };
        for included in &version.proposal.includes {
            let name = included
                .split_once('@')
                .map_or(included.as_str(), |(name, _)| name);
            let narratives = including.entry(name).or_default();
            if !narratives.contains(&entry.narrative) {
                narratives.push(entry.narrative.clone());
            }
        }
    }
    for narratives in including.values_mut() {
        narratives.sort();
    }
    let level_claim = |(claim, version): &Held<'_>| LevelClaim {
        claim: claim.name.clone(),
        kind: claim.kind,
        version: version.proposal.version.clone(),
        statement: version.proposal.statement.clone(),
        narratives: including
            .get(claim.name.as_str())
            .cloned()
            .unwrap_or_default(),
        open_notes: state.open_notes(&claim.name).len(),
    };
    claim_levels(state, &LEVEL_KINDS, repositories)
        .into_iter()
        .map(|level| {
            let context = match &level.level {
                ClaimLevel::Context(_, name) => state
                    .named(name)
                    .into_iter()
                    .find(|claim| claim.kind == Kind::Context)
                    .and_then(|claim| shown(claim).map(|version| (claim, version)))
                    .map(|(claim, version)| LevelContext {
                        name: claim.name.clone(),
                        version: version.proposal.version.clone(),
                        status: version.status.as_str(),
                        statement: version.proposal.statement.clone(),
                        globs: level.globs.clone(),
                    }),
                _ => None,
            };
            Level {
                context,
                accepted: level.accepted.iter().map(level_claim).collect(),
                proposed: level.proposed.iter().map(level_claim).collect(),
                level: level.level,
            }
        })
        .collect()
}

/// The levels of the tables of `db`, read at the time of the call: the
/// claims that [`tables::levels_state`] reads, the repositories that the
/// table `repositories` registers, and the design book that the table
/// `book` keeps.
pub fn levels_of(db: &dyn Db) -> Result<Vec<Level>, Failure> {
    let state = tables::levels_state(db)?;
    let repositories = tables::repository_names(db)?;
    let book = kept(db)?;
    Ok(levels(&state, &repositories, &book))
}

// The context map, computed anew from every claim, to which boom's tests
// hold the rows that the materializer writes of it.

/// The name of a claim in `<name>@<version>`, and the version.
fn parted(stored: &str) -> (&str, &str) {
    stored.split_once('@').unwrap_or((stored, ""))
}

/// The accepted version of each claim of `state` of the kind `kind`, in
/// the order of the claims' names.
fn accepted(state: &State, kind: Kind) -> Vec<Held<'_>> {
    state
        .claims
        .values()
        .filter(|claim| claim.kind == kind)
        .filter_map(|claim| Some((claim, claim.version(claim.standing.as_deref()?)?)))
        .collect()
}

/// The claim that each of `edges`, each `<name>@<version>`, names, found by
/// the version that it meant.
fn meant<'a>(state: &'a State, edges: &[String]) -> Vec<&'a Claim> {
    edges
        .iter()
        .filter_map(|stored| {
            let (name, version) = parted(stored);
            state.holding(name, version)
        })
        .collect()
}

/// The context map of `state`, with the repositories `repositories` that
/// the store registers: the rows of each table of the map, by the table's
/// name, each row its values in the order of the table's columns, the rows
/// in the order of the table's key. `state` holds every claim whole. No
/// command draws the map: a reader that runs no judge reads the rows that
/// the materializer writes, which are these after every event.
pub fn map(
    state: &State,
    repositories: &[String],
) -> BTreeMap<&'static str, Vec<serde_json::Value>> {
    use serde_json::json;
    use std::collections::BTreeSet;
    // The claims of each kind that a level gives, counted.
    let counts = |level: &LevelClaims<'_>| {
        LEVEL_KINDS.map(|kind| {
            level
                .accepted
                .iter()
                .filter(|(claim, _)| claim.kind == kind)
                .count()
        })
    };
    let levels = claim_levels(state, &LEVEL_KINDS, repositories);
    let contexts = accepted(state, Kind::Context);
    let relationships = accepted(state, Kind::Relationship);
    let narratives = accepted(state, Kind::Narrative);

    let map_repositories = levels
        .iter()
        .filter_map(|level| match &level.level {
            ClaimLevel::Repository(repository) => {
                let [invariants, decisions, assumptions, terms] = counts(level);
                Some(json!([
                    repository,
                    invariants,
                    decisions,
                    assumptions,
                    terms
                ]))
            }
            _ => None,
        })
        .collect();

    // A context of several repositories has a level under each, which give
    // the same claims, so the first of them counts each claim one time.
    let map_contexts = contexts
        .iter()
        .map(|(claim, version)| {
            let [invariants, decisions, assumptions, terms] = levels
                .iter()
                .find(|level| {
                    matches!(&level.level, ClaimLevel::Context(_, name) if *name == claim.name)
                })
                .map(counts)
                .unwrap_or_default();
            json!([
                claim.name,
                version.proposal.version,
                version.proposal.statement,
                tables::to_json(&version.repositories),
                invariants,
                decisions,
                assumptions,
                terms,
            ])
        })
        .collect();

    // Whether an accepted narrative includes `claim`, at any version.
    let included = |claim: &Claim| {
        narratives.iter().any(|(_, version)| {
            meant(state, &version.proposal.includes)
                .iter()
                .any(|held| held.key() == claim.key())
        })
    };
    let mut map_relationships = Vec::new();
    let mut map_claims = Vec::new();
    let mut map_terms = Vec::new();
    for (claim, version) in &relationships {
        let Some(relationship) = &version.proposal.relationship else {
            continue;
        };
        let names = relationship.context_names();
        let [first_roles, second_roles] = relationship.role_names();
        map_relationships.push(json!([
            claim.name,
            version.proposal.version,
            version.proposal.statement,
            relationship.pattern.as_str(),
            relationship.pattern.words(),
            relationship.line(),
            names.first(),
            names.get(1),
            i64::from(relationship.pattern.joins_equals()),
            tables::to_json(&first_roles),
            tables::to_json(&second_roles),
        ]));
        for (position, stored) in version.proposal.source.iter().enumerate() {
            let (name, version) = parted(stored);
            let Some(source) = state.holding(name, version) else {
                continue;
            };
            map_claims.push(json!([
                claim.name,
                position,
                name,
                version,
                source.kind.as_str(),
                source
                    .version(version)
                    .map(|version| &version.proposal.statement),
                i64::from(included(source)),
            ]));
        }
        for (position, crossing) in relationship.terms.iter().enumerate() {
            let (name, version) = parted(&crossing.term);
            let Some(term) = state
                .holding(name, version)
                .and_then(|term| term.version(version))
            else {
                continue;
            };
            map_terms.push(json!([
                claim.name,
                position,
                name,
                version,
                term.proposal.statement,
                parted(&crossing.context).0,
            ]));
        }
    }

    // What each accepted narrative crosses: the name, the narrative, the
    // kind of what it crosses, and the narrative's version and title.
    let mut crossings: BTreeSet<(&str, &str, &str, &str, &str)> = BTreeSet::new();
    for (narrative, version) in &narratives {
        let mut crosses = |name, kind: Kind| {
            crossings.insert((
                name,
                narrative.name.as_str(),
                kind.as_str(),
                version.proposal.version.as_str(),
                version.proposal.statement.as_str(),
            ));
        };
        let includes = meant(state, &version.proposal.includes);
        let mut of_contexts: BTreeSet<&str> = crate::context::names(&version.contexts)
            .into_iter()
            .collect();
        for claim in &includes {
            let Some(stands) = claim
                .standing
                .as_deref()
                .and_then(|standing| claim.version(standing))
            else {
                continue;
            };
            of_contexts.extend(crate::context::names(&stands.contexts));
            if claim.kind == Kind::Context {
                of_contexts.insert(&claim.name);
            }
            if let Some(relationship) = &stands.proposal.relationship {
                of_contexts.extend(relationship.context_names());
            }
        }
        for (context, _) in &contexts {
            if of_contexts.contains(context.name.as_str()) {
                crosses(context.name.as_str(), Kind::Context);
            }
        }
        for (relationship, accepted) in &relationships {
            let sources = meant(state, &accepted.proposal.source);
            if includes.iter().any(|claim| {
                claim.key() == relationship.key()
                    || sources.iter().any(|source| source.key() == claim.key())
            }) {
                crosses(relationship.name.as_str(), Kind::Relationship);
            }
        }
    }
    let map_narratives = crossings
        .into_iter()
        .map(|(crossed, narrative, kind, version, title)| {
            json!([crossed, narrative, kind, version, title])
        })
        .collect();

    BTreeMap::from([
        ("map_repositories", map_repositories),
        ("map_contexts", map_contexts),
        ("map_relationships", map_relationships),
        ("map_claims", map_claims),
        ("map_terms", map_terms),
        ("map_narratives", map_narratives),
    ])
}

/// A version that names a claim with `--source` or `--changes`.
#[derive(Debug, Clone)]
pub struct Naming<'a> {
    /// The claim whose version names it.
    pub claim: &'a Claim,
    /// That version, accepted or proposed.
    pub version: &'a Version,
    /// The edge: `source` or `changes`.
    pub edge: &'static str,
    /// The version of the named claim that the edge meant.
    pub meant: String,
}

/// Each accepted or proposed version of `state` that names the claim
/// `name` with `--source` or `--changes`, with the version meant, in the
/// order of the claims' names, then their versions.
pub fn naming<'a>(state: &'a State, name: &str) -> Vec<Naming<'a>> {
    let mut found = Vec::new();
    for claim in state.claims.values() {
        for version in claim
            .versions
            .iter()
            .filter(|version| matches!(version.status, Status::Accepted | Status::Proposed))
        {
            let edges = version
                .proposal
                .source
                .iter()
                .map(|edge| ("source", edge))
                .chain(
                    version
                        .proposal
                        .changes
                        .iter()
                        .map(|edge| ("changes", edge)),
                );
            for (edge, target) in edges {
                if let Some((named, meant)) = target.split_once('@') {
                    if named == name {
                        found.push(Naming {
                            claim,
                            version,
                            edge,
                            meant: meant.to_owned(),
                        });
                    }
                }
            }
        }
    }
    found
}
