//! `boom page`: the page of a narrative, with the claims it includes and
//! the notes on its paragraphs, served on 127.0.0.1 under a token and
//! computed from the log for each request.

use super::support;

use boom::page::{Context, MERMAID_VERSION, POLICY};
use boom::store::Store;
use serde_json::Value;
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const STATUS: &str = "status-read-from-events";
const DRIVE: &str = "Say what a drive is.";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The HTML of the page of `target`, as the function gives it.
fn html(place: &Place, name: &str, version: Option<&str>, person: Option<&str>) -> String {
    let context = Context {
        base: "/t".to_owned(),
        person: person.map(str::to_owned),
        ..Context::default()
    };
    Store::open(&place.location())
        .unwrap()
        .read(|conn| boom::page::narrative_page(conn, name, version, &context))
        .unwrap()
}

/// The part of `html` from the paragraph `n` to the next one.
fn paragraph(html: &str, n: u64) -> String {
    let start = html
        .find(&format!("id=\"p{n}\""))
        .unwrap_or_else(|| panic!("no paragraph {n}: {html}"));
    let rest = &html[start..];
    let end = rest.find("</section>").unwrap();
    rest[..end].to_owned()
}

/// The part of `html` after the body.
fn after_body(html: &str) -> String {
    html[html.find("</article>").unwrap()..].to_owned()
}

/// A store whose one person is chuck, with `status-read-from-events`
/// accepted and the narrative proposed including it, giving the
/// narrative's version.
fn one_narrative(place: &Place, extra: &[&str]) -> String {
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    place.accepted(STATUS, &status, &chuck);
    let mut args = vec!["--includes", STATUS, "--repository", "boom"];
    args.extend(extra);
    version(&place.narrative(NAME, TITLE, NARRATIVE, &args))
}

#[test]
fn what_the_page_gives() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(html.contains(&format!("<h1>{TITLE}</h1>")), "{html}");
    assert!(html.contains(&format!("{NAME}@{v1}")), "{html}");
    assert!(html.contains("proposed by an agent (run-1)"), "{html}");
    assert!(html.contains("binds boom"), "{html}");
    assert!(
        html.contains(&format!("href=\"/t/n/{NAME}@{v1}\">{v1}</a> proposed")),
        "{html}"
    );
    for n in 1..=5 {
        assert!(html.contains(&format!("id=\"p{n}\"")), "{n}");
        assert!(html.contains(&format!("href=\"#p{n}\"")), "{n}");
    }
}

/// Where Boom's settings name no key, the page of a proposed version
/// gives its accept command with `--key`, and no form that accepts.
#[test]
fn the_accept_of_a_proposed_version() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    assert!(
        html.contains(&format!("boom accept {NAME}@{v1} --key &lt;key&gt;")),
        "{html}"
    );
    assert!(!html.contains("accept\""), "no form accepts: {html}");
    assert!(!html.contains("/accept"), "no form accepts: {html}");
    assert!(
        !html.contains("<form class=\"round\""),
        "no form accepts: {html}"
    );
}

#[test]
fn a_note_at_its_paragraph() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE);
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    let third = paragraph(&html, 3);
    assert!(third.contains(note["note"].as_str().unwrap()), "{third}");
    assert!(third.contains("chuck"), "{third}");
    assert!(third.contains(DRIVE), "{third}");
    assert!(third.contains(" · open"), "{third}");
    assert!(!paragraph(&html, 2).contains(DRIVE));
}

#[test]
fn a_note_answered_by_the_next_version() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let note = place.noted(&format!("{NAME}@{v1}"), 2, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let v2 = version(&place.narrative(
        NAME,
        TITLE,
        &format!("{NARRATIVE}\nA drive is a store with its runner.\n"),
        &[
            "--amends",
            &v1,
            "--answers",
            &format!("{note}=Paragraph 6 says it now."),
        ],
    ));
    let html = html(&place, NAME, Some(&v2), Some("chuck"));
    let end = after_body(&html);
    assert!(end.contains(&note), "{end}");
    assert!(
        end.contains("Boom keeps claims."),
        "the words of its paragraph in v1: {end}"
    );
    assert!(end.contains("Paragraph 6 says it now."), "{end}");
    assert!(end.contains(&format!("answered by {v2}")), "{end}");
}

/// The judge's page of `name@version`, with the image address of the
/// page under `/t`.
fn judges_page(place: &Place, name: &str, version: &str) -> boom_judge::page::Page {
    Store::open(&place.location())
        .unwrap()
        .read(|conn| boom_judge::page::page(conn, name, version, "/t/images/sha256-"))
        .unwrap()
        .expect("the judge gives a page")
}

#[test]
fn the_notes_of_the_judges_page() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    place.registered(&place.key_of("chuck"), "ada", 2);
    let target = format!("{NAME}@{v1}");
    let asked = place.json(&[
        "note",
        &target,
        "--paragraph",
        "2",
        DRIVE,
        "--person",
        "ada",
    ])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let v2 = version(&place.narrative(
        NAME,
        TITLE,
        &format!("{NARRATIVE}\nA drive is a store with its runner.\n"),
        &[
            "--amends",
            &v1,
            "--answers",
            &format!("{asked}=Paragraph 6 says it now."),
        ],
    ));
    let chuck = place.json(&[
        "note",
        &format!("{NAME}@{v2}"),
        "--paragraph",
        "3",
        "Say how.",
        "--person",
        "chuck",
    ])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let judged = judges_page(&place, NAME, &v2);
    let html = html(&place, NAME, Some(&v2), Some("chuck"));
    // chuck's note follows paragraph 3, as the judge's paragraph 3 gives it.
    let on_three = &judged.paragraphs[3].notes;
    assert_eq!(on_three.len(), 1);
    assert_eq!(on_three[0].note.name, chuck);
    let third = paragraph(&html, 3);
    assert!(third.contains(&chuck), "{third}");
    assert!(third.contains("Say how."), "{third}");
    // ada's note follows the body, with the words of its paragraph in v1
    // and the answer that the judge's others give.
    let other = &judged.others[0];
    assert_eq!(other.shown.note.name, asked);
    let answer = other.shown.answer.as_ref().expect("v2 answers it");
    let end = after_body(&html);
    assert!(end.contains(&asked), "{end}");
    assert!(end.contains(&other.paragraph_words), "{end}");
    assert!(end.contains(&answer.words), "{end}");
    assert!(
        end.contains(&format!("answered by {}", answer.version)),
        "{end}"
    );
    assert!(!end.contains("Say how."), "{end}");
}

#[test]
fn a_claim_at_its_paragraph() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    let third = paragraph(&html, 3);
    assert!(third.contains("box claim"), "{third}");
    assert!(
        third.contains("A record never holds its status."),
        "{third}"
    );
    assert!(!after_body(&html).contains("box claim"), "{html}");
}

#[test]
fn a_claim_that_no_paragraph_names() {
    let place = Place::new();
    place.made_by("chuck");
    place.proposed(
        "events-are-appended",
        "boom appends an event, and never changes it.",
    );
    place.narrative(
        NAME,
        TITLE,
        NARRATIVE,
        &["--includes", "events-are-appended"],
    );
    let html = html(&place, NAME, None, Some("chuck"));
    let end = after_body(&html);
    assert!(
        end.contains("Claims it includes that no paragraph names"),
        "{end}"
    );
    assert!(
        end.contains("boom appends an event, and never changes it."),
        "{end}"
    );
}

#[test]
fn an_include_out_of_date_on_the_page() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let status = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let chuck = place.key("chuck", 7);
    let newer = place.amended(STATUS, "A record never holds its own status.", &status);
    place.accepted(STATUS, &newer, &chuck);
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    assert!(
        paragraph(&html, 3).contains(&format!("out of date: accepted now {newer}")),
        "{html}"
    );
}

/// The HTML of the page of the design book, as the function gives it.
fn book_html(place: &Place, outline: Option<&str>) -> String {
    let context = Context {
        base: "/t".to_owned(),
        person: None,
        ..Context::default()
    };
    Store::open(&place.location())
        .unwrap()
        .read(|conn| boom::page::book_page(conn, outline, &context))
        .unwrap()
}

/// The item of the narrative `name` in `html`, a page of the book.
fn item(html: &str, name: &str) -> String {
    let start = html
        .find(&format!("<li data-narrative=\"{name}\">"))
        .unwrap_or_else(|| panic!("no item {name}: {html}"));
    let rest = &html[start..];
    rest[..rest.find("</li>").unwrap()].to_owned()
}

/// Proposes the outline of the book with `narratives`, giving its
/// version.
fn book_outline(place: &Place, narratives: &[&str]) -> String {
    let mut args = vec![
        "propose",
        "outline",
        BOOK,
        "The design book of Boomdrive",
        "--view",
        "book",
    ];
    for held in narratives {
        args.extend(["--narrative", held]);
    }
    args.extend(["--provenance", "run-1"]);
    version(&place.json(&args))
}

const BOOK: &str = "boomdrive-design-book";
const LOG: &str = "the-drives-log";
const RECORDS: &str = "change-records";

/// The store of the tests of the book on the page: `the-drives-log`
/// binds the whole system, `boom-end-to-end` binds `boom` with two open
/// notes, and `change-records` binds `boom`; the outline holds the three
/// in that order.
fn book_store(place: &Place) {
    let v1 = one_narrative(place, &[]);
    place.noted(&format!("{NAME}@{v1}"), 1, "One.");
    place.noted(&format!("{NAME}@{v1}"), 2, "Two.");
    place.narrative(LOG, "The drive's log", "One log.\n", &["--system"]);
    place.narrative(
        RECORDS,
        "Boom's change record",
        "A record.\n",
        &["--repository", "boom"],
    );
    book_outline(place, &[LOG, NAME, RECORDS]);
}

/// The design book is a table of the store: the page of the book reads
/// the table `book`.
#[test]
fn the_book_on_the_page_reads_its_table() {
    let place = Place::new();
    book_store(&place);
    let edited = place
        .sqlite()
        .execute(
            &format!("UPDATE book SET title = 'A title edited in the table' WHERE name = '{LOG}'"),
            [],
        )
        .unwrap();
    assert_eq!(edited, 1);
    let html = book_html(&place, None);
    assert!(
        item(&html, LOG).contains("A title edited in the table"),
        "{html}"
    );
}

#[test]
fn the_book_on_the_page() {
    let place = Place::new();
    book_store(&place);
    let html = book_html(&place, None);
    assert!(
        html.contains("<h1>The design book of Boomdrive</h1>"),
        "{html}"
    );
    assert!(html.contains(&format!("outline <code>{BOOK}@")), "{html}");
    let part_one = html.find("<h2>Part I. The system</h2>").expect("Part I");
    let part_two = html
        .find("<h2>Part II. The repositories</h2>")
        .expect("Part II");
    let chapter = html.find("<h3>boom</h3>").expect("the chapter boom");
    let log = html.find(&format!("data-narrative=\"{LOG}\"")).unwrap();
    let end_to_end = html.find(&format!("data-narrative=\"{NAME}\"")).unwrap();
    assert!(part_one < log && log < part_two && part_two < chapter && chapter < end_to_end);
    let entry = item(&html, NAME);
    assert!(entry.contains(&format!("href=\"/t/n/{NAME}\"")), "{entry}");
    assert!(entry.contains("data-open=\"2\""), "{entry}");
    assert!(entry.contains("2 open notes"), "{entry}");
    assert!(!entry.contains("not in the outline"), "{entry}");
}

#[test]
fn a_narrative_marked_on_the_page() {
    let place = Place::new();
    book_store(&place);
    place.narrative(
        "boom-for-a-reader",
        "Boom, for a reader",
        "A short one.\n",
        &["--repository", "boom"],
    );
    let html = book_html(&place, None);
    let chapter = &html[html.find("<h3>boom</h3>").unwrap()..];
    let last = chapter.rfind("<li data-narrative=").unwrap();
    assert!(
        chapter[last..].starts_with("<li data-narrative=\"boom-for-a-reader\">"),
        "{chapter}"
    );
    assert!(
        item(&html, "boom-for-a-reader").contains("not in the outline"),
        "{html}"
    );
}

#[test]
fn no_outline() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.narrative(
        "boom-for-a-reader",
        "Boom, for a reader",
        "A short one.\n",
        &["--repository", "boom"],
    );
    let html = book_html(&place, None);
    let chapter = &html[html.find("<h3>boom</h3>").expect("the chapter boom")..];
    let first = chapter.find("boom-end-to-end").unwrap();
    let second = chapter.find("boom-for-a-reader").unwrap();
    assert!(first < second, "{chapter}");
    for name in [NAME, "boom-for-a-reader"] {
        assert!(item(&html, name).contains("not in the outline"), "{html}");
    }
    assert!(html.contains("boom propose outline"), "{html}");
}

#[test]
fn the_narratives_around_one() {
    let place = Place::new();
    book_store(&place);
    let html = html(&place, NAME, None, None);
    let nav = &html[html.find("<nav class=\"book\">").expect("the book's links")..];
    assert!(nav.contains("rel=\"contents\" href=\"/t/\""), "{nav}");
    assert!(
        nav.contains(&format!("rel=\"prev\" href=\"/t/n/{LOG}\"")),
        "{nav}"
    );
    assert!(
        nav.contains(&format!("rel=\"next\" href=\"/t/n/{RECORDS}\"")),
        "{nav}"
    );
}

#[test]
fn the_first_narrative() {
    let place = Place::new();
    book_store(&place);
    let html = html(&place, LOG, None, None);
    let nav = &html[html.find("<nav class=\"book\">").expect("the book's links")..];
    assert!(nav.contains("rel=\"contents\" href=\"/t/\""), "{nav}");
    assert!(
        nav.contains(&format!("rel=\"next\" href=\"/t/n/{NAME}\"")),
        "{nav}"
    );
    assert!(!nav.contains("rel=\"prev\""), "{nav}");
}

#[test]
fn a_script_in_a_body() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(
        NAME,
        TITLE,
        "Before.\n\n<script>alert(1)</script>\n\nAn <script>alert(2)</script> inline one.\n",
        &[],
    );
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{html}"
    );
    assert!(
        html.contains("&lt;script&gt;alert(2)&lt;/script&gt;"),
        "{html}"
    );
    assert_eq!(html.to_lowercase().matches("<script").count(), 1, "{html}");
    assert!(html.contains(PAGE_SCRIPT), "{html}");
}

#[test]
fn nothing_from_another_host() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(!html.contains("http://"), "{html}");
    assert!(!html.contains("https://"), "{html}");
    assert!(!html.contains("//"), "{html}");
}

/// A body with a diagram, `a --> b`, between two paragraphs of text.
const DIAGRAM: &str = "Before.\n\n```mermaid\nflowchart LR\n  a --> b\n```\n\nAfter.\n";

