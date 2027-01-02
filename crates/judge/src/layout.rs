//! The text of an outline: the one reader of it, which the judge, the
//! command, the page and the WebAssembly module share
//! (a-views-outline-is-a-claim-and-its-levels-come-from-the-view).
//!
//! The body of an outline's version is one TOML text. It defines
//! templates, each a named list of headings, names one for the drive and
//! one for a repository, and lists narratives under the title of a
//! heading. [`Layout::read`] refuses each fault that the text alone shows
//! and names its line; [`Layout::check`] refuses what only the entry and
//! the store show.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::LazyLock;

use toml::de::{DeString, DeTable, DeValue};
use toml::Spanned;

use crate::claim;

/// The name of Boom's own template, which no outline defines.
pub const BOOM: &str = "boom";

/// What Boom tells the agent that writes a page, before each text of the
/// outline.
pub const INSTRUCTIONS: &str = "Write for a reader who opens the book at your page. In the first two sentences, say what the thing is and what it does for them. Before you write a new page, look for the page that has the subject already, and amend that one. Put the page under the heading whose description fits it. Cover a section with a Markdown heading of the same words. Show a design with a diagram, and a setting or a command with a real example. The skill writing-narratives says the rest.";

/// A heading of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    /// Its title, which `[pages]` lists narratives under.
    pub title: String,
    /// Which pages belong under it.
    pub description: String,
    /// The parts that its pages cover together.
    pub sections: Vec<String>,
}

/// A named list of headings, in their order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// Its text for the agent that writes a page.
    pub instructions: Option<String>,
    /// Its headings, one at least.
    pub headings: Vec<Heading>,
}

impl Template {
    /// The place of the heading `title` among its headings.
    pub fn place(&self, title: &str) -> Option<usize> {
        self.headings
            .iter()
            .position(|heading| heading.title == title)
    }
}

/// Boom's own template. A release of Boom renames and removes none of its
/// headings.
static BOOMS: LazyLock<Template> = LazyLock::new(|| {
    Template {
    instructions: None,
    headings: [
        (
            "Overview",
            "What the system is, or how one thing goes through it from end to end",
        ),
        (
            "Conceptual design",
            "Which things and ideas there are, in a reader's own words. It names no file and no command",
        ),
        (
            "Logical design",
            "Who does what, and what a person writes, types or sees: settings, commands, screens",
        ),
        (
            "Physical design",
            "Where it runs, and what it writes there: computers, processes, stores, keys",
        ),
    ]
    .into_iter()
    .map(|(title, description)| Heading {
        title: title.to_owned(),
        description: description.to_owned(),
        sections: Vec::new(),
    })
    .collect(),
}
});

/// What an outline says of one repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfRepository {
    /// The template of its chapter.
    pub template: Option<String>,
    /// Its text for the agent that writes a page.
    pub instructions: Option<String>,
    /// The line that names it.
    line: usize,
}

/// A narrative that the text lists under a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The narrative's name.
    pub name: String,
    /// The title that it is listed under.
    pub title: String,
    /// The line that lists it.
    line: usize,
}

/// The text of an outline, read. The default is that of an outline with no
/// body: each level takes Boom's own template.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Layout {
    /// The template of the drive.
    pub template: Option<String>,
    /// The text of the outline for the agent that writes a page.
    pub instructions: Option<String>,
    /// What it says of each repository, by name.
    pub repositories: BTreeMap<String, OfRepository>,
    /// The templates that it defines, by name.
    pub templates: BTreeMap<String, Template>,
    /// The narratives that it lists, in the order of the text.
    pub pages: Vec<Page>,
}

