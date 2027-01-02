//! `boom outline`: what an agent reads before it writes a page of the whole
//! system or of a repository
//! (a-views-outline-is-a-claim-and-its-levels-come-from-the-view).
//!
//! It gives the headings of the level's template with their descriptions,
//! the accepted pages of that level under each, which sections those pages
//! cover, and the instructions, Boom's own first. It reads the layout of
//! the version of the outline that the design book shows, so the command
//! and the page read one text.

use serde_json::{json, Value};

use crate::binds;
use crate::db::Db;
use crate::judge::Status;
use crate::layout::Layout;
use crate::view::{self, Entry, Head};
use crate::{narrative, store, Failure};

/// A heading of the level's template, with what stands under it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Under {
    title: String,
    description: String,
    /// Each section, and whether an accepted page of the level under the
    /// heading has it as a Markdown heading of the same words.
    sections: Vec<(String, bool)>,
    /// The accepted pages of the level under the heading, each
    /// `<name>@<version>`, in the book's order.
    pages: Vec<String>,
}

/// The outline of one level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    /// The outline that the design book shows; none where the store has
    /// none.
    outline: Option<Head>,
    /// The repository; none for the whole system.
    repository: Option<String>,
    /// The name of the level's template.
    template: String,
    /// The texts for the agent, Boom's own first.
    instructions: Vec<String>,
    /// The headings of the template, in its order.
    headings: Vec<Under>,
}

/// Reads the outline of `repository`, or of the whole system where none is
/// named, from the tables of `conn`.
pub fn read(conn: &dyn Db, repository: Option<&str>) -> Result<Outline, Failure> {
    let book = view::kept(conn)?;
    let text = store::body_text(
        conn,
        book.outline.as_ref().and_then(|head| head.body.as_deref()),
    )?;
    // A body of an earlier rule set that is no layout names no template.
    let layout = text
        .and_then(|text| Layout::read(&text).ok())
        .unwrap_or_default();
    let (name, template) = layout.template_of(repository);
    let accepted: Vec<&Entry> = book
        .level(repository)
        .iter()
        .filter(|entry| entry.status == Status::Accepted.as_str())
        .collect();
    let mut headings = Vec::with_capacity(template.headings.len());
    for heading in &template.headings {
        let pages: Vec<&Entry> = accepted
            .iter()
            .copied()
            .filter(|entry| entry.heading.as_deref() == Some(heading.title.as_str()))
            .collect();
        // Only a section asks for a page's body.
        let mut covered = Vec::new();
        if !heading.sections.is_empty() {
            for page in &pages {
                covered.extend(headings_of(conn, page)?);
            }
        }
        headings.push(Under {
            title: heading.title.clone(),
            description: heading.description.clone(),
            sections: heading
                .sections
                .iter()
                .map(|section| {
                    let has = covered.contains(&narrative::one_space(section));
                    (section.clone(), has)
                })
                .collect(),
            pages: pages
                .iter()
                .map(|page| format!("{}@{}", page.narrative, page.version))
                .collect(),
        });
    }
    Ok(Outline {
        template: name.to_owned(),
        instructions: layout
            .instructions_of(repository)
            .into_iter()
            .map(str::to_owned)
            .collect(),
        headings,
        repository: repository.map(str::to_owned),
        outline: book.outline,
    })
}

/// The words of each Markdown heading of the version that `page` shows.
fn headings_of(conn: &dyn Db, page: &Entry) -> Result<Vec<String>, Failure> {
    let body: Option<String> = conn
        .row(
            "SELECT body FROM versions WHERE name = ? AND version = ?",
            &binds![&page.narrative, &page.version],
        )?
        .map(|row| row.get(0))
        .transpose()?
        .flatten();
    let text = store::body_text(conn, body.as_deref())?.unwrap_or_default();
    Ok(narrative::paragraphs(&text)
        .iter()
        .filter(|paragraph| paragraph.kind == "heading")
        .map(narrative::Paragraph::words)
        .collect())
}

impl Outline {
    /// The outline in words.
    pub fn words(&self) -> String {
        let of = self.repository.as_deref().unwrap_or("the whole system");
        let from = match &self.outline {
            Some(head) => format!("outline {}@{} {}", head.name, head.version, head.status),
            None => "no outline of the view book".to_owned(),
        };
        let mut words = format!("The pages of {of}: template {}, {from}\n", self.template);
        for text in &self.instructions {
            words.push_str(&format!("\n{}\n", text.trim_end()));
        }
        for heading in &self.headings {
            words.push_str(&format!("\n{}: {}\n", heading.title, heading.description));
            if heading.pages.is_empty() {
                words.push_str("  no accepted page\n");
            }
            for page in &heading.pages {
                words.push_str(&format!("  page: {page}\n"));
            }
            for (section, covered) in &heading.sections {
                let mark = if *covered {
                    ""
                } else {
                    ", which no page covers"
                };
                words.push_str(&format!("  section: {section}{mark}\n"));
            }
        }
        words
    }

    /// The same as one JSON object, `boom-outline/1`.
    pub fn json(&self) -> Value {
        let headings: Vec<Value> = self
            .headings
            .iter()
            .map(|heading| {
                let sections: Vec<Value> = heading
                    .sections
                    .iter()
                    .map(|(title, covered)| json!({"title": title, "covered": covered}))
                    .collect();
                json!({
                    "title": heading.title,
                    "description": heading.description,
                    "sections": sections,
                    "pages": heading.pages,
                })
            })
            .collect();
        json!({
            "format": "boom-outline/1",
            "outline": self
                .outline
                .as_ref()
                .map(|head| format!("{}@{}", head.name, head.version)),
            "level": match &self.repository {
                Some(repository) => json!({"repository": repository}),
                None => json!({"system": true}),
            },
            "template": self.template,
            "instructions": self.instructions,
            "headings": headings,
        })
    }
}