/// The page draws a diagram in a body with Mermaid's script, which boom
/// serves with its licence.
#[test]
fn a_diagram_in_a_body() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, DIAGRAM, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(
        paragraph(&html, 2).contains("<pre class=\"mermaid\">flowchart LR\n  a --&gt; b\n</pre>"),
        "{html}"
    );
    assert_eq!(
        html.matches("<script src=\"/t/mermaid-").count(),
        1,
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<script src=\"/t/mermaid-{MERMAID_VERSION}.min.js\"></script>"
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!("href=\"/t/mermaid-{MERMAID_VERSION}.LICENSE\"")),
        "{html}"
    );
    assert_eq!(MERMAID_VERSION, "11.17.2");
}

/// A page whose body holds no diagram loads no Mermaid.
#[test]
fn a_body_with_no_diagram() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, "Before.\n\n```rust\nfn main() {}\n```\n", &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(html.contains("language-rust"), "{html}");
    assert!(!html.contains("<pre class=\"mermaid\">"), "{html}");
    assert!(!html.contains("mermaid-"), "{html}");
    assert!(!html.contains("Mermaid"), "{html}");
}

/// The page runs nothing from a body or another host: a script in a
/// diagram is text, and the page loads only boom's two scripts.
#[test]
fn a_script_in_a_diagram() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(
        NAME,
        TITLE,
        "```mermaid\nflowchart LR\n  a[\"<script>alert(1)</script>\"] --> b\n```\n",
        &[],
    );
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(
        html.contains("a[\"&lt;script&gt;alert(1)&lt;/script&gt;\"] --&gt; b"),
        "{html}"
    );
    assert_eq!(html.to_lowercase().matches("<script").count(), 2, "{html}");
    assert!(html.contains(PAGE_SCRIPT), "{html}");
    assert!(
        html.contains(&format!(
            "<script src=\"/t/mermaid-{MERMAID_VERSION}.min.js\">"
        )),
        "{html}"
    );
}

/// The tag of boom's page script on a page whose base is `/t`.
const PAGE_SCRIPT: &str = "<script src=\"/t/page.js\"></script>";

/// A narrative's page with no figure loads boom's page script and no
/// other.
#[test]
fn a_narratives_page_with_no_figure() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, "Before.\n\n```rust\nfn main() {}\n```\n", &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert_eq!(html.to_lowercase().matches("<script").count(), 1, "{html}");
    assert!(html.contains(PAGE_SCRIPT), "{html}");
}

/// A narrative's page with a diagram loads boom's page script before
/// Mermaid's.
#[test]
fn a_narratives_page_with_a_diagram() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, DIAGRAM, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert_eq!(html.to_lowercase().matches("<script").count(), 2, "{html}");
    let ours = html.find(PAGE_SCRIPT).expect("boom's page script");
    let mermaid = html
        .find(&format!(
            "<script src=\"/t/mermaid-{MERMAID_VERSION}.min.js\"></script>"
        ))
        .expect("Mermaid's script");
    assert!(ours < mermaid, "{html}");
}

/// The Figures control stands once in the page, between the meta line
/// and the versions.
#[test]
fn the_control_in_the_page() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, DIAGRAM, &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    let control = "<button type=\"button\" class=\"figures\" hidden>Figures</button>";
    assert_eq!(html.matches(">Figures</button>").count(), 1, "{html}");
    let meta = html.find("<p class=\"meta\">").expect("the meta line");
    let at = html.find(control).expect("the control");
    let versions = html.find("<p class=\"versions\">").expect("the versions");
    assert!(meta < at && at < versions, "{html}");
}

/// A page with no figure has no Figures control.
#[test]
fn no_figure_and_no_control() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(NAME, TITLE, "Before.\n\n```rust\nfn main() {}\n```\n", &[]);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(!html.contains(">Figures</button>"), "{html}");
    assert!(!html.contains("class=\"figures\""), "{html}");
}

/// A claim's page and the view "Waiting on you" load boom's page script
/// once. The view holds the box that the script shows at a form that the
/// person's key signs, where it has such forms; the claim's page has a note
/// form alone, which no key signs, and holds none
/// (boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you).
#[test]
fn a_claims_page_and_the_view_waiting_on_you() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let pages = |page: &Served| {
        [
            page.at(&format!("claims/{STATUS}@{status}")).body,
            page.at("waiting").body,
        ]
    };

    let page = served(&place, &[]);
    let script = format!("<script src=\"{}/page.js\"></script>", page.base());
    for html in pages(&page) {
        assert_eq!(html.to_lowercase().matches("<script").count(), 1, "{html}");
        assert!(html.contains(&script), "{html}");
        assert!(!html.contains("<template class=\"asking\">"), "{html}");
    }

    place.settings_key(&chuck);
    let page = served(&place, &[]);
    for (html, boxes) in pages(&page).into_iter().zip([0, 1]) {
        assert_eq!(html.to_lowercase().matches("<script").count(), 1, "{html}");
        assert!(html.contains(&script), "{html}");
        assert_eq!(
            html.matches("<template class=\"asking\">").count(),
            boxes,
            "{html}"
        );
    }
}

/// The book page and the page of a search load no page script.
#[test]
fn the_book_page_and_the_page_of_a_search() {
    let place = Place::new();
    book_store(&place);
    for html in [book_html(&place, None), search_html(&place, "bolt")] {
        assert!(!html.contains("page.js"), "{html}");
    }
}

/// Each heading of a level that has a page is a heading of the book's page,
/// what stands last in its level is marked, and the outline's text is shown
/// as written.
#[test]
fn the_headings_of_the_book_on_the_page() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.narrative(LOG, "The drive's log", "One log.\n", &["--system"]);
    let boom = &["--repository", "boom"];
    place.narrative(RECORDS, "Boom's change record", "A record.\n", boom);
    let text = format!(
        r#"[[templates.house.headings]]
title = "What it <is>"
description = "What a reader learns first"

[pages]
"What it <is>" = ["{LOG}"]
"Physical design" = ["{RECORDS}"]
"Logical design" = ["{NAME}"]
"#
    );
    let body = place.file("outline.toml", &text);
    place.json(&[
        "propose",
        "outline",
        BOOK,
        "The design book of Boomdrive",
        "--view",
        "book",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]);
    let html = book_html(&place, None);
    // Boom's own template has no heading of the first title.
    assert!(
        item(&html, LOG).contains("no heading What it &lt;is&gt; here"),
        "{html}"
    );
    let at = |text: &str| {
        html.find(text)
            .unwrap_or_else(|| panic!("no {text}: {html}"))
    };
    let logical = at("<h4 class=\"heading\">Logical design</h4>");
    let physical = at("<h4 class=\"heading\">Physical design</h4>");
    assert!(logical < at(&format!("<li data-narrative=\"{NAME}\">")));
    assert!(at(&format!("<li data-narrative=\"{NAME}\">")) < physical);
    assert!(physical < at(&format!("<li data-narrative=\"{RECORDS}\">")));
    // A heading with no page is not shown.
    assert!(!html.contains(">Overview</h4>"), "{html}");
    assert!(
        html.contains("title = &quot;What it &lt;is&gt;&quot;")
            || html.contains("title = \"What it &lt;is&gt;\""),
        "{html}"
    );
    // The list of the book beside the page gives the same headings.
    assert!(
        html.contains("<p class=\"heading\">Logical design</p>"),
        "{html}"
    );
}

// The server, in the test's process: each request goes to the server's
// answer, as `boom page` gives it each request it reads from its port.

/// The port that a served page's host names; nothing binds it.
pub(super) const PORT: u16 = 8123;

/// The token of a served page.
pub(super) const TOKEN: &str = "5eedc0de5eedc0de5eedc0de5eedc0de";

/// The server of `boom page <args>` on the place's store.
pub(super) struct Served {
    server: boom::page::Server,
    pub(super) url: String,
    port: u16,
    pub(super) token: String,
}

/// The server of `boom page <args>` on the place's store: a narrative,
/// `--view <outline>`, `--correlation <id>` and `--drive <id>`, as `boom page` reads them.
pub(super) fn served(place: &Place, args: &[&str]) -> Served {
    let mut location = place.location();
    let mut options = boom::page::Options {
        target: None,
        view: None,
        correlation: None,
        port: PORT,
        open: false,
        idle: 60,
        touch_for: boom::sign::TOUCH_FOR,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--view" => options.view = args.next().map(|view| view.to_string()),
            "--correlation" => options.correlation = args.next().map(|id| id.to_string()),
            "--drive" => location.drive = args.next().unwrap().to_string(),
            target => options.target = Some(target.to_owned()),
        }
    }
    served_with(
        place,
        &location,
        options,
        std::sync::Arc::new(place.keys.clone()),
    )
}

/// The server of `boom page` with `options` on the store at `location`,
/// whose acts `keys` sign.
pub(super) fn served_with(
    place: &Place,
    location: &boom::store::Location,
    options: boom::page::Options,
    keys: std::sync::Arc<dyn boom::sign::Keys + Send + Sync>,
) -> Served {
    let server = boom::page::Page::checked(location, &options, &place.env)
        .unwrap()
        .server(PORT, format!("/{TOKEN}"), keys)
        .touch_for(options.touch_for);
    Served {
        url: format!("http://127.0.0.1:{PORT}{}", server.first()),
        server,
        port: PORT,
        token: TOKEN.to_owned(),
    }
}

/// A response: its status, its headers and its body, as text and as
/// bytes.
pub(super) struct Response {
    pub(super) status: u16,
    headers: Vec<(String, String)>,
    pub(super) body: String,
    bytes: Vec<u8>,
}

impl Response {
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(field, _)| field.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

impl Served {
    pub(super) fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// The server with `bound` for the wait of each signature of its
    /// acts.
    pub(super) fn touch_for(self, bound: std::time::Duration) -> Served {
        Served {
            server: self.server.touch_for(bound),
            ..self
        }
    }

    /// The answer to `method path` with `headers` and `body`, once the
    /// act that a `POST` started has ended, as a browser that the page
    /// asks again reads it.
    pub(super) fn send(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        let response = self.answer(method, path, headers, body);
        if method == "POST" {
            self.settled();
        }
        response
    }

    /// Returns once no thread of the page signs an act, and fails the
    /// test after 30 seconds.
    pub(super) fn settled(&self) {
        self.settled_but(0);
    }

    /// Returns once `left` threads of the page, and no more, sign an act,
    /// and fails the test after 30 seconds.
    pub(super) fn settled_but(&self, left: usize) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while self.server.signing() > left {
            assert!(
                std::time::Instant::now() < until,
                "an act of the page still signs"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// The answer to `method path` with `headers` and `body`, as it comes,
    /// while an act that it started may still sign.
    pub(super) fn answer(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        let headers: Vec<(String, String)> = headers
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        let reply = self.server.answer(method, path, &headers, body.as_bytes());
        let bytes = reply.body.to_vec();
        Response {
            status: reply.status,
            headers: reply
                .headers()
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
            body: String::from_utf8_lossy(&bytes).into_owned(),
            bytes,
        }
    }

    fn get(&self, path: &str) -> Response {
        self.send("GET", path, &[("Host", &self.host())], "")
    }

    pub(super) fn page(&self, target: &str) -> Response {
        self.get(&format!("/{}/n/{target}", self.token))
    }

    fn post(&self, target: &str, origin: &str, body: &str) -> Response {
        self.send(
            "POST",
            &format!("/{}/n/{target}/note", self.token),
            &[("Host", &self.host()), ("Origin", origin)],
            body,
        )
    }
}

/// The bytes of a file of Mermaid's in the crate.
fn mermaid_file(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/mermaid")
            .join(name),
    )
    .unwrap()
}

/// boom serves Mermaid's script from itself, under the page's token.
#[test]
fn the_script_served() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/mermaid-11.17.2.min.js", page.token));
    assert_eq!(response.status, 200);
    assert!(
        response
            .header("Content-Type")
            .is_some_and(|value| value.starts_with("text/javascript")),
        "{:?}",
        response.headers
    );
    assert!(response.bytes == mermaid_file("mermaid.min.js"));
}

/// boom serves Mermaid's licence from itself, beside its script.
#[test]
fn the_license_served() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/mermaid-11.17.2.LICENSE", page.token));
    assert_eq!(response.status, 200);
    assert!(
        response
            .header("Content-Type")
            .is_some_and(|value| value.starts_with("text/plain")),
        "{:?}",
        response.headers
    );
    assert_eq!(response.bytes, mermaid_file("LICENSE"));
}

/// boom serves its page script from itself, under the page's token and
/// its policy.
#[test]
fn the_page_script_served() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/page.js", page.token));
    assert_eq!(response.status, 200);
    assert_eq!(
        response.header("Content-Type"),
        Some("text/javascript; charset=utf-8"),
        "{:?}",
        response.headers
    );
    let file =
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/page/page.js"))
            .unwrap();
    assert!(response.bytes == file);
    assert_eq!(response.header("Content-Security-Policy"), Some(POLICY));
}

/// boom's page script with no token, or another one, is a short 404.
#[test]
fn the_page_script_with_no_token() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    for path in [
        "/page.js".to_owned(),
        format!("/{}/page.js", "0".repeat(32)),
        format!("/{}x/page.js", page.token),
    ] {
        let response = page.get(&path);
        assert_eq!(response.status, 404, "{path}");
        assert!(response.bytes.len() < 1024, "{path}");
    }
}

#[test]
fn not_a_narrative() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let outcome = place.run(&["page", STATUS, "--no-open"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("boom page gives a narrative"),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
}

#[test]
fn no_token() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    for path in [
        "/".to_owned(),
        format!("/n/{NAME}"),
        format!("/{}/n/{NAME}", "0".repeat(32)),
        format!("/{}x/n/{NAME}", page.token),
        "/mermaid-11.17.2.min.js".to_owned(),
        format!("/{}/mermaid-11.17.2.min.js", "0".repeat(32)),
        "/search?q=keeps".to_owned(),
        "/rules".to_owned(),
        "/claims/".to_owned(),
        "/decisions".to_owned(),
    ] {
        let response = page.get(&path);
        assert_eq!(response.status, 404, "{path}");
        assert!(response.bytes.len() < 1024, "{path}");
        assert!(!response.body.contains(NAME), "{path}: {}", response.body);
        assert!(!response.body.contains(STATUS), "{path}: {}", response.body);
        assert!(!response.body.contains("Boom keeps"), "{path}");
    }
}

#[test]
fn another_host_name() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let response = page.send(
        "GET",
        &format!("/{}/n/{NAME}", page.token),
        &[("Host", "example.com")],
        "",
    );
    assert_eq!(response.status, 403);
    assert!(!response.body.contains("Boom keeps"));
}

#[test]
fn a_note_from_the_terminal() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    assert!(!page.page(NAME).body.contains(DRIVE));
    place.noted(&format!("{NAME}@{v1}"), 2, DRIVE);
    let response = page.page(NAME);
    assert!(
        paragraph(&response.body, 2).contains(DRIVE),
        "{}",
        response.body
    );
}