impl Layout {
    /// Reads `text`. A refusal names the line, and the key, the title or
    /// the name at fault.
    pub fn read(text: &str) -> Result<Layout, String> {
        let source = Source(text);
        let read = DeTable::parse(text).map_err(|error| {
            let why = format!("it is no TOML: {}", error.message());
            source.refused(&error.span().unwrap_or(0..0), &why)
        })?;
        let mut layout = Layout::default();
        // Each template that the text names, by where it names it: a
        // template can stand after the line that names it.
        let mut named: Vec<(String, Range<usize>)> = Vec::new();
        let mut pages = Vec::new();
        for (key, value) in in_order(read.get_ref()) {
            match key.get_ref().as_ref() {
                "template" => {
                    let name = source.text(value, "template")?;
                    named.push((name.clone(), value.span()));
                    layout.template = Some(name);
                }
                "instructions" => {
                    layout.instructions = Some(source.text(value, "instructions")?);
                }
                "repositories" => {
                    for (key, value) in in_order(source.table(value, "repositories")?) {
                        let (name, of) = source.repository(key, value, &mut named)?;
                        layout.repositories.insert(name, of);
                    }
                }
                "templates" => {
                    for (key, value) in in_order(source.table(value, "templates")?) {
                        let (name, template) = source.template(key, value)?;
                        layout.templates.insert(name, template);
                    }
                }
                "pages" => pages = in_order(source.table(value, "pages")?),
                _ => {
                    return Err(source.unknown(
                        key,
                        "the outline",
                        "template, instructions, repositories, templates and pages",
                    ))
                }
            }
        }
        for (name, span) in &named {
            if name != BOOM && !layout.templates.contains_key(name) {
                return Err(source.refused(
                    span,
                    &format!("nobody defined the template {name}: define it as [templates.{name}], or name boom, Boom's own"),
                ));
            }
        }
        for (key, value) in pages {
            source.pages(key, value, &mut layout)?;
        }
        Ok(layout)
    }

    /// Whether a template of the outline, or Boom's own, has the heading
    /// `title`.
    fn has_heading(&self, title: &str) -> bool {
        self.templates
            .values()
            .chain(std::iter::once(&*BOOMS))
            .any(|template| template.place(title).is_some())
    }

    /// What the text says that the entry's `narratives`, each
    /// `<name>@<version>`, or the store's repositories, by `registered`, do
    /// not bear out: a page that the outline does not hold, and a
    /// repository that is not registered.
    pub fn check(
        &self,
        narratives: &[String],
        registered: impl Fn(&str) -> bool,
    ) -> Result<(), String> {
        for (name, of) in &self.repositories {
            if !registered(name) {
                return Err(at_line(
                    of.line,
                    &format!("the repository {name} is not registered: an owner registers it with boom repo add"),
                ));
            }
        }
        for page in &self.pages {
            let held = narratives.iter().any(|edge| {
                edge.split_once('@')
                    .is_some_and(|(name, _)| name == page.name)
            });
            if !held {
                return Err(at_line(
                    page.line,
                    &format!(
                        "{} stands under {}, and the outline's narratives do not hold it",
                        page.name, page.title
                    ),
                ));
            }
        }
        Ok(())
    }

    /// The template of a level, by its name: the one that the outline names
    /// for `repository`, else the drive's, else Boom's own. The whole
    /// system names no repository.
    pub fn template_of(&self, repository: Option<&str>) -> (&str, &Template) {
        repository
            .and_then(|name| self.repositories.get(name)?.template.as_deref())
            .or(self.template.as_deref())
            .and_then(|name| {
                let (name, template) = self.templates.get_key_value(name)?;
                Some((name.as_str(), template))
            })
            .unwrap_or((BOOM, &BOOMS))
    }

    /// The texts for the agent that writes a page of a level: Boom's own,
    /// the outline's, its template's and its repository's.
    pub fn instructions_of(&self, repository: Option<&str>) -> Vec<&str> {
        let (_, template) = self.template_of(repository);
        let of_repository = repository
            .and_then(|name| self.repositories.get(name))
            .and_then(|of| of.instructions.as_deref());
        std::iter::once(INSTRUCTIONS)
            .chain(self.instructions.as_deref())
            .chain(template.instructions.as_deref())
            .chain(of_repository)
            .collect()
    }

    /// The title that each narrative is listed under, by its name.
    pub fn titles(&self) -> BTreeMap<&str, &str> {
        self.pages
            .iter()
            .map(|page| (page.name.as_str(), page.title.as_str()))
            .collect()
    }
}

type Key<'i> = Spanned<DeString<'i>>;
type Value<'i> = Spanned<DeValue<'i>>;

/// The keys of `table` in the order of the text, whatever order the
/// reader's map keeps.
fn in_order<'a, 'i>(table: &'a DeTable<'i>) -> Vec<(&'a Key<'i>, &'a Value<'i>)> {
    let mut keys: Vec<_> = table.iter().collect();
    keys.sort_by_key(|(key, _)| key.span().start);
    keys
}