/// Each file under `folder`, with its size, in order.
fn files(folder: &std::path::Path) -> Vec<(String, u64)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.push((path.display().to_string(), entry.metadata().unwrap().len()));
        }
    }
    found.sort();
    found
}

#[test]
fn no_file_written() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let names = |found: Vec<(String, u64)>| -> Vec<String> {
        found.into_iter().map(|(name, _)| name).collect()
    };
    let before = names(files(place.dir.path()));
    let page = served(&place, &[NAME]);
    for _ in 0..5 {
        assert_eq!(page.page(NAME).status, 200);
        assert_eq!(page.get(&format!("/{}/", page.token)).status, 200);
    }
    assert_eq!(names(files(place.dir.path())), before);
    drop(page);
    assert_eq!(names(files(place.dir.path())), before);
}

#[test]
fn a_note_sent() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let page = served(&place, &[NAME]);
    let target = format!("{NAME}@{v1}");
    let origin = format!("http://{}", page.host());
    let signatures = place.keys.signatures();
    let response = page.post(&target, &origin, "paragraph=3&words=Say+what+a+drive+is.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/n/{target}#p3", page.token).as_str())
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["act"], "noted");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["paragraph"], 3);
    assert_eq!(signed["words"], DRIVE);
    // The key of Boom's settings says whose note it is, and signs nothing.
    assert_eq!(last["signature"], Value::Null, "{last}");
    assert_eq!(place.keys.signatures(), signatures, "the page asked a key");
    assert_eq!(last["counted"], true);
    assert!(paragraph(&page.page(&target).body, 3).contains(DRIVE));
}

/// Why a page that knows no person gives no note form.
const NO_WRITER: &str =
    "Boom does not know who writes here until Boom&#39;s settings name the person&#39;s key";

/// Where Boom's settings name no key and the store registers one person, the
/// page gives its forms, and a note that one sends is that person's.
#[test]
fn no_key_in_the_settings() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let target = format!("{NAME}@{v1}");
    let body = page.page(&target).body;
    assert!(
        paragraph(&body, 3).contains("<form method=\"post\""),
        "{body}"
    );
    assert!(!body.contains(NO_WRITER), "{body}");
    let origin = format!("http://{}", page.host());
    let response = page.post(&target, &origin, "paragraph=3&words=Say+what+a+drive+is.");
    assert_eq!(response.status, 303, "{}", response.body);
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "noted", "{last}");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    assert_eq!(last["signature"], Value::Null, "{last}");
    assert_eq!(last["counted"], true, "{last}");
}

/// A page that knows no person gives no form, says why, and takes no note.
#[test]
fn two_persons_and_no_key() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    place.registered(&place.key_of("chuck"), "bo", 2);
    let page = served(&place, &[NAME]);
    let target = format!("{NAME}@{v1}");
    let body = page.page(&target).body;
    assert!(!body.contains("<form method=\"post\""), "{body}");
    assert!(body.contains(NO_WRITER), "{body}");
    let before = place.log();
    let origin = format!("http://{}", page.host());
    let response = page.post(&target, &origin, "paragraph=3&words=Hello");
    assert_eq!(response.status, 403, "{}", response.body);
    assert!(
        response.body.contains("Boom does not know who writes here"),
        "{}",
        response.body
    );
    assert_eq!(place.log(), before);
}

#[test]
fn a_form_from_another_site() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    // The page knows chuck, so it would write a note: only the form's
    // origin refuses it.
    place.settings_key(&place.key_of("chuck"));
    let page = served(&place, &[NAME]);
    let before = place.log();
    let target = format!("{NAME}@{v1}");
    let response = page.post(&target, "https://example.com", "paragraph=3&words=Hello");
    assert_eq!(response.status, 403);
    assert!(
        response
            .body
            .contains("A note is sent from this page alone."),
        "{}",
        response.body
    );
    assert_eq!(place.log(), before);
}

/// The value of the attribute `name` of the first element of `html` that
/// holds it.
fn attribute<'a>(html: &'a str, name: &str) -> &'a str {
    let start = html
        .find(&format!(" {name}=\""))
        .unwrap_or_else(|| panic!("no {name}: {html}"))
        + name.len()
        + 3;
    let rest = &html[start..];
    &rest[..rest.find('"').unwrap()]
}

/// The `Origin` that a browser sends with a form that a page of `own`
/// posts to `own`, under the page's referrer policy `policy` (Fetch,
/// "append a request `Origin` header"): `null` under `no-referrer`, and
/// `own` under each other policy, as `own` is `http://127.0.0.1:<port>`,
/// an origin that the browser trusts.
fn origin_of_the_form(policy: &str, own: &str) -> String {
    match policy {
        "no-referrer" => "null".to_owned(),
        _ => own.to_owned(),
    }
}

/// A note sent from the page's form is committed, and the
/// answer sends the browser back to its paragraph.
#[test]
fn a_note_sent_from_the_pages_form() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let page = served(&place, &[NAME]);
    let shown = page.page(NAME);
    let policy = shown.header("Referrer-Policy").unwrap().to_owned();
    let html = shown.body;
    let meta = &html[html.find("<meta name=\"referrer\"").unwrap()..];
    assert_eq!(attribute(meta, "content"), policy, "{html}");
    let form = paragraph(&html, 3);
    let action = attribute(&form, "action").to_owned();
    assert_eq!(
        attribute(&form[form.find("name=\"paragraph\"").unwrap()..], "value"),
        "3"
    );
    let origin = origin_of_the_form(&policy, &format!("http://{}", page.host()));
    let response = page.send(
        "POST",
        &action,
        &[("Host", &page.host()), ("Origin", &origin)],
        "paragraph=3&words=Say+what+a+drive+is.",
    );
    assert_eq!(response.status, 303, "{policy}: {}", response.body);
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["act"], "noted");
    let location = response.header("Location").unwrap();
    let (path, at) = location.split_once('#').unwrap();
    assert_eq!(at, "p3");
    assert!(paragraph(&page.get(path).body, 3).contains(DRIVE));
}

/// A form of another site, or of none, is refused, and the log does not
/// change.
#[test]
fn a_form_of_another_site_with_no_referrer() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let page = served(&place, &[NAME]);
    let before = place.log();
    let target = format!("{NAME}@{v1}");
    for origin in ["null", "http://localhost", "http://127.0.0.1"] {
        let response = page.post(&target, origin, "paragraph=3&words=Hello");
        assert_eq!(response.status, 403, "{origin}");
        assert!(
            response
                .body
                .contains("A note is sent from this page alone."),
            "{origin}: {}",
            response.body
        );
    }
    assert_eq!(place.log(), before);
    // The page's own origin is the one that writes the note.
    let own = format!("http://127.0.0.1:{}", page.port);
    let response = page.post(&target, &own, "paragraph=3&words=Hello");
    assert!(
        response.status < 400,
        "{}: {}",
        response.status,
        response.body
    );
    assert_eq!(place.log().len(), before.len() + 1);
}

/// The key of Boom's settings says whose page it is, as the settings are
/// at each request, and with none a page of two persons gives no form
/// (who-signed-is-read-from-the-key).
#[test]
fn the_key_of_the_settings_says_whose_page_it_is() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    place.narrative(NAME, TITLE, NARRATIVE, &[]);
    let page = served(&place, &[NAME]);
    let body = page.page(NAME).body;
    assert!(!body.contains("<form method=\"post\""), "{body}");
    assert!(body.contains(NO_WRITER), "{body}");
    assert!(!body.contains("--person"), "{body}");
    for (person, key) in [("bo", &bo), ("ada", &ada)] {
        place.settings_key(key);
        let body = page.page(NAME).body;
        assert!(
            body.contains(&format!("Write a note on ¶1 as {person}\"")),
            "{person}: {body}"
        );
    }
}

/// `boom page` takes no name of a person, and says in one line that the
/// key does, before it opens a store.
#[test]
fn a_person_named_to_the_page() {
    let place = Place::new();
    let outcome = place.run(&["page", "--no-open", "--person", "ada"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(
        outcome.stderr,
        "boom: refused: the key of Boom's settings says who writes on the page: boom page takes no --person\n"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
    let help = place.run_bare(&["page", "--help"]).stdout;
    assert!(!help.contains("--person"), "{help}");
}

#[test]
fn the_design_book_served() {
    let place = Place::new();
    book_store(&place);
    let page = served(&place, &[]);
    assert!(
        page.url.ends_with(&format!("/{}/", page.token)),
        "{}",
        page.url
    );
    let response = page.get(&format!("/{}/", page.token));
    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response.body.contains("Part I. The system"),
        "{}",
        response.body
    );
}

#[test]
fn a_view_served() {
    let place = Place::new();
    book_store(&place);
    let page = served(&place, &["--view", BOOK]);
    assert!(page.url.ends_with(&format!("/v/{BOOK}")), "{}", page.url);
    let response = page.get(&format!("/{}/v/{BOOK}", page.token));
    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("<h1>The design book of Boomdrive</h1>"),
        "{}",
        response.body
    );
}

#[test]
fn a_view_that_is_not_an_outline() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let outcome = place.run(&["page", "--view", NAME, "--no-open"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("--view names an outline"),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
}

// The shell, the book's sidebar and the search: one shell for each view,
// which runs no script.

/// The part of `html` from `start` to the next `end`.
fn between(html: &str, start: &str, end: &str) -> String {
    let at = html
        .find(start)
        .unwrap_or_else(|| panic!("no {start}: {html}"));
    let rest = &html[at..];
    rest[..rest.find(end).unwrap()].to_owned()
}

/// The bar of a page.
fn bar(html: &str) -> String {
    between(html, "<header class=\"bar\">", "</header>")
}

/// The sidebar of a page.
fn side(html: &str) -> String {
    between(html, "<nav class=\"side\"", "</nav>")
}

/// The HTML of the page of the search `query`, as the function gives it.
fn search_html(place: &Place, query: &str) -> String {
    let context = Context {
        base: "/t".to_owned(),
        person: None,
        ..Context::default()
    };
    Store::open(&place.location())
        .unwrap()
        .read(|conn| boom::page::search_page(conn, query, &context))
        .unwrap()
}

/// The number of the log's last entry.
fn last_entry(place: &Place) -> u64 {
    place.log().len() as u64
}

/// The item of the claim `name` in `html`, a page of a search.
fn found_claim(html: &str, name: &str) -> String {
    between(html, &format!("<li data-claim=\"{name}\">"), "</li>")
}

#[test]
fn the_bar_of_a_narratives_page() {
    let place = Place::new();
    book_store(&place);
    let html = html(&place, NAME, None, None);
    let bar = bar(&html);
    assert!(
        bar.contains("<a href=\"/t/\" aria-current=\"page\">The book</a>"),
        "{bar}"
    );
    assert!(
        bar.contains("<a href=\"/t/claims/\">The claims</a>"),
        "{bar}"
    );
    assert!(
        bar.contains("<form class=\"search\" role=\"search\" method=\"get\" action=\"/t/search\">"),
        "{bar}"
    );
    assert!(bar.contains("name=\"q\""), "{bar}");
    assert!(
        bar.contains(&format!("entry {}", last_entry(&place))),
        "{bar}"
    );
}

#[test]
fn the_bar_of_a_search() {
    let place = Place::new();
    book_store(&place);
    let html = search_html(&place, "bolt");
    let bar = bar(&html);
    assert!(bar.contains("href=\"/t/\""), "{bar}");
    assert!(bar.contains("href=\"/t/claims/\""), "{bar}");
    assert!(!bar.contains("aria-current"), "{bar}");
    assert!(bar.contains("value=\"bolt\""), "{bar}");
}

#[test]
fn the_order_of_the_views() {
    let place = Place::new();
    book_store(&place);
    let html = book_html(&place, None);
    let views = between(&bar(&html), "<nav class=\"views\"", "</nav>");
    let waiting = views.find(">Waiting on you<").unwrap();
    assert_eq!(views.find("<a "), views[..waiting].rfind("<a "), "{views}");
    let book = views.find(">The book<").unwrap();
    assert!(waiting < book, "{views}");
    assert!(book < views.find(">The claims<").unwrap(), "{views}");
}

#[test]
fn the_sidebar_of_a_narratives_page() {
    let place = Place::new();
    book_store(&place);
    let html = html(&place, NAME, None, None);
    let side = side(&html);
    let part_one = side
        .find("<p class=\"part\">Part I. The system</p>")
        .unwrap();
    let log = side.find(&format!("href=\"/t/n/{LOG}\"")).unwrap();
    let part_two = side
        .find("<p class=\"part\">Part II. The repositories</p>")
        .unwrap();
    let chapter = side.find("<p class=\"chapter\">boom</p>").unwrap();
    let end_to_end = side.find(&format!("href=\"/t/n/{NAME}\"")).unwrap();
    assert!(
        part_one < log && log < part_two && part_two < chapter && chapter < end_to_end,
        "{side}"
    );
    assert!(side.contains(TITLE), "{side}");
    assert!(side.contains("The drive&#39;s log"), "{side}");
}

#[test]
fn a_section_of_a_context() {
    let place = Place::new();
    book_store(&place);
    place.json(&[
        "propose",
        "context",
        "sluice-host-process",
        "The host process of the queue.",
        "--path",
        "sluice:crates/sluice/src/host/**",
        "--provenance",
        "run-1",
    ]);
    place.narrative(
        "the-merge-queue",
        "The merge queue",
        "A queue.\n",
        &["--context", "sluice-host-process"],
    );
    let html = html(&place, NAME, None, None);
    let side = side(&html);
    let chapter = side.find("<p class=\"chapter\">sluice</p>").unwrap();
    let section = side
        .find("<p class=\"section\">sluice-host-process</p>")
        .unwrap();
    let queue = side.find("href=\"/t/n/the-merge-queue\"").unwrap();
    assert!(chapter < section && section < queue, "{side}");
}

#[test]
fn narratives_only() {
    let place = Place::new();
    book_store(&place);
    let html = book_html(&place, None);
    assert!(!side(&html).contains(STATUS), "{html}");
    assert!(!html.contains(STATUS), "{html}");
}

#[test]
fn the_current_narrative() {
    let place = Place::new();
    book_store(&place);
    let html = html(&place, NAME, None, None);
    let side = side(&html);
    assert!(
        side.contains(&format!("href=\"/t/n/{NAME}\" aria-current=\"page\"")),
        "{side}"
    );
    assert_eq!(side.matches("aria-current").count(), 1, "{side}");
}

#[test]
fn the_sidebar_of_the_book_page() {
    let place = Place::new();
    book_store(&place);
    let html = book_html(&place, None);
    let side = side(&html);
    for name in [LOG, NAME, RECORDS] {
        assert!(side.contains(&format!("href=\"/t/n/{name}\"")), "{side}");
    }
    assert!(!side.contains("aria-current"), "{side}");
}

#[test]
fn a_narrative_that_the_outline_does_not_hold() {
    let place = Place::new();
    book_store(&place);
    place.narrative(
        "boom-for-a-reader",
        "Boom, for a reader",
        "A short one.\n",
        &["--repository", "boom"],
    );
    let html = html(&place, NAME, None, None);
    let side = side(&html);
    let chapter = &side[side.find("<p class=\"chapter\">boom</p>").unwrap()..];
    let last = chapter.rfind("<li>").unwrap();
    let item = &chapter[last..];
    assert!(
        item.starts_with("<li><a href=\"/t/n/boom-for-a-reader\">"),
        "{chapter}"
    );
    assert!(item.contains("not in the outline"), "{item}");
    let held = between(chapter, &format!("<li><a href=\"/t/n/{RECORDS}\""), "</li>");
    assert!(!held.contains("not in the outline"), "{held}");
}

#[test]
fn the_sidebar_of_a_versions_page() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let v2 = version(&place.narrative(
        NAME,
        TITLE,
        &format!("{NARRATIVE}\nOne more.\n"),
        &["--amends", &v1],
    ));
    assert_ne!(v1, v2);
    let html = html(&place, NAME, Some(&v1), None);
    assert!(
        side(&html).contains(&format!("href=\"/t/n/{NAME}\" aria-current=\"page\"")),
        "{html}"
    );
}

#[test]
fn a_claim_found() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let status = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let html = search_html(&place, "status events");
    let item = found_claim(&html, STATUS);
    assert!(
        item.contains(&format!(
            "invariant <a href=\"/t/claims/{STATUS}@{status}\"><code>{STATUS}@{status}</code></a>"
        )),
        "{item}"
    );
    assert!(item.contains("accepted"), "{item}");
    assert!(item.contains("A record never holds its status."), "{item}");
}

#[test]
fn no_word_to_search() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/search?q=%2A%2A%2A", page.token));
    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        response
            .body
            .contains("boom search needs a word holding a letter or a digit"),
        "{}",
        response.body
    );
    assert!(!response.body.contains("data-claim"), "{}", response.body);
    assert!(!response.body.contains("<ul class=\"list found\">"));
}

#[test]
fn a_word_in_a_narratives_paragraph() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(
        NAME,
        TITLE,
        "# Boom\n\nOne.\n\nTwo.\n\nThe views replay the log.\n\nA replay again.\n",
        &["--repository", "boom"],
    );
    let html = search_html(&place, "replay");
    let item = item(&html, NAME);
    assert!(item.contains(&format!("href=\"/t/n/{NAME}#p4\"")), "{item}");
    assert!(item.contains("The views replay the log."), "{item}");
    assert!(!item.contains("A replay again."), "{item}");
}

#[test]
fn a_narrative_that_is_proposed() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(
        RECORDS,
        "Boom's change record",
        "A record.\n\nA bolt lands.\n",
        &["--repository", "boom"],
    );
    let html = search_html(&place, "bolt");
    let item = item(&html, RECORDS);
    assert!(
        item.contains(&format!("href=\"/t/n/{RECORDS}#p2\"")),
        "{item}"
    );
    assert!(item.contains("proposed"), "{item}");
}

#[test]
fn words_in_two_paragraphs() {
    let place = Place::new();
    place.made_by("chuck");
    place.narrative(
        RECORDS,
        "Boom's change record",
        "A record.\n\nA bolt waits.\n\nThree.\n\nFour.\n\nThe landing comes.\n",
        &["--repository", "boom"],
    );
    let html = search_html(&place, "bolt landing");
    let item = item(&html, RECORDS);
    assert!(item.contains(&format!("href=\"/t/n/{RECORDS}\"")), "{item}");
    assert!(!item.contains("#p"), "{item}");
}

#[test]
fn an_included_claims_link() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let status = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let html = html(&place, NAME, None, None);
    assert!(
        paragraph(&html, 3).contains(&format!(
            "<a href=\"/t/claims/{STATUS}@{status}\"><code>{STATUS}@{status}</code></a>"
        )),
        "{html}"
    );
}

#[test]
fn an_included_claim_out_of_date() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let status = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let chuck = place.key("chuck", 7);
    let newer = place.amended(STATUS, "A record never holds its own status.", &status);
    place.accepted(STATUS, &newer, &chuck);
    let html = html(&place, NAME, Some(&v1), None);
    let third = paragraph(&html, 3);
    assert!(
        third.contains(&format!("href=\"/t/claims/{STATUS}@{status}\"")),
        "{third}"
    );
    assert!(
        third.contains(&format!("out of date: accepted now {newer}")),
        "{third}"
    );
}

/// Asserts that a response holds no script and no URL of another host,
/// and gives the policy header.
fn runs_no_script(response: &Response) {
    assert_eq!(response.status, 200, "{}", response.body);
    assert!(
        !response.body.to_lowercase().contains("<script"),
        "{}",
        response.body
    );
    assert!(!response.body.contains("//"), "{}", response.body);
    assert_eq!(response.header("Content-Security-Policy"), Some(POLICY));
}

#[test]
fn the_page_of_a_search() {
    let place = Place::new();
    book_store(&place);
    let page = served(&place, &[]);
    runs_no_script(&page.get(&format!("/{}/search?q=bolt", page.token)));
}

#[test]
fn the_book_page() {
    let place = Place::new();
    book_store(&place);
    let page = served(&place, &[]);
    runs_no_script(&page.get(&format!("/{}/", page.token)));
}

// The views of the claims.

/// Proposes a claim of `kind` named `name` with `extra`, a decision with
/// a body, giving its version.
fn claim_of(place: &Place, kind: &str, name: &str, words: &str, extra: &[&str]) -> String {
    let body;
    let mut args = vec!["propose", kind, name, words];
    if kind == "decision" && !extra.contains(&"--body") {
        body = place.decision_body();
        args.extend(["--body", body.as_str()]);
    }
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    version(&place.json(&args))
}

/// Proposes and accepts a claim of `kind`, giving its version.
fn accepted_of(
    place: &Place,
    key: &str,
    kind: &str,
    name: &str,
    words: &str,
    extra: &[&str],
) -> String {
    let v = claim_of(place, kind, name, words, extra);
    place.accepted(name, &v, key);
    v
}

/// The context `sluice-host-process` with `glob`, accepted.
fn host_context(place: &Place, key: &str, glob: &str) -> String {
    accepted_of(
        place,
        key,
        "context",
        HOST,
        "The host process of the queue.",
        &["--path", glob],
    )
}

const HOST: &str = "sluice-host-process";
const WORDS: &str = "the-status-words";
const BINDS: &str = "only-an-accepted-version-binds-work";

impl Served {
    /// The view or page at `path` under the token.
    pub(super) fn at(&self, path: &str) -> Response {
        self.get(&format!("/{}/{path}", self.token))
    }

    fn base(&self) -> String {
        format!("/{}", self.token)
    }
}

/// The part of `html` from the item of the claim `name` to its end.
fn claim_item(html: &str, name: &str) -> String {
    let start = html
        .find(&format!("data-claim=\"{name}\""))
        .unwrap_or_else(|| panic!("no item {name}: {html}"));
    let rest = &html[start..];
    rest[..rest.find("</div>\n").unwrap_or(rest.len())].to_owned()
}

/// The part of `html` under "Proposed, binding nothing", or nothing.
fn waiting(html: &str) -> String {
    html.find("<section class=\"waiting\"")
        .map(|start| {
            let rest = &html[start..];
            rest[..rest.find("</section>").unwrap()].to_owned()
        })
        .unwrap_or_default()
}

/// The part of `html` after "Proposed, binding nothing".
fn levels_part(html: &str) -> String {
    let main = &html[html.find("<main>").unwrap()..];
    match main.find("</section>") {
        Some(end) => main[end..].to_owned(),
        None => main.to_owned(),
    }
}

#[test]
fn the_bar_of_the_rules_view() {
    let place = Place::new();
    place.made_by("chuck");
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    let bar = bar(&html);
    let base = page.base();
    for (words, path) in [
        ("The book", "/"),
        ("The rules", "/rules"),
        ("The decisions", "/decisions"),
        ("The terms", "/terms"),
        ("The claims", "/claims/"),
    ] {
        assert!(
            bar.contains(&format!("href=\"{base}{path}\"")),
            "{words}: {bar}"
        );
    }
    assert!(
        bar.contains(&format!(
            "<a href=\"{base}/rules\" aria-current=\"page\">The rules</a>"
        )),
        "{bar}"
    );
    assert_eq!(bar.matches("aria-current").count(), 1, "{bar}");
}

#[test]
fn the_sidebar_of_a_view() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    for name in ["a-one", "a-two", "a-three", "a-four"] {
        accepted_of(
            &place,
            &chuck,
            "invariant",
            name,
            "It holds.",
            &["--repository", "boom"],
        );
    }
    accepted_of(
        &place,
        &chuck,
        "assumption",
        "a-five",
        "It is so.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let side = side(&page.at("rules").body);
    assert!(
        side.contains(&format!(
            "<a href=\"{}/rules#boom\">boom <span class=\"count\">5</span>",
            page.base()
        )),
        "{side}"
    );
}

#[test]
fn a_rule_of_a_repository() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let body = place.file("status.md", "Breaks it: a status field.\n");
    let v1 = accepted_of(
        &place,
        &chuck,
        "invariant",
        STATUS,
        "A record never holds its status.",
        &["--repository", "boom", "--body", &body],
    );
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    let chapter = &html[html.find("<h3 id=\"boom\">").expect("the chapter boom")..];
    let item = claim_item(chapter, STATUS);
    assert!(
        item.contains(&format!("href=\"{}/claims/{STATUS}@{v1}\"", page.base())),
        "{item}"
    );
    assert!(item.contains("A record never holds its status."), "{item}");
    assert!(
        item.contains("<details><summary>details</summary>"),
        "{item}"
    );
    assert!(item.contains("Breaks it: a status field."), "{item}");
}

#[test]
fn a_rule_of_a_context() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    host_context(&place, &chuck, "sluice:crates/sluice/src/host/**");
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "one-host-process",
        "One process.",
        &["--context", HOST],
    );
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    let chapter = html.find("<h3 id=\"sluice\">").expect("the chapter sluice");
    let section = html
        .find(&format!("<h4 id=\"sluice/{HOST}\""))
        .expect("the section");
    let item = html.find("data-claim=\"one-host-process\"").unwrap();
    assert!(chapter < section && section < item, "{html}");
}

#[test]
fn a_rule_of_two_repositories() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "both-hold",
        "Both hold it.",
        &["--repository", "boom", "--repository", "sluice"],
    );
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    let boom = html.find("<h3 id=\"boom\">").unwrap();
    let sluice = html.find("<h3 id=\"sluice\">").unwrap();
    let main = levels_part(&html);
    assert_eq!(
        main.matches("data-claim=\"both-hold\"").count(),
        2,
        "{html}"
    );
    let first = html.find("data-claim=\"both-hold\"").unwrap();
    let last = html.rfind("data-claim=\"both-hold\"").unwrap();
    assert!(boom < first && first < sluice && sluice < last, "{html}");
}

#[test]
fn not_a_rule() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    accepted_of(
        &place,
        &chuck,
        "term",
        "bolt",
        "A batch of units.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    assert!(!html.contains(WORDS), "{html}");
    assert!(!html.contains("data-claim=\"bolt\""), "{html}");
}

#[test]
fn the_rules_of_boom() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "of-the-system",
        "It holds.",
        &["--system"],
    );
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "of-boom",
        "It holds.",
        &["--repository", "boom"],
    );
    accepted_of(
        &place,
        &chuck,
        "assumption",
        "boom-assumes",
        "It is so.",
        &["--repository", "boom"],
    );
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "of-sluice",
        "It holds.",
        &["--repository", "sluice"],
    );
    let query = place.json(&["query", "--repository", "boom"]);
    let mut expected: Vec<String> = query["claims"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|claim| matches!(claim["kind"].as_str(), Some("invariant" | "assumption")))
        .map(|claim| claim["name"].as_str().unwrap().to_owned())
        .collect();
    expected.sort();
    assert_eq!(expected, ["boom-assumes", "of-boom", "of-the-system"]);
    let page = served(&place, &[]);
    let html = page.at("rules?repository=boom").body;
    let main = levels_part(&html);
    let mut given: Vec<String> = main
        .split("data-claim=\"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').unwrap()].to_owned())
        .collect();
    given.sort();
    given.dedup();
    assert_eq!(given, expected, "{html}");
}

#[test]
fn decisions_in_the_order_accepted() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    accepted_of(
        &place,
        &chuck,
        "decision",
        "a-term-binds-one-repository",
        "A term binds one repository.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions").body;
    let chapter = &html[html.find("<h3 id=\"boom\">").unwrap()..];
    let words = chapter.find(&format!("data-claim=\"{WORDS}\"")).unwrap();
    let term = chapter
        .find("data-claim=\"a-term-binds-one-repository\"")
        .unwrap();
    assert!(words < term, "{chapter}");
    assert!(
        claim_item(chapter, WORDS).contains("accepted 20"),
        "{chapter}"
    );
}

#[test]
fn a_newer_version_proposed() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = accepted_of(
        &place,
        &chuck,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    claim_of(
        &place,
        "decision",
        WORDS,
        "The four status words.",
        &["--amends", &v1],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions").body;
    let item = claim_item(&levels_part(&html), WORDS);
    assert!(item.contains(&format!("{WORDS}@{v1}")), "{item}");
    assert!(item.contains("a newer version is proposed"), "{item}");
}

#[test]
fn a_term_in_the_terms_view() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "term",
        "bolt",
        "A set of units that land together.",
        &["--repository", "sluice", "--replaces", "batch"],
    );
    let page = served(&place, &[]);
    let html = page.at("terms").body;
    let chapter = &html[html.find("<h3 id=\"sluice\">").unwrap()..];
    let item = claim_item(chapter, "bolt");
    assert!(
        item.contains("A set of units that land together."),
        "{item}"
    );
    assert!(!html.contains("batch"), "{html}");
}

#[test]
fn the_page_of_a_term() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "term",
        "bolt",
        "A set of units that land together.",
        &["--repository", "sluice", "--replaces", "batch"],
    );
    let page = served(&place, &[]);
    let html = page.at("claims/bolt").body;
    assert!(html.contains("It replaces <code>batch</code>."), "{html}");
}

#[test]
fn every_kind() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let boom = ["--repository", "boom"];
    accepted_of(
        &place,
        &chuck,
        "context",
        "boom-store",
        "The store.",
        &["--path", "boom:crates/boom/src/store.rs"],
    );
    accepted_of(&place, &chuck, "term", "e-term", "A word.", &boom);
    accepted_of(
        &place,
        &chuck,
        "assumption",
        "d-assumption",
        "It is so.",
        &boom,
    );
    accepted_of(&place, &chuck, "decision", "c-decision", "A choice.", &boom);
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "b-invariant",
        "It holds.",
        &boom,
    );
    place.narrative(NAME, TITLE, NARRATIVE, &boom);
    let page = served(&place, &[]);
    let html = page.at("claims/").body;
    let chapter = &html[html.find("<h3 id=\"boom\">").unwrap()..];
    let chapter = &chapter[..chapter.find("<h4").unwrap_or(chapter.len())];
    let places: Vec<usize> = [
        "b-invariant",
        "c-decision",
        "d-assumption",
        "e-term",
        "boom-store",
    ]
    .iter()
    .map(|name| {
        chapter
            .find(&format!("data-claim=\"{name}\""))
            .unwrap_or_else(|| panic!("no {name}: {chapter}"))
    })
    .collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{chapter}");
    assert!(!html.contains(&format!("data-claim=\"{NAME}\"")), "{html}");
}