fn at_line(line: usize, why: &str) -> String {
    format!("line {line} of the outline's text: {why}")
}

/// The line of `text` that holds the byte `at`, counted from 1.
pub(crate) fn line_at(text: &str, at: usize) -> usize {
    let before = &text.as_bytes()[..at.min(text.len())];
    before.iter().filter(|byte| **byte == b'\n').count() + 1
}

/// The text that is read, for the line of each part of it.
struct Source<'t>(&'t str);

impl Source<'_> {
    fn line(&self, span: &Range<usize>) -> usize {
        line_at(self.0, span.start)
    }

    fn refused(&self, span: &Range<usize>, why: &str) -> String {
        at_line(self.line(span), why)
    }

    fn unknown(&self, key: &Key<'_>, of: &str, takes: &str) -> String {
        self.refused(
            &key.span(),
            &format!("{of} has no key {}: it takes {takes}", key.get_ref()),
        )
    }

    fn not(&self, value: &Value<'_>, what: &str, is: &str) -> String {
        self.refused(
            &value.span(),
            &format!("{what} is {is}, and not {}", value.get_ref().type_str()),
        )
    }

    fn text(&self, value: &Value<'_>, what: &str) -> Result<String, String> {
        value
            .get_ref()
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| self.not(value, what, "a text"))
    }

    fn table<'a, 'i>(&self, value: &'a Value<'i>, what: &str) -> Result<&'a DeTable<'i>, String> {
        value
            .get_ref()
            .as_table()
            .ok_or_else(|| self.not(value, what, "a table"))
    }

    fn list<'a, 'i>(&self, value: &'a Value<'i>, what: &str) -> Result<Vec<&'a Value<'i>>, String> {
        value
            .get_ref()
            .as_array()
            .map(|list| list.iter().collect())
            .ok_or_else(|| self.not(value, what, "a list"))
    }

    fn repository(
        &self,
        key: &Key<'_>,
        value: &Value<'_>,
        named: &mut Vec<(String, Range<usize>)>,
    ) -> Result<(String, OfRepository), String> {
        let name = key.get_ref().to_string();
        let what = format!("the repository {name}");
        let mut of = OfRepository {
            template: None,
            instructions: None,
            line: self.line(&key.span()),
        };
        for (key, value) in in_order(self.table(value, &what)?) {
            match key.get_ref().as_ref() {
                "template" => {
                    let template = self.text(value, &format!("the template of {what}"))?;
                    named.push((template.clone(), value.span()));
                    of.template = Some(template);
                }
                "instructions" => {
                    let text = self.text(value, &format!("the instructions of {what}"))?;
                    of.instructions = Some(text);
                }
                _ => return Err(self.unknown(key, &what, "template and instructions")),
            }
        }
        Ok((name, of))
    }

    fn template(&self, key: &Key<'_>, value: &Value<'_>) -> Result<(String, Template), String> {
        let name = key.get_ref().to_string();
        if name == BOOM {
            return Err(self.refused(
                &key.span(),
                "the template boom is Boom's own, and no outline defines it",
            ));
        }
        let what = format!("the template {name}");
        let mut template = Template {
            instructions: None,
            headings: Vec::new(),
        };
        for (key, value) in in_order(self.table(value, &what)?) {
            match key.get_ref().as_ref() {
                "instructions" => {
                    let text = self.text(value, &format!("the instructions of {what}"))?;
                    template.instructions = Some(text);
                }
                "headings" => {
                    for value in self.list(value, &format!("the headings of {what}"))? {
                        let heading = self.heading(value, &what)?;
                        if template.place(&heading.title).is_some() {
                            return Err(self.refused(
                                &value.span(),
                                &format!("{what} has two headings {}", heading.title),
                            ));
                        }
                        template.headings.push(heading);
                    }
                }
                _ => return Err(self.unknown(key, &what, "instructions and headings")),
            }
        }
        if template.headings.is_empty() {
            return Err(self.refused(&key.span(), &format!("{what} has no heading")));
        }
        Ok((name, template))
    }

    fn heading(&self, value: &Value<'_>, of: &str) -> Result<Heading, String> {
        let what = format!("a heading of {of}");
        let mut title = None;
        let mut description = None;
        let mut sections = Vec::new();
        for (key, value) in in_order(self.table(value, &what)?) {
            match key.get_ref().as_ref() {
                "title" => title = Some(self.text(value, &format!("the title of {what}"))?),
                "description" => {
                    description = Some(self.text(value, &format!("the description of {what}"))?);
                }
                "sections" => {
                    for value in self.list(value, &format!("the sections of {what}"))? {
                        sections.push(self.text(value, &format!("a section of {what}"))?);
                    }
                }
                _ => return Err(self.unknown(key, &what, "title, description and sections")),
            }
        }
        let given = |text: Option<String>| text.filter(|text| !text.trim().is_empty());
        let title = given(title)
            .ok_or_else(|| self.refused(&value.span(), &format!("{what} has no title")))?;
        let description = given(description).ok_or_else(|| {
            self.refused(
                &value.span(),
                &format!("the heading {title} of {of} has no description"),
            )
        })?;
        Ok(Heading {
            title,
            description,
            sections,
        })
    }

    /// Reads the narratives listed under the title `key` into `layout`,
    /// whose templates are read.
    fn pages(&self, key: &Key<'_>, value: &Value<'_>, layout: &mut Layout) -> Result<(), String> {
        let title = key.get_ref().as_ref();
        if !layout.has_heading(title) {
            return Err(self.refused(
                &key.span(),
                &format!("no template has the heading {title}, which [pages] names"),
            ));
        }
        for value in self.list(value, &format!("what stands under {title}"))? {
            let name = self.text(value, &format!("a page under {title}"))?;
            if name.contains('@') {
                return Err(self.refused(
                    &value.span(),
                    &format!("{name} names a version: a page stands here by its name alone, and the outline's narratives hold its version"),
                ));
            }
            claim::check_name(&name).map_err(|why| self.refused(&value.span(), &why))?;
            if let Some(before) = layout.pages.iter().find(|page| page.name == name) {
                let why = if before.title == title {
                    format!("{name} stands two times under {title}")
                } else {
                    format!("{name} stands under {} and under {title}", before.title)
                };
                return Err(self.refused(&value.span(), &why));
            }
            layout.pages.push(Page {
                name,
                title: title.to_owned(),
                line: self.line(&value.span()),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Layout, BOOM, INSTRUCTIONS};

    /// The outline of a shop: a template for the drive and one for a
    /// repository, with a text for the agent at each place.
    const SHOP: &str = r#"template = "house"
instructions = "Name each price."

[repositories]
shop-cli = { template = "command-line", instructions = "Show the till." }
shop-api = { instructions = "Show each answer." }

[templates.command-line]
instructions = "Show each command with what it prints."

[[templates.command-line.headings]]
title = "Commands"
description = "What a person types, and what it says when it refuses"
sections = ["Every command", "When it says no"]

[[templates.command-line.headings]]
title = "Overview"
description = "What the tool is"

[[templates.house.headings]]
title = "Overview"
description = "What it is, and who uses it"

[pages]
Overview = ["what-the-shop-sells"]
Commands = ["stocking-the-shop", "closing-the-till"]
"Logical design" = ["who-stocks-the-shop"]
"#;

    fn titles(layout: &Layout, repository: Option<&str>) -> Vec<String> {
        let (_, template) = layout.template_of(repository);
        template
            .headings
            .iter()
            .map(|heading| heading.title.clone())
            .collect()
    }

    /// A template that Boom's own names is the one level's, the drive's is
    /// each other level's, and none merges with another.
    #[test]
    fn a_level_takes_the_nearest_template_whole() {
        let layout = Layout::read(SHOP).unwrap();
        assert_eq!(layout.template_of(Some("shop-cli")).0, "command-line");
        assert_eq!(titles(&layout, Some("shop-cli")), ["Commands", "Overview"]);
        for level in [None, Some("shop-api"), Some("a-repository-it-lacks")] {
            assert_eq!(layout.template_of(level).0, "house");
            assert_eq!(titles(&layout, level), ["Overview"]);
        }
        let booms = [
            "Overview",
            "Conceptual design",
            "Logical design",
            "Physical design",
        ];
        assert_eq!(Layout::default().template_of(None).0, BOOM);
        assert_eq!(titles(&Layout::default(), Some("shop-cli")), booms);
        // `boom` names Boom's own where the drive has another.
        let own = SHOP.replace(
            r#"shop-api = { instructions"#,
            r#"shop-api = { template = "boom", instructions"#,
        );
        let layout = Layout::read(&own).unwrap();
        assert_eq!(titles(&layout, Some("shop-api")), booms);
    }

    /// The four headings of Boom's own template, word for word as the table
    /// of the decision gives them (point 12 of
    /// a-views-outline-is-a-claim-and-its-levels-come-from-the-view): no
    /// release renames or removes one.
    #[test]
    fn booms_own_template_is_the_decisions_table() {
        let table = "\
| Overview | What the system is, or how one thing goes through it from end to end |
| Conceptual design | Which things and ideas there are, in a reader's own words. It names no file and no command |
| Logical design | Who does what, and what a person writes, types or sees: settings, commands, screens |
| Physical design | Where it runs, and what it writes there: computers, processes, stores, keys |
";
        let layout = Layout::default();
        let (name, template) = layout.template_of(None);
        assert_eq!(name, BOOM);
        let rows: String = template
            .headings
            .iter()
            .map(|heading| format!("| {} | {} |\n", heading.title, heading.description))
            .collect();
        assert_eq!(rows, table);
        assert_eq!(template.instructions, None);
        assert!(template
            .headings
            .iter()
            .all(|heading| heading.sections.is_empty()));
    }

    /// Boom's own instructions, word for word.
    #[test]
    fn booms_own_instructions() {
        let sentences = [
            "Write for a reader who opens the book at your page.",
            "In the first two sentences, say what the thing is and what it does for them.",
            "Before you write a new page, look for the page that has the subject already, and amend that one.",
            "Put the page under the heading whose description fits it.",
            "Cover a section with a Markdown heading of the same words.",
            "Show a design with a diagram, and a setting or a command with a real example.",
            "The skill writing-narratives says the rest.",
        ];
        assert_eq!(INSTRUCTIONS, sentences.join(" "));
    }

    #[test]
    fn the_instructions_come_in_order_and_none_replaces_another() {
        let layout = Layout::read(SHOP).unwrap();
        assert_eq!(
            layout.instructions_of(Some("shop-cli")),
            [
                INSTRUCTIONS,
                "Name each price.",
                "Show each command with what it prints.",
                "Show the till."
            ]
        );
        assert_eq!(
            layout.instructions_of(None),
            [INSTRUCTIONS, "Name each price."]
        );
        assert_eq!(Layout::default().instructions_of(None), [INSTRUCTIONS]);
    }

    /// The pages come in the order of the text, title by title, whatever
    /// order the titles sort in.
    #[test]
    fn the_pages_come_in_the_order_of_the_text() {
        let layout = Layout::read(SHOP).unwrap();
        let pages: Vec<(&str, &str)> = layout
            .pages
            .iter()
            .map(|page| (page.title.as_str(), page.name.as_str()))
            .collect();
        assert_eq!(
            pages,
            [
                ("Overview", "what-the-shop-sells"),
                ("Commands", "stocking-the-shop"),
                ("Commands", "closing-the-till"),
                ("Logical design", "who-stocks-the-shop"),
            ]
        );
    }

    #[test]
    fn an_empty_text_names_nothing() {
        assert_eq!(Layout::read("").unwrap(), Layout::default());
        assert_eq!(Layout::read("# Only words.\n").unwrap(), Layout::default());
    }

    /// Each kind of fault that the text alone shows, with its line and what
    /// is at fault.
    #[test]
    fn a_text_with_a_fault_is_refused() {
        const HOUSE: &str =
            "[[templates.house.headings]]\ntitle = \"Overview\"\ndescription = \"What it is\"\n";
        let house = |more: &str| format!("{HOUSE}{more}");
        let cases = [
            (
                house("colour = \"red\"\n"),
                "line 4 of the outline's text: a heading of the template house has no key colour: it takes title, description and sections",
            ),
            (
                "title = \"The book\"\n".to_owned(),
                "line 1 of the outline's text: the outline has no key title: it takes template, instructions, repositories, templates and pages",
            ),
            (
                "[repositories]\nshop = { layout = \"house\" }\n".to_owned(),
                "line 2 of the outline's text: the repository shop has no key layout: it takes template and instructions",
            ),
            (
                "[templates.house]\nheading = []\n".to_owned(),
                "line 2 of the outline's text: the template house has no key heading: it takes instructions and headings",
            ),
            (
                "\ntemplate = \"tool\"\n".to_owned(),
                "line 2 of the outline's text: nobody defined the template tool: define it as [templates.tool], or name boom, Boom's own",
            ),
            (
                "[repositories]\nshop = { template = \"tool\" }\n".to_owned(),
                "line 2 of the outline's text: nobody defined the template tool: define it as [templates.tool], or name boom, Boom's own",
            ),
            (
                "[[templates.boom.headings]]\ntitle = \"Overview\"\ndescription = \"Mine\"\n".to_owned(),
                "line 1 of the outline's text: the template boom is Boom's own, and no outline defines it",
            ),
            (
                "[templates.house]\ninstructions = \"Be brief.\"\n".to_owned(),
                "line 1 of the outline's text: the template house has no heading",
            ),
            (
                "[templates.house]\nheadings = [{ description = \"What it is\" }]\n".to_owned(),
                "line 2 of the outline's text: a heading of the template house has no title",
            ),
            (
                "[templates.house]\nheadings = [{ title = \"Overview\", description = \" \" }]\n".to_owned(),
                "line 2 of the outline's text: the heading Overview of the template house has no description",
            ),
            (
                "[templates.house]\nheadings = [\n{ title = \"Overview\", description = \"One\" },\n{ title = \"Overview\", description = \"Two\" },\n]\n".to_owned(),
                "line 4 of the outline's text: the template house has two headings Overview",
            ),
            (
                "[pages]\nCommands = [\"stocking-the-shop\"]\n".to_owned(),
                "line 2 of the outline's text: no template has the heading Commands, which [pages] names",
            ),
            (
                "[pages]\nOverview = [\"a-page\", \"a-page\"]\n".to_owned(),
                "line 2 of the outline's text: a-page stands two times under Overview",
            ),
            (
                "[pages]\nOverview = [\"a-page\"]\n\"Logical design\" = [\"a-page\"]\n".to_owned(),
                "line 3 of the outline's text: a-page stands under Overview and under Logical design",
            ),
            (
                "[pages]\nOverview = [\"a-page@0123456789ab\"]\n".to_owned(),
                "line 2 of the outline's text: a-page@0123456789ab names a version: a page stands here by its name alone, and the outline's narratives hold its version",
            ),
            (
                "template = 3\n".to_owned(),
                "line 1 of the outline's text: template is a text, and not integer",
            ),
            (
                "[repositories]\nshop = \"house\"\n".to_owned(),
                "line 2 of the outline's text: the repository shop is a table, and not string",
            ),
            (
                "[pages]\nOverview = \"a-page\"\n".to_owned(),
                "line 2 of the outline's text: what stands under Overview is a list, and not string",
            ),
        ];
        for (text, why) in cases {
            assert_eq!(Layout::read(&text).unwrap_err(), why, "{text}");
        }
        // The rest of the words are the TOML reader's own.
        for (text, line) in [
            ("template = \"house\"\n## The book\n\nSome words.\n", 4),
            ("[pages]\nOverview = []\nOverview = []\n", 3),
        ] {
            let why = Layout::read(text).unwrap_err();
            let opens = format!("line {line} of the outline's text: it is no TOML: ");
            assert!(why.starts_with(&opens), "{why}");
        }
    }

    /// What only the entry and the store show.
    #[test]
    fn a_page_or_a_repository_that_is_not_there_is_refused() {
        let layout = Layout::read(SHOP).unwrap();
        let held: Vec<String> = [
            "what-the-shop-sells",
            "stocking-the-shop",
            "closing-the-till",
            "who-stocks-the-shop",
        ]
        .map(|name| format!("{name}@0123456789ab"))
        .to_vec();
        let registered = |name: &str| ["shop-cli", "shop-api"].contains(&name);
        assert_eq!(layout.check(&held, registered), Ok(()));
        assert_eq!(
            layout.check(&held, |name| name == "shop-cli").unwrap_err(),
            "line 6 of the outline's text: the repository shop-api is not registered: an owner registers it with boom repo add"
        );
        assert_eq!(
            layout.check(&held[..2], registered).unwrap_err(),
            "line 26 of the outline's text: closing-the-till stands under Commands, and the outline's narratives do not hold it"
        );
    }
}