#[test]
fn a_contexts_section() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    host_context(&place, &chuck, "sluice:crates/host/**");
    let page = served(&place, &[]);
    let html = page.at("rules").body;
    let section = &html[html.find(&format!("<h4 id=\"sluice/{HOST}\"")).unwrap()..];
    let section = &section[..section.find("</p>").unwrap()];
    assert!(
        section.contains("<code>sluice:crates/host/**</code>"),
        "{section}"
    );
}

#[test]
fn a_contexts_page() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    host_context(&place, &chuck, "sluice:crates/host/**");
    let on = ["--context", HOST];
    accepted_of(&place, &chuck, "invariant", "host-one", "One.", &on);
    accepted_of(&place, &chuck, "invariant", "host-two", "Two.", &on);
    accepted_of(&place, &chuck, "decision", "host-choice", "A choice.", &on);
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{HOST}")).body;
    assert!(
        html.contains("<code>sluice:crates/host/**</code>"),
        "{html}"
    );
    for name in ["host-one", "host-two", "host-choice"] {
        assert!(
            html.contains(&format!("href=\"{}/claims/{name}@", page.base())),
            "{name}: {html}"
        );
    }
}

#[test]
fn a_proposed_decision() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = claim_of(
        &place,
        "decision",
        BINDS,
        "Only an accepted version binds work.",
        &["--system"],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions").body;
    let waiting = waiting(&html);
    let group = waiting
        .find("<h3 class=\"group\">system</h3>")
        .expect("the group of the whole system");
    let item = claim_item(&waiting[group..], BINDS);
    assert!(
        item.contains("<span class=\"mark\">proposed</span>"),
        "{item}"
    );
    assert!(
        item.contains(&format!("boom accept {BINDS}@{v1}")),
        "{item}"
    );
    assert!(
        html.find("Proposed, binding nothing").unwrap() < html.find("<h2 id=\"system\">").unwrap(),
        "{html}"
    );
}

#[test]
fn one_command_for_every_proposal() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = claim_of(
        &place,
        "decision",
        BINDS,
        "Only an accepted version binds work.",
        &["--system"],
    );
    let v2 = claim_of(
        &place,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let waiting = waiting(&page.at("decisions").body);
    let head = &waiting[..waiting.find("<h3").unwrap()];
    let command = between(head, "boom accept", "</pre>");
    assert!(command.contains(&format!("{BINDS}@{v1}")), "{command}");
    assert!(command.contains(&format!("{WORDS}@{v2}")), "{command}");
}

#[test]
fn a_rejected_version() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = claim_of(
        &place,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    place.json(&[
        "reject",
        &format!("{WORDS}@{v1}"),
        "--reason",
        "Not yet.",
        "--key",
        &chuck,
    ]);
    let page = served(&place, &[]);
    for view in ["decisions", "claims/", "rules"] {
        let html = page.at(view).body;
        assert!(
            !html.contains(&format!("data-claim=\"{WORDS}\"")),
            "{view}: {html}"
        );
    }
}

#[test]
fn nothing_proposed() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    claim_of(
        &place,
        "invariant",
        "a-rule",
        "It holds.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions").body;
    assert!(!html.contains("Proposed, binding nothing"), "{html}");
}

#[test]
fn the_page_of_a_proposed_decision() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = claim_of(
        &place,
        "decision",
        BINDS,
        "Only an accepted version binds work.",
        &["--system"],
    );
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{BINDS}@{v1}")).body;
    assert!(html.contains("proposed, binds nothing"), "{html}");
    assert!(
        html.contains(&format!("boom accept {BINDS}@{v1}")),
        "{html}"
    );
    assert!(
        html.contains(&format!("boom reject {BINDS}@{v1} --reason")),
        "{html}"
    );
    // The page's settings name no key, so it gives no form that ends the
    // round; a note takes no key, so each paragraph has its note form.
    assert!(!html.contains("waiting/act"), "{html}");
    assert!(html.contains("/note\" data-at=\"p1\""), "{html}");
}

#[test]
fn the_page_of_an_invariant() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let page = served(&place, &[]);
    let response = page.at(&format!("claims/{STATUS}"));
    assert_eq!(response.status, 200, "{}", response.body);
    let html = response.body;
    assert!(
        html.contains(&format!("invariant <code>{STATUS}@{v1}</code>")),
        "{html}"
    );
    assert!(
        html.contains("<span class=\"status\">accepted</span>"),
        "{html}"
    );
    assert!(html.contains("A record never holds its status."), "{html}");
    assert!(
        html.contains(&format!("href=\"{}/n/{NAME}#p3\"", page.base())),
        "{html}"
    );
    assert!(
        bar(&html).contains(&format!(
            "<a href=\"{}/claims/\" aria-current=\"page\">",
            page.base()
        )),
        "{html}"
    );
}

#[test]
fn no_such_claim() {
    let place = Place::new();
    place.made_by("chuck");
    let page = served(&place, &[]);
    assert_eq!(page.at("claims/no-such-claim").status, 404);
}

#[test]
fn a_superseded_and_a_rejected_version() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = accepted_of(
        &place,
        &chuck,
        "invariant",
        STATUS,
        "A record never holds its status.",
        &["--repository", "boom"],
    );
    let v2 = place.amended(STATUS, "A record never holds its own status.", &v1);
    place.accepted(STATUS, &v2, &chuck);
    let v3 = place.amended(STATUS, "A record holds its standing.", &v2);
    place.json(&[
        "reject",
        &format!("{STATUS}@{v3}"),
        "--reason",
        "says standing",
        "--key",
        &chuck,
    ]);
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{STATUS}")).body;
    let versions = between(&html, "<p class=\"versions\">", "</p>");
    assert!(versions.contains(&v2), "{versions}");
    assert!(
        !versions.contains(&v1) && !versions.contains(&v3),
        "{versions}"
    );
    let history = between(&html, "<details class=\"history\">", "</details>");
    let first = between(&history, &format!("<li data-version=\"{v1}\">"), "</li>");
    assert!(first.contains("superseded"), "{first}");
    let third = between(&history, &format!("<li data-version=\"{v3}\">"), "</li>");
    assert!(third.contains("rejected"), "{third}");
    assert!(third.contains("says standing"), "{third}");
}

#[test]
fn a_claim_named_as_a_source() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = accepted_of(
        &place,
        &chuck,
        "invariant",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    let meant = format!("{WORDS}@{v1}");
    claim_of(
        &place,
        "decision",
        BINDS,
        "Only an accepted version binds work.",
        &["--system", "--source", &meant],
    );
    let v2 = place.amended(WORDS, "The four status words.", &v1);
    place.accepted(WORDS, &v2, &chuck);
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{WORDS}")).body;
    let named = between(&html, "<ul class=\"edges\" id=\"named-by\">", "</ul>");
    let item = between(&named, &format!("<li data-claim=\"{BINDS}\">"), "</li>");
    assert!(item.contains(&format!("<code>@{v1}</code>")), "{item}");
    assert!(
        item.contains(&format!("out of date: accepted now {v2}")),
        "{item}"
    );
}

#[test]
fn a_kept_file() {
    let place = Place::new();
    place.made_by("chuck");
    let brief = place.file("claim-status-brief.md", "The brief.\n");
    claim_of(
        &place,
        "invariant",
        WORDS,
        "The status words.",
        &["--repository", "boom", "--origin", &brief],
    );
    let fingerprint = boom::sha256_hex(b"The brief.\n");
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{WORDS}")).body;
    let origin = between(&html, "<h2>Origin</h2>", "</ul>");
    assert!(origin.contains("claim-status-brief.md"), "{origin}");
    assert!(origin.contains(&fingerprint), "{origin}");
    assert!(
        origin.contains(&format!("boom show --artifact {fingerprint}")),
        "{origin}"
    );
    assert!(!origin.contains("href"), "{origin}");
}

#[test]
fn a_note_on_a_paragraph_that_includes_the_claim() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let events = "events-are-appended-never-changed";
    accepted_of(
        &place,
        &chuck,
        "invariant",
        events,
        "boom appends an event.",
        &["--system"],
    );
    let v1 = version(&place.narrative(
        LOG,
        "The drive's log",
        &format!("# The log\n\nEach entry stays: `{events}`.\n"),
        &["--system", "--includes", events],
    ));
    place.noted(&format!("{LOG}@{v1}"), 2, DRIVE);
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{events}")).body;
    let narratives = between(&html, "<h2>Narratives that include it</h2>", "</ul>\n");
    let note = between(&narratives, "<li class=\"note-of\">", "</li>");
    assert!(note.contains(DRIVE), "{note}");
    assert!(note.contains(" · open"), "{note}");
    assert!(note.contains("chuck"), "{note}");
    assert!(note.contains(" UTC"), "{note}");
    assert!(
        note.contains(&format!("href=\"{}/n/{LOG}#p2\"", page.base())),
        "{note}"
    );
}

#[test]
fn the_proposed_decisions_of_boom() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    claim_of(
        &place,
        "decision",
        "of-the-system",
        "A choice.",
        &["--system"],
    );
    claim_of(
        &place,
        "decision",
        "of-boom",
        "A choice.",
        &["--repository", "boom"],
    );
    claim_of(
        &place,
        "decision",
        "of-sluice",
        "A choice.",
        &["--repository", "sluice"],
    );
    accepted_of(
        &place,
        &chuck,
        "decision",
        "boom-accepted",
        "A choice.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions?status=proposed&repository=boom").body;
    let main = &html[html.find("<main>").unwrap()..];
    assert!(main.contains("data-claim=\"of-the-system\""), "{main}");
    assert!(main.contains("data-claim=\"of-boom\""), "{main}");
    assert!(!main.contains("data-claim=\"of-sluice\""), "{main}");
    assert!(!main.contains("data-claim=\"boom-accepted\""), "{main}");
}

#[test]
fn a_search_in_the_rules_view() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    accepted_of(
        &place,
        &chuck,
        "invariant",
        STATUS,
        "A record never holds its status.",
        &["--repository", "boom"],
    );
    accepted_of(
        &place,
        &chuck,
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        &["--repository", "boom"],
    );
    let searched = place.json(&["search", "RECORDS", "--all"]);
    assert_eq!(searched["claims"][0]["name"], STATUS);
    let page = served(&place, &[]);
    let main = levels_part(&page.at("rules?q=RECORDS").body);
    assert!(main.contains(&format!("data-claim=\"{STATUS}\"")), "{main}");
    assert!(
        !main.contains("data-claim=\"money-has-currency\""),
        "{main}"
    );
}

#[test]
fn a_proposed_claim_found() {
    let place = Place::new();
    place.made_by("chuck");
    claim_of(
        &place,
        "decision",
        "a-card-on-the-rail",
        "A waiting proposal is a card on the rail.",
        &["--repository", "boom"],
    );
    claim_of(
        &place,
        "decision",
        "another-choice",
        "Another choice.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let html = page.at("decisions?status=both&q=rail").body;
    let item = claim_item(&waiting(&html), "a-card-on-the-rail");
    assert!(
        item.contains("<span class=\"mark\">proposed</span>"),
        "{item}"
    );
    assert!(!html.contains("data-claim=\"another-choice\""), "{html}");
}

#[test]
fn a_kind_that_is_not_one() {
    let place = Place::new();
    place.made_by("chuck");
    let page = served(&place, &[]);
    let response = page.at("claims/?kind=rule");
    assert_eq!(response.status, 400, "{}", response.body);
    for kind in ["invariant", "decision", "assumption", "term", "context"] {
        assert!(response.body.contains(kind), "{kind}: {}", response.body);
    }
}

#[test]
fn a_claim_accepted_while_the_view_is_served() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = claim_of(
        &place,
        "decision",
        WORDS,
        "The status words.",
        &["--repository", "boom"],
    );
    let page = served(&place, &[]);
    let before = page.at("decisions").body;
    assert!(
        waiting(&before).contains(&format!("data-claim=\"{WORDS}\"")),
        "{before}"
    );
    place.accepted(WORDS, &v1, &chuck);
    let after = page.at("decisions").body;
    assert!(waiting(&after).is_empty(), "{after}");
    assert!(
        levels_part(&after).contains(&format!("data-claim=\"{WORDS}\"")),
        "{after}"
    );
}

#[test]
fn the_rules_view() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let page = served(&place, &[]);
    runs_no_script(&page.at("rules"));
}

#[test]
fn a_filters_value_given_back() {
    let place = Place::new();
    place.made_by("chuck");
    let page = served(&place, &[]);
    let html = page.at("claims/?q=%3Cb%3Ebolt%3C%2Fb%3E").body;
    assert!(html.contains("value=\"&lt;b&gt;bolt&lt;/b&gt;\""), "{html}");
    assert!(!html.contains("<b>"), "{html}");
}

// The view "Waiting on you", and what a narrative's page lists that its
// accept takes.

const MONEY: &str = "money-has-currency";
const CAUSE: &str = "names-no-plan";
const AMOUNTS: &str = "amounts-in-cents";

/// A store whose one person is chuck, with a narrative that includes one
/// proposed claim, a cause with one new version that names it, and one
/// other proposed claim; giving the narrative's version and the cause's.
/// A narrative batch, a revision and a ruling that wait: the versions of
/// the narrative, the cause and the ruling, and the key of chuck, who made
/// the store.
fn three_waiting(place: &Place) -> (String, String, String, String) {
    let chuck = place.made_by("chuck");
    place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &chuck);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Each amount names its currency.",
        "--amends",
        &money,
        "--cause",
        CAUSE,
        "--provenance",
        "run-2",
    ]);
    let amounts = place.proposed(AMOUNTS, "Amounts are kept in cents.");
    (story, cause, amounts, chuck)
}

/// What waits is a table of the store: the page's "Waiting on you" reads
/// the table `waiting`.
#[test]
fn the_view_of_what_waits_reads_its_table() {
    let place = Place::new();
    three_waiting(&place);
    let waits = |place: &Place| {
        let html = served(place, &[]).at("waiting").body;
        between(&bar(&html), "<nav class=\"views\"", "</nav>").to_owned()
    };
    assert!(
        waits(&place).contains("<span class=\"waits\">3</span>"),
        "{}",
        waits(&place)
    );
    place
        .sqlite()
        .execute(&format!("DELETE FROM waiting WHERE name = '{AMOUNTS}'"), [])
        .unwrap();
    assert!(
        waits(&place).contains("<span class=\"waits\">2</span>"),
        "{}",
        waits(&place)
    );
}

#[test]
fn the_view_of_three_batches() {
    let place = Place::new();
    let (story, cause, amounts, _) = three_waiting(&place);
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    let views = between(&bar(&html), "<nav class=\"views\"", "</nav>");
    assert!(
        views.contains("aria-current=\"page\">Waiting on you<span class=\"waits\">3</span></a>"),
        "{views}"
    );
    for shape in ["narrative", "revision", "ruling"] {
        assert!(
            html.contains(&format!("<span class=\"shape\">{shape}</span>")),
            "{shape}: {html}"
        );
    }
    assert!(
        html.contains(&format!("boom accept {NAME}@{story} --key &lt;key&gt;")),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "boom accept --cause {CAUSE}@{cause} --key &lt;key&gt;"
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!("href=\"/{}/n/{NAME}@{story}\"", page.token)),
        "{html}"
    );
    assert!(
        html.contains("1 narrative · 1 claim it includes is proposed"),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<pre class=\"command\">boom accept {NAME}@{story} {AMOUNTS}@{amounts} --cause {CAUSE}@{cause} --key &lt;key&gt;</pre>"
        )),
        "{html}"
    );
    assert!(
        html.contains("<code>boom accept --waiting</code> lists"),
        "{html}"
    );
    // With no key in Boom's settings, the page gives the line that names one.
    assert!(
        html.contains("key = { path = &quot;~/.ssh/&lt;your key&gt;&quot;")
            || html.contains("key = { path = \"~/.ssh/&lt;your key&gt;\""),
        "{html}"
    );
    // A revision gives each claim's old words and its new.
    assert!(
        html.contains("<del>Every amount names its currency.</del>"),
        "{html}"
    );
}

#[test]
fn a_narrative_batch_refused() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Too narrow.",
        "--key",
        &chuck,
    ]);
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(
        html.contains(&format!(
            "Boom refuses this accept: {STATUS}@{status} is rejected"
        )),
        "{html}"
    );
    assert!(
        !html.contains(&format!("boom accept {NAME}@{story} --key")),
        "{html}"
    );
}

#[test]
fn a_narrative_on_a_base_no_longer_accepted() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let first = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    place.accepted(NAME, &first, &chuck);
    let amending = |body: &str| {
        version(&place.narrative(
            NAME,
            TITLE,
            &format!("{NARRATIVE}\n{body}\n"),
            &["--amends", &first],
        ))
    };
    let one = amending("Boom keeps each claim.");
    let two = amending("Boom keeps every claim.");
    place.accepted(NAME, &two, &chuck);
    let why = format!(
        "{NAME}@{two} is accepted, and {NAME}@{one} builds on {NAME}@{first}: propose its words again amending {two}"
    );
    let html = after_body(&html(&place, NAME, Some(&one), Some("chuck")));
    assert!(
        html.contains(&format!("Boom refuses its accept: {why}.")),
        "{html}"
    );
    assert!(
        !html.contains(&format!("boom accept {NAME}@{one}")),
        "{html}"
    );
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(
        html.contains(&format!("Boom refuses this accept: {why}.")),
        "{html}"
    );
    assert!(
        !html.contains(&format!("boom accept {NAME}@{one}")),
        "{html}"
    );
}

#[test]
fn nothing_waits_on_the_page() {
    let place = Place::new();
    place.made_by("chuck");
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(html.contains("Nothing waits on you"), "{html}");
    let views = between(&bar(&html), "<nav class=\"views\"", "</nav>");
    assert!(!views.contains("class=\"waits\""), "{views}");
}

#[test]
fn what_the_accept_takes() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &chuck);
    let story = version(&place.narrative(
        NAME,
        TITLE,
        NARRATIVE,
        &["--includes", STATUS, "--includes", MONEY],
    ));
    let html = after_body(&html(&place, NAME, Some(&story), Some("chuck")));
    assert!(
        html.contains(&format!("boom accept {NAME}@{story} --key &lt;key&gt;")),
        "{html}"
    );
    assert!(
        html.contains("This accept takes 2 versions in one entry"),
        "{html}"
    );
    assert!(
        html.contains(&format!("<li>narrative <code>{NAME}@{story}</code></li>")),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<li>invariant <code>{STATUS}@{status}</code></li>"
        )),
        "{html}"
    );
    assert!(
        !html.contains(&format!("<code>{MONEY}@{money}</code></li>")),
        "{html}"
    );
}

#[test]
fn an_include_that_refuses_the_accept() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Too narrow.",
        "--key",
        &chuck,
    ]);
    let html = after_body(&html(&place, NAME, Some(&story), Some("chuck")));
    assert!(
        html.contains(&format!(
            "Boom refuses its accept: {STATUS}@{status} is rejected"
        )),
        "{html}"
    );
    assert!(
        !html.contains(&format!("boom accept {NAME}@{story}")),
        "{html}"
    );
}

/// Writes Boom's settings as `boom page` reads them in the place.
fn page_settings(place: &Place, text: &str) {
    let folder = place.dir.path().join("config").join("boom");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.toml"), text).unwrap();
}

#[test]
fn the_page_gives_the_persons_own_command() {
    let place = Place::new();
    let (story, cause, amounts, chuck) = three_waiting(&place);
    page_settings(&place, &format!("key = {{ path = \"{chuck}\" }}\n"));
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(!html.contains("--key &lt;key&gt;"), "{html}");
    assert!(
        html.contains(&format!(
            "<pre class=\"command\">boom accept {NAME}@{story}</pre>"
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<pre class=\"command\">boom accept --cause {CAUSE}@{cause}</pre>"
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<pre class=\"command\">boom accept {NAME}@{story} {AMOUNTS}@{amounts} --cause {CAUSE}@{cause}</pre>"
        )),
        "{html}"
    );
    assert!(html.contains("the key of chuck"), "{html}");
    // The page of a proposed claim gives the same command.
    let claim = page.at(&format!("claims/{AMOUNTS}@{amounts}")).body;
    assert!(
        claim.contains(&format!(
            "<pre class=\"command\">boom accept {AMOUNTS}@{amounts}</pre>"
        )),
        "{claim}"
    );
}

#[test]
fn the_person_picks_batches_into_one_command() {
    let place = Place::new();
    let (story, cause, _, chuck) = three_waiting(&place);
    page_settings(&place, &format!("key = {{ path = \"{chuck}\" }}\n"));
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(
        html.contains(&format!(
            "<form id=\"pick\" class=\"pick\" method=\"get\" action=\"/{}/waiting#picked\">",
            page.token
        )),
        "{html}"
    );
    for value in [
        format!("narrative-{NAME}"),
        format!("revision-{CAUSE}"),
        format!("ruling-{AMOUNTS}"),
    ] {
        assert!(
            html.contains(&format!(
                "<input type=\"checkbox\" form=\"pick\" name=\"pick\" value=\"{value}\">"
            )),
            "{value}: {html}"
        );
    }
    assert!(!html.contains("you picked"), "{html}");
    let picked = page
        .at(&format!(
            "waiting?pick=narrative-{NAME}&pick=revision-{CAUSE}&pick=ruling-gone"
        ))
        .body;
    assert!(
        picked.contains(&format!(
            "The 2 batches you picked, in one sign:</p><pre class=\"command\">boom accept {NAME}@{story} --cause {CAUSE}@{cause}</pre>"
        )),
        "{picked}"
    );
    assert!(
        picked.contains(&format!("value=\"narrative-{NAME}\" checked>")),
        "{picked}"
    );
    assert!(
        picked.contains(&format!("value=\"ruling-{AMOUNTS}\">")),
        "{picked}"
    );
}

#[test]
fn a_key_of_the_settings_that_the_store_does_not_register_is_given() {
    let place = Place::new();
    let (story, _, _, _) = three_waiting(&place);
    let stranger = place.key("stranger", 9);
    page_settings(&place, &format!("key = {{ path = \"{stranger}\" }}\n"));
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    assert!(
        html.contains(&format!("boom accept {NAME}@{story} --key &lt;key&gt;")),
        "{html}"
    );
}

/// The bytes of an SVG of the parts, which the tests of images name.
const PARTS_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg"><text>The parts</text></svg>"#;

/// The narrative `boom-end-to-end` of a store whose one person is chuck,
/// with the body `body` beside the image files `files`, giving its
/// version.
fn with_images(place: &Place, body: &str, files: &[(&str, &[u8])]) -> String {
    place.made_by("chuck");
    for (name, bytes) in files {
        std::fs::write(place.dir.path().join(name), bytes).unwrap();
    }
    version(&place.narrative(NAME, TITLE, body, &[]))
}

/// An image of a narrative shows on its page, served under the page's
/// token by its fingerprint.
#[test]
fn an_image_on_the_page() {
    let place = Place::new();
    let hex = boom::sha256_hex(PARTS_SVG.as_bytes());
    let v1 = with_images(
        &place,
        "# The parts\n\n![The parts](parts.svg)\n",
        &[("parts.svg", PARTS_SVG.as_bytes())],
    );
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    assert!(
        paragraph(&html, 2).contains(&format!(
            "<img src=\"/t/images/sha256-{hex}\" alt=\"The parts\">"
        )),
        "{html}"
    );
    assert!(!html.contains("[image: "), "{html}");
}

/// Each paragraph of the page holds the HTML that the judge's page gives
/// it at the page's image address, each included claim follows the
/// paragraph after which the judge's page gives it, and the claim that
/// no paragraph names follows the body.
#[test]
fn the_paragraphs_of_the_judges_page() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    place.accepted(STATUS, &status, &chuck);
    let appended = place.proposed("events-are-appended", "boom appends an event.");
    std::fs::write(place.dir.path().join("parts.svg"), PARTS_SVG).unwrap();
    let body = "# What Boom is\n\nA record never holds its status: `status-read-from-events` says how.\n\n![The parts](parts.svg)\n\n```mermaid\nflowchart LR\n  a --> b\n```\n";
    let v1 = version(&place.narrative(
        NAME,
        TITLE,
        body,
        &["--includes", STATUS, "--includes", "events-are-appended"],
    ));
    let judges: Value = serde_json::from_str(
        &Store::open(&place.location())
            .unwrap()
            .read(|conn| boom_judge::host::narrative(NAME, &v1, "/t/images/sha256-", conn))
            .unwrap(),
    )
    .unwrap();
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    let paragraphs = judges["paragraphs"].as_array().unwrap();
    let kinds: Vec<&str> = paragraphs
        .iter()
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["statement", "heading", "text", "image", "code"],
        "{judges}"
    );
    // The statement, paragraph 0, is the page's title.
    assert!(paragraph(&html, 0).contains(&format!("<h1>{TITLE}</h1>")));
    let included = [(STATUS, &status), ("events-are-appended", &appended)];
    for judged in &paragraphs[1..] {
        let n = judged["number"].as_u64().unwrap();
        let section = paragraph(&html, n);
        assert!(
            section.contains(&format!(
                "<div class=\"text\">{}</div>",
                judged["html"].as_str().unwrap()
            )),
            "paragraph {n}: {section}"
        );
        for (claim, meant) in included {
            let after = judged["claims"]
                .as_array()
                .unwrap()
                .iter()
                .any(|given| given["claim"] == claim);
            assert_eq!(
                section.contains(&format!("<code>{claim}@{meant}</code>")),
                after,
                "{claim} after paragraph {n}: {section}"
            );
        }
    }
    assert_eq!(paragraphs[2]["claims"][0]["claim"], STATUS, "{judges}");
    assert_eq!(
        judges["unnamed"][0]["claim"], "events-are-appended",
        "{judges}"
    );
    let end = after_body(&html);
    assert!(
        end.contains("<h2>Claims it includes that no paragraph names</h2>"),
        "{end}"
    );
    assert!(
        end.contains(&format!("<code>events-are-appended@{appended}</code>")),
        "{end}"
    );
}

/// An image that the version does not name is shown as
/// `[image: <its words>]`: another program commits a version whose body
/// names a kept image, and whose images are empty.
#[test]
fn an_image_that_the_version_does_not_name() {
    let place = Place::new();
    place.made_by("chuck");
    let hex = boom::sha256_hex(PARTS_SVG.as_bytes());
    let body = format!("# The parts\n\n![The parts](blob:sha256-{hex})\n");
    let proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Narrative,
        NAME,
        TITLE,
        Vec::new(),
        Some(boom::sha256_hex(body.as_bytes())),
        None,
        None,
    );
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.files().keep([PARTS_SVG.as_bytes()]).unwrap();
    place.commit_by_hand(&[boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(body.as_bytes())],
    )]);
    assert_eq!(place.log().pop().unwrap()["counted"], true);
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(paragraph(&html, 2).contains("[image: The parts]"), "{html}");
    assert!(!html.contains("<img"), "{html}");
}

/// An image that the machine does not keep is a 404: another copy's
/// version names an image, which its event lists, and this machine keeps
/// no file of it.
#[test]
fn an_image_that_the_machine_does_not_keep() {
    let place = Place::new();
    place.made_by("chuck");
    let hex = boom::sha256_hex(PARTS_SVG.as_bytes());
    let body = format!("# The parts\n\n![The parts](blob:sha256-{hex})\n");
    let mut proposal = boom::claim::Proposal::new(
        boom::claim::Kind::Narrative,
        NAME,
        TITLE,
        Vec::new(),
        Some(boom::sha256_hex(body.as_bytes())),
        None,
        None,
    );
    proposal.images = vec![hex.clone()];
    proposal.version = proposal.fingerprint(None);
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-copy".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(proposal),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.synced_by_hand(&[boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(body.as_bytes())],
    )
    .listing(&[boom::entry::File::of(PARTS_SVG.as_bytes())])]);
    assert_eq!(place.log().pop().unwrap()["counted"], true);
    assert_eq!(place.files().bytes(&hex).unwrap(), None);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/images/sha256-{hex}", page.token));
    assert_eq!(response.status, 404);
}

/// An image of a narrative of a drive that no account holds is served
/// from that drive's own `files.sqlite`, under the page's token.
#[test]
fn an_image_of_a_drive_that_no_account_holds() {
    let place = Place::new();
    let chuck = place.key("chuck", 7);
    let init = place.run(&[
        "init", "--person", "chuck", "--key", &chuck, "--drive", "d-2",
    ]);
    assert_eq!(init.code, 0, "{init:?}");
    std::fs::write(place.dir.path().join("parts.svg"), PARTS_SVG).unwrap();
    place.narrative(
        NAME,
        TITLE,
        "# The parts\n\n![The parts](parts.svg)\n",
        &["--drive", "d-2"],
    );
    let hex = boom::sha256_hex(PARTS_SVG.as_bytes());
    let page = served(&place, &[NAME, "--drive", "d-2"]);
    let response = page.get(&format!("/{}/images/sha256-{hex}", page.token));
    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.bytes, PARTS_SVG.as_bytes());
}

/// An image of another host in an included claim is shown as
/// `[image: <its words>]`, and the page loads nothing of that host.
#[test]
fn an_image_of_another_host_in_an_included_claim() {
    let place = Place::new();
    place.made_by("chuck");
    let decision = place.file(
        "decision.md",
        &format!(
            "{}\n![The parts](https://example.com/parts.svg)\n",
            support::DECISION
        ),
    );
    place.json(&[
        "propose",
        "decision",
        "parts-are-drawn",
        "The parts are drawn.",
        "--body",
        &decision,
        "--provenance",
        "run-1",
    ]);
    place.narrative(
        NAME,
        TITLE,
        "# The parts\n\nThe parts are drawn: `parts-are-drawn` says how.\n",
        &["--includes", "parts-are-drawn"],
    );
    let html = html(&place, NAME, None, Some("chuck"));
    assert!(paragraph(&html, 2).contains("[image: The parts]"), "{html}");
    assert!(!html.contains("example.com"), "{html}");
    assert!(!html.contains("<img"), "{html}");
}

/// The bytes of a PNG of 2 000 bytes, made in code.
fn png_bytes() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.resize(2_000, 7);
    bytes
}

/// boom serves a PNG of a narrative as `image/png`, to a GET and a HEAD.
#[test]
fn a_png_served() {
    let place = Place::new();
    let png = png_bytes();
    with_images(&place, "![The flow](flow.png)\n", &[("flow.png", &png)]);
    let page = served(&place, &[NAME]);
    let path = format!("/{}/images/sha256-{}", page.token, boom::sha256_hex(&png));
    let response = page.get(&path);
    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("Content-Type"), Some("image/png"));
    assert_eq!(response.bytes, png);
    let head = page.send("HEAD", &path, &[("Host", &page.host())], "");
    assert_eq!(head.status, 200);
}

/// boom serves an SVG with a script as it is, under a policy that runs
/// no script in it.
#[test]
fn an_svg_with_a_script() {
    let place = Place::new();
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#;
    with_images(
        &place,
        "![The parts](parts.svg)\n",
        &[("parts.svg", svg.as_bytes())],
    );
    let page = served(&place, &[NAME]);
    let response = page.get(&format!(
        "/{}/images/sha256-{}",
        page.token,
        boom::sha256_hex(svg.as_bytes())
    ));
    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("Content-Type"), Some("image/svg+xml"));
    assert_eq!(response.bytes, svg.as_bytes());
    assert_eq!(
        response.header("Content-Security-Policy"),
        Some("default-src 'none'; style-src 'unsafe-inline'; sandbox")
    );
    assert_eq!(
        boom::page::IMAGE_POLICY,
        "default-src 'none'; style-src 'unsafe-inline'; sandbox"
    );
}

/// A blob that is no image is a 404: here the fingerprint of a
/// narrative's body.
#[test]
fn a_blob_that_is_no_image() {
    let place = Place::new();
    let v1 = with_images(
        &place,
        "# The parts\n\n![The parts](parts.svg)\n",
        &[("parts.svg", PARTS_SVG.as_bytes())],
    );
    let body = place.show(&format!("{NAME}@{v1}"))["body_fingerprint"]
        .as_str()
        .unwrap()
        .to_owned();
    let page = served(&place, &[NAME]);
    let response = page.get(&format!("/{}/images/sha256-{body}", page.token));
    assert_eq!(response.status, 404);
    assert!(!response.body.contains("The parts"), "{}", response.body);
}

/// An image asked for with no token, or another one, is a 404.
#[test]
fn an_image_with_no_token() {
    let place = Place::new();
    with_images(
        &place,
        "![The parts](parts.svg)\n",
        &[("parts.svg", PARTS_SVG.as_bytes())],
    );
    let page = served(&place, &[NAME]);
    let hex = boom::sha256_hex(PARTS_SVG.as_bytes());
    for path in [
        format!("/images/sha256-{hex}"),
        format!("/{}/images/sha256-{hex}", "0".repeat(32)),
    ] {
        let response = page.get(&path);
        assert_eq!(response.status, 404, "{path}");
        assert_ne!(response.bytes, PARTS_SVG.as_bytes(), "{path}");
    }
}

/// A PNG with the name of an SVG is served by its bytes, as a PNG.
#[test]
fn a_png_with_the_name_of_an_svg() {
    let place = Place::new();
    let png = png_bytes();
    with_images(&place, "![The parts](parts.svg)\n", &[("parts.svg", &png)]);
    let page = served(&place, &[NAME]);
    let response = page.get(&format!(
        "/{}/images/sha256-{}",
        page.token,
        boom::sha256_hex(&png)
    ));
    assert_eq!(response.status, 200, "{}", response.body);
    assert_eq!(response.header("Content-Type"), Some("image/png"));
}

/// The image of a page loads: the page's policy allows an image of its
/// own origin.
#[test]
fn the_image_of_a_page_loads() {
    let place = Place::new();
    with_images(
        &place,
        "![The parts](parts.svg)\n",
        &[("parts.svg", PARTS_SVG.as_bytes())],
    );
    let page = served(&place, &[NAME]);
    let response = page.page(NAME);
    assert_eq!(response.status, 200, "{}", response.body);
    assert!(response.body.contains("<img src=\""), "{}", response.body);
    assert_eq!(
        response.header("Content-Security-Policy"),
        Some(
            "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'"
        )
    );
    assert_eq!(response.header("Content-Security-Policy"), Some(POLICY));
}

// A note on the statement, and on a whole paragraph

#[test]
fn a_note_on_the_statement() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let note = place.noted(&format!("{NAME}@{v1}"), 0, "Say which drive.");
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    let title = paragraph(&html, 0);
    assert!(title.contains(&format!("<h1>{TITLE}</h1>")), "{title}");
    assert!(title.contains(note["note"].as_str().unwrap()), "{title}");
    assert!(title.contains("chuck"), "{title}");
    assert!(title.contains("Say which drive."), "{title}");
    assert!(title.contains(" · open"), "{title}");
    assert!(!paragraph(&html, 1).contains("Say which drive."));
}

#[test]
fn a_note_sent_on_the_statement() {
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let page = served(&place, &[NAME]);
    let target = format!("{NAME}@{v1}");
    let body = page.page(&target).body;
    assert!(
        paragraph(&body, 0).contains("<input type=\"hidden\" name=\"paragraph\" value=\"0\">"),
        "{body}"
    );
    let origin = format!("http://{}", page.host());
    let response = page.post(&target, &origin, "paragraph=0&words=Say+which+drive.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/n/{target}#p0", page.token).as_str())
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], true, "{last}");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["paragraph"], 0);
}

/// A narrative's body whose paragraph 2 holds `the log` two times.
const LOGGED: &str =
    "# What Boom is\n\nBoom keeps every claim in the log, and the log is *never* changed.\n";

/// A store whose one person is chuck, the key of Boom's settings, with
/// the narrative proposed with [`LOGGED`], giving its version.
fn a_logged_narrative(place: &Place) -> String {
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    version(&place.narrative(NAME, TITLE, LOGGED, &[]))
}

/// The note form holds one text box, the note, with its visible label,
/// no field of selected words and no quote, and says nothing of a touch
/// (a-note-on-the-page-is-on-a-whole-paragraph,
/// each-field-says-what-it-takes-in-the-persons-words).
#[test]
fn the_note_form_has_one_box() {
    let place = Place::new();
    let v1 = a_logged_narrative(&place);
    let page = served(&place, &[NAME]);
    let html = page.page(&format!("{NAME}@{v1}")).body;
    let at = paragraph(&html, 2);
    let form = &at[at.find("<form").unwrap()..at.find("</form>").unwrap()];
    assert_eq!(form.matches("<textarea").count(), 1, "{form}");
    assert_eq!(form.matches("<input").count(), 1, "{form}");
    for words in [
        "<input type=\"hidden\" name=\"paragraph\" value=\"2\">",
        "<label for=\"note-2\">Your note on ¶2</label>",
        "<textarea id=\"note-2\" name=\"words\" required></textarea>",
    ] {
        assert!(form.contains(words), "{words}: {form}");
    }
    assert!(!form.contains("placeholder"), "{form}");
    assert!(!form.contains("type=\"text\""), "{form}");
    assert!(!form.contains("selected"), "{form}");
    assert!(!form.contains("quote"), "{form}");
    assert!(!form.contains("touch"), "{form}");
    // The form of the narrative's acts, which the key signs, says that it
    // will ask, and the page holds the box that its script shows there, and
    // no refresh.
    assert_eq!(
        html.matches("Your security key will ask for a touch.")
            .count(),
        1,
        "{html}"
    );
    assert!(html.contains("<template class=\"asking\">"), "{html}");
    assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
}

/// A note sent from the page is on its whole paragraph: boom takes no
/// selected words from the form, even words that the paragraph holds
/// (a-note-on-the-page-is-on-a-whole-paragraph).
#[test]
fn a_note_sent_from_the_page_is_on_its_whole_paragraph() {
    let place = Place::new();
    let v1 = a_logged_narrative(&place);
    let page = served(&place, &[NAME]);
    let target = format!("{NAME}@{v1}");
    let origin = format!("http://{}", page.host());
    let response = page.post(
        &target,
        &origin,
        "paragraph=2&selected=never+changed&words=Say+who+could+change+it.",
    );
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/n/{target}#p2", page.token).as_str())
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], true, "{last}");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["paragraph"], 2);
    assert_eq!(signed["words"], "Say who could change it.");
    assert!(
        signed.get("selected").is_none_or(Value::is_null),
        "{signed}"
    );
    let second = paragraph(&page.page(&target).body, 2);
    assert!(second.contains("Say who could change it."), "{second}");
    assert!(!second.contains("<mark>"), "{second}");
}

/// A note that `boom note --selected` wrote gives its selected words in
/// its box.
#[test]
fn selected_words_in_a_notes_box() {
    let place = Place::new();
    let v1 = a_logged_narrative(&place);
    let target = format!("{NAME}@{v1}");
    place.json(&[
        "note",
        &target,
        "--paragraph",
        "2",
        "--selected",
        "never changed",
        "Say who could change it.",
    ]);
    let html = html(&place, NAME, Some(&v1), Some("chuck"));
    let second = paragraph(&html, 2);
    assert!(
        second.contains(
            "<p class=\"quote\">…in the log, and the log is <mark>never changed</mark>.…</p>"
        ),
        "{second}"
    );
}

// A note written on a claim's page

impl Served {
    /// The answer to a `POST` of a note on the claim's page of `target`,
    /// `<name>@<version>`, from `origin`.
    fn post_on_claim(&self, target: &str, origin: &str, body: &str) -> Response {
        self.send(
            "POST",
            &format!("/{}/claims/{target}/note", self.token),
            &[("Host", &self.host()), ("Origin", origin)],
            body,
        )
    }
}

#[test]
fn a_note_sent_on_an_invariants_statement() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let page = served(&place, &[]);
    let target = format!("{STATUS}@{v1}");
    let html = page.at(&format!("claims/{target}")).body;
    assert!(
        paragraph(&html, 0).contains(&format!("action=\"{}/claims/{target}/note\"", page.base())),
        "{html}"
    );
    let origin = format!("http://{}", page.host());
    let response = page.post_on_claim(&target, &origin, "paragraph=0&words=Say+which+record.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("{}/claims/{target}#p0", page.base()).as_str())
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], true, "{last}");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["name"], STATUS);
    assert_eq!(signed["paragraph"], 0);
    // A form from another site writes nothing.
    let before = place.log();
    let response = page.post_on_claim(&target, "https://example.com", "paragraph=0&words=Hello");
    assert_eq!(response.status, 403);
    assert_eq!(place.log(), before);
}

#[test]
fn a_note_sent_on_a_decisions_paragraph() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let body = place.file(
        "decision.md",
        &support::decision_of("## Context\n\nWe weigh the other option and take this one.\n"),
    );
    let v1 = version(&place.json(&[
        "propose",
        "decision",
        "one-way",
        "The shop takes one way.",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]));
    let page = served(&place, &[]);
    let target = format!("one-way@{v1}");
    let origin = format!("http://{}", page.host());
    let response = page.post_on_claim(&target, &origin, "paragraph=2&words=Name+it.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("{}/claims/{target}#p2", page.base()).as_str())
    );
    let signed: Value =
        serde_json::from_str(place.log().last().unwrap()["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["paragraph"], 2);
    assert!(
        signed.get("selected").is_none_or(Value::is_null),
        "{signed}"
    );
    let html = page.at(&format!("claims/{target}")).body;
    let second = paragraph(&html, 2);
    assert!(second.contains("Name it."), "{second}");
    assert!(!second.contains("<mark>"), "{second}");
    assert!(!paragraph(&html, 1).contains("Name it."));
}

#[test]
fn the_notes_of_a_claims_page() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.settings_key(&place.key_of("chuck"));
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let target = format!("{STATUS}@{v1}");
    let note = place.json(&["note", &target, "--paragraph", "0", "Say which record."])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let judged = judges_page(&place, STATUS, &v1);
    assert_eq!(judged.paragraphs[0].notes[0].note.name, note);
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{target}")).body;
    let statement = paragraph(&html, 0);
    assert!(statement.contains(&note), "{statement}");
    assert!(statement.contains("Say which record."), "{statement}");
    assert!(statement.contains(" · open"), "{statement}");
}

#[test]
fn a_claims_page_with_no_key() {
    let place = Place::new();
    one_narrative(&place, &[]);
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let page = served(&place, &[]);
    let target = format!("{STATUS}@{v1}");
    let html = page.at(&format!("claims/{target}")).body;
    assert!(
        paragraph(&html, 0).contains("<form method=\"post\""),
        "{html}"
    );
    assert!(!html.contains(NO_WRITER), "{html}");
    let origin = format!("http://{}", page.host());
    let response = page.post_on_claim(&target, &origin, "paragraph=0&words=Say+which+record.");
    assert_eq!(response.status, 303, "{}", response.body);
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "noted", "{last}");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    assert_eq!(last["counted"], true, "{last}");
}

#[test]
fn a_claims_page_that_knows_no_person() {
    let place = Place::new();
    one_narrative(&place, &[]);
    place.registered(&place.key_of("chuck"), "bo", 2);
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let page = served(&place, &[]);
    let html = page.at(&format!("claims/{STATUS}@{v1}")).body;
    assert!(!html.contains("<form method=\"post\""), "{html}");
    assert!(html.contains(NO_WRITER), "{html}");
}

/// The page of a version that no round waits on takes a note.
#[test]
fn a_note_on_a_version_that_no_round_waits_on() {
    const MONEY: &str = "money-has-currency";
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let old = place.proposed(MONEY, "Every amount names its currency.");
    let rejected = place.amended(MONEY, "Each amount names its currency.", &old);
    place.json(&[
        "reject",
        &format!("{MONEY}@{rejected}"),
        "--reason",
        "Not yet.",
        "--key",
        &chuck,
    ]);
    let withdrawn = place.proposed(STATUS, "A record never holds its status.");
    place.json(&[
        "withdraw",
        &format!("{STATUS}@{withdrawn}"),
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
    let page = served(&place, &[]);
    let origin = format!("http://{}", page.host());
    for (name, version, status) in [
        (MONEY, &old, "superseded"),
        (MONEY, &rejected, "rejected"),
        (STATUS, &withdrawn, "withdrawn"),
    ] {
        assert_eq!(place.status(name, version), status, "{name}@{version}");
        let entries = place.log().len();
        let target = format!("{name}@{version}");
        let response = page.post_on_claim(&target, &origin, "paragraph=0&words=Say+more.");
        assert_eq!(response.status, 303, "{status}: {}", response.body);
        let log = place.log();
        assert_eq!(log.len(), entries + 1, "{status}");
        let last = log.last().unwrap();
        assert_eq!(last["counted"], true, "{last}");
        let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
        assert_eq!(signed["version"], version.as_str(), "{status}");
    }
}

// A context's tiers, and the globs whose paths can get a lighter one

const PAYMENTS: &str = "payments";
const PAYMENTS_GLOB: &str = "shop:src/payments/**";

/// Proposes `payments` with one glob and `extra`, giving its version.
fn payments(place: &Place, extra: &[&str]) -> String {
    let mut args = vec!["--path", PAYMENTS_GLOB];
    args.extend(extra);
    claim_of(
        place,
        "context",
        PAYMENTS,
        "Payments charges a card.",
        &args,
    )
}

/// The accepted version of `payments` with `extra`.
fn payments_accepted(place: &Place, key: &str, extra: &[&str]) -> String {
    let version = payments(place, extra);
    place.accepted(PAYMENTS, &version, key);
    version
}

/// The page of `payments@version`.
fn payments_page(place: &Place, version: &str) -> String {
    served(place, &[])
        .at(&format!("claims/{PAYMENTS}@{version}"))
        .body
}

/// The item of the page for `glob`, `tier` from `from` to `to`, each a
/// tier and what the page says of it.
fn lighter_item(glob: &str, tier: &str, from: [&str; 2], to: [&str; 2]) -> String {
    format!(
        "<li><code>{glob}</code>: {tier} from <b>{}</b> ({}) to <b>{}</b> ({})</li>",
        from[0], from[1], to[0], to[1]
    )
}

const CRITICAL: [&str; 2] = ["critical", "each gate requires the most"];
const STANDARD: [&str; 2] = ["standard", "each gate requires at least what low does"];
const LOW: [&str; 2] = ["low", "each gate requires the least"];

mod tiers {
    use super::*;

    #[test]
    fn a_contexts_page_with_one_tier() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let version = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
        let html = payments_page(&place, &version);
        assert!(
            html.contains("<li>testing tier, what each gate requires of a change: <b>critical</b> (each gate requires the most)</li>"),
            "{html}"
        );
        assert!(
            html.contains("<li>planning tier, what comes before a build: <b>the policy file's</b> (this version gives none)</li>"),
            "{html}"
        );
    }

    /// Each planning tier says what comes before a build.
    #[test]
    fn a_contexts_page_says_what_each_planning_tier_does() {
        let place = Place::new();
        place.made_by("chuck");
        for (tier, does) in [
            ("none", "no plan"),
            (
                "auto",
                "the agent writes a plan, and the build starts by itself",
            ),
            ("manual", "a person reads the plan and lets the build start"),
        ] {
            let version = payments(&place, &["--planning-tier", tier]);
            let html = payments_page(&place, &version);
            assert!(
                html.contains(&format!(
                    "<li>planning tier, what comes before a build: <b>{tier}</b> ({does})</li>"
                )),
                "{html}"
            );
        }
    }

    #[test]
    fn a_contexts_page_of_an_older_version() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let older = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
        payments_accepted(
            &place,
            &chuck,
            &["--testing-tier", "standard", "--amends", &older],
        );
        let html = payments_page(&place, &older);
        assert!(
            html.contains("<li>testing tier, what each gate requires of a change: <b>critical</b> (each gate requires the most)</li>"),
            "{html}"
        );
        assert!(!html.contains("class=\"lighter\""), "{html}");
    }
}

mod lighter_tiers {
    use super::*;

    /// Where the page's words on the lighter tiers start, which is before
    /// its accept command.
    fn before_the_accept(html: &str, words: &str) {
        let said = html
            .find(words)
            .unwrap_or_else(|| panic!("{words}: {html}"));
        assert!(said < html.find("boom accept").unwrap(), "{html}");
    }

    #[test]
    fn a_lighter_testing_tier() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let accepted = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
        let next = payments(
            &place,
            &["--testing-tier", "standard", "--amends", &accepted],
        );
        let html = payments_page(&place, &next);
        before_the_accept(
            &html,
            &lighter_item(PAYMENTS_GLOB, "testing tier", CRITICAL, STANDARD),
        );
        before_the_accept(
            &html,
            "A path keeps a stricter tier that another context or a pattern of the policy file gives it.",
        );
    }

    #[test]
    fn a_tier_left_out() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let accepted = payments_accepted(&place, &chuck, &["--planning-tier", "manual"]);
        let next = payments(&place, &["--amends", &accepted]);
        before_the_accept(
            &payments_page(&place, &next),
            &lighter_item(
                PAYMENTS_GLOB,
                "planning tier",
                ["manual", "a person reads the plan and lets the build start"],
                ["the policy file's", "where the file's is lighter"],
            ),
        );
    }

    /// A first version that gives a tier other than the strictest, whose
    /// glob the page escapes.
    #[test]
    fn a_first_version_with_a_glob_escaped() {
        let place = Place::new();
        place.made_by("chuck");
        let version = payments(
            &place,
            &["--path", "shop:src/<b>&/**", "--testing-tier", "low"],
        );
        let html = payments_page(&place, &version);
        before_the_accept(
            &html,
            &lighter_item(
                "shop:src/&lt;b&gt;&amp;/**",
                "testing tier",
                ["the policy file's", "where the file's is stricter"],
                LOW,
            ),
        );
        assert!(!html.contains("shop:src/<b>"), "{html}");
    }

    #[test]
    fn a_stricter_tier() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let accepted = payments_accepted(&place, &chuck, &["--testing-tier", "standard"]);
        let next = payments(
            &place,
            &["--testing-tier", "critical", "--amends", &accepted],
        );
        before_the_accept(
            &payments_page(&place, &next),
            "No path gets a lighter tier by this accept.",
        );
    }

    #[test]
    fn a_version_that_was_accepted() {
        let place = Place::new();
        let chuck = place.made_by("chuck");
        let accepted = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
        let next = payments_accepted(
            &place,
            &chuck,
            &["--testing-tier", "standard", "--amends", &accepted],
        );
        let html = payments_page(&place, &next);
        assert!(!html.contains("lighter"), "{html}");
    }
}

/// The view "Waiting on you" names the globs whose paths can get a lighter
/// tier before the acts of the context's batch, where the page gives
/// commands and where it signs, and says nothing of a claim that is no
/// context.
#[test]
fn a_context_that_waits() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let accepted = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
    payments(&place, &["--testing-tier", "low", "--amends", &accepted]);
    place.proposed(AMOUNTS, "Amounts are kept in cents.");
    let item = lighter_item(PAYMENTS_GLOB, "testing tier", CRITICAL, LOW);
    let batch = |html: &str, name: &str| {
        between(
            html,
            &format!("<section class=\"wait ruling\" id=\"ruling-{name}\">"),
            "</section>",
        )
        .to_owned()
    };
    let html = served(&place, &[]).at("waiting").body;
    let context = batch(&html, PAYMENTS);
    let said = context.find(&item).unwrap_or_else(|| panic!("{context}"));
    assert!(said < context.find("boom accept").unwrap(), "{context}");
    assert!(said < context.find("boom reject").unwrap(), "{context}");
    assert!(!batch(&html, AMOUNTS).contains("lighter"), "{html}");

    page_settings(&place, &format!("key = {{ path = \"{chuck}\" }}\n"));
    let html = served(&place, &[]).at("waiting").body;
    let context = batch(&html, PAYMENTS);
    let said = context.find(&item).unwrap_or_else(|| panic!("{context}"));
    assert!(
        said < context.find(">Accept</button>").unwrap(),
        "{context}"
    );
}

/// The page of a waiting narrative whose accept takes a context names the
/// globs whose paths can get a lighter tier, before its acts.
#[test]
fn a_narrative_that_includes_the_context() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let accepted = payments_accepted(&place, &chuck, &["--testing-tier", "critical"]);
    let next = payments(&place, &["--testing-tier", "low", "--amends", &accepted]);
    let included = format!("{PAYMENTS}@{next}");
    place.narrative(
        NAME,
        TITLE,
        NARRATIVE,
        &["--includes", &included, "--repository", "shop"],
    );
    let html = html(&place, NAME, None, Some("chuck"));
    let item = lighter_item(PAYMENTS_GLOB, "testing tier", CRITICAL, LOW);
    let said = html.find(&item).unwrap_or_else(|| panic!("{html}"));
    assert!(said < html.find("boom accept").unwrap(), "{html}");
}

// The page names each claim that an accept takes out of force.

mod leaves_force {
    use super::super::support::{Place, NARRATIVE, RETIRED, RETIRING, RETIRING_WORDS};
    use super::{after_body, html, served, version, NAME, TITLE};

    /// The item of `claim`, `<name>@<version>`, in a list of the claims
    /// that leave force under the token of `base`, with its reason.
    fn item(base: &str, claim: &str) -> String {
        let (kind, _, statement, reason) = RETIRED
            .into_iter()
            .find(|(_, name, _, _)| claim.starts_with(&format!("{name}@")))
            .unwrap();
        format!(
            "<li>{kind} <a href=\"{base}/claims/{claim}\"><code>{claim}</code></a><br>{statement}<br><span class=\"why\">Why: {reason}</span></li>"
        )
    }

    /// The items stand in `html` in the order of `claims`.
    fn listed(html: &str, base: &str, claims: &[String]) {
        let at: Vec<usize> = claims
            .iter()
            .map(|claim| {
                let item = item(base, claim);
                html.find(&item)
                    .unwrap_or_else(|| panic!("no {item}: {html}"))
            })
            .collect();
        assert!(at.is_sorted(), "{at:?}");
    }

    #[test]
    fn a_ruling_that_retires_three_claims() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let page = served(&place, &[]);
        let html = page.at("waiting").body;
        let said = html
            .find("This accept takes 3 claims out of force:")
            .unwrap_or_else(|| panic!("{html}"));
        listed(&html[said..], &page.base(), &three);
        let acts = html[said..].find(&format!("boom accept {r1}"));
        let last = html[said..].find(&item(&page.base(), &three[2]));
        assert!(last < acts, "{last:?} {acts:?}: {html}");
    }

    #[test]
    fn a_narratives_accept_that_retires_a_claim() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", &r1]));
        let html = after_body(&html(&place, NAME, Some(&story), Some("ada")));
        let beside = html
            .find(&format!("<li>invariant <code>{r1}</code>"))
            .unwrap_or_else(|| panic!("{html}"));
        listed(&html[beside..], "/t", &three);
    }

    #[test]
    fn the_page_of_the_version() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let page = served(&place, &[]);
        let at = format!("claims/{r1}");
        let waits = page.at(&at).body;
        assert!(
            waits.contains("This accept takes 3 claims out of force:"),
            "{waits}"
        );
        listed(&waits, &page.base(), &three);
        place.json(&["accept", &r1, "--key", &ada]);
        let accepted = page.at(&at).body;
        assert!(accepted.contains("It supersedes:"), "{accepted}");
        listed(&accepted, &page.base(), &three);
    }

    #[test]
    fn a_reason_that_holds_markup() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        place.of_shop(
            "invariant",
            RETIRING,
            RETIRING_WORDS,
            &["--supersedes", &format!("{}=<b>It follows.</b>", three[0])],
        );
        let html = served(&place, &[]).at("waiting").body;
        assert!(
            html.contains("Why: &lt;b&gt;It follows.&lt;/b&gt;"),
            "{html}"
        );
        assert!(!html.contains("<b>It follows."), "{html}");
    }

    #[test]
    fn a_batch_that_retires_nothing() {
        let place = Place::new();
        place.made();
        place.of_shop("invariant", RETIRING, RETIRING_WORDS, &[]);
        let html = served(&place, &[]).at("waiting").body;
        assert!(html.contains(RETIRING_WORDS), "{html}");
        assert!(!html.contains("out of force"), "{html}");
    }
}

// The page marks a link to a claim that left force.

mod left_force {
    use super::super::support::{Place, NARRATIVE, RETIRED};
    use super::{between, html, served, version, NAME, TITLE};

    /// A store with ada and `no-refund-over-the-total@<n1>`, accepted;
    /// gives ada's key and the claim.
    fn a_total(place: &Place) -> (String, String) {
        let ada = place.made();
        let (kind, name, statement, _) = RETIRED[0];
        let n1 = place.of_shop(kind, name, statement, &[]);
        place.json(&["accept", &n1, "--key", &ada]);
        (ada, n1)
    }

    /// `refund-within-payment@<r1>`, accepted, which superseded `claim`.
    fn taken_out(place: &Place, key: &str, claim: &str) -> String {
        let r1 = place.retiring(&[claim.to_owned()]);
        place.json(&["accept", &r1, "--key", key]);
        r1
    }

    #[test]
    fn an_included_claim_that_left_force() {
        let place = Place::new();
        let (ada, n1) = a_total(&place);
        let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", &n1]));
        place.accepted(NAME, &story, &ada);
        let r1 = taken_out(&place, &ada, &n1);
        let html = html(&place, NAME, Some(&story), Some("ada"));
        let head = between(&html, "<div class=\"box claim\">", "</div>");
        assert!(head.contains(&n1), "{head}");
        assert!(
            head.contains(&format!("out of date: superseded by {r1}")),
            "{head}"
        );
    }

    #[test]
    fn the_edges_of_a_claims_page() {
        let place = Place::new();
        let (ada, n1) = a_total(&place);
        let name = "refunds-are-checked-by-hand";
        let decision = place.of_shop("decision", name, "A person checks.", &["--source", &n1]);
        let r1 = taken_out(&place, &ada, &n1);
        let page = served(&place, &[]);
        let late = format!("out of date: superseded by {r1}");
        let html = page.at(&format!("claims/{decision}")).body;
        let sources = between(&html, "Sources", "</ul>");
        assert!(sources.contains(&n1), "{sources}");
        assert!(sources.contains(&late), "{sources}");
        let html = page.at(&format!("claims/{n1}")).body;
        let named = between(&html, "<ul class=\"edges\" id=\"named-by\">", "</ul>");
        let item = between(&named, &format!("<li data-claim=\"{name}\">"), "</li>");
        assert!(item.contains(&late), "{item}");
    }
}
