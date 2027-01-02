//! An outline's body is its layout: templates of headings, the template of
//! the drive and of a repository, and the pages under each heading
//! (a-views-outline-is-a-claim-and-its-levels-come-from-the-view).

use super::support;

use boom::claim::{Kind, Proposal, BOOK};
use boom::entry::{Act, Actor, Entry};
use boom::layout::INSTRUCTIONS;
use serde_json::{json, Value};
use support::Place;

const DESIGN: &str = "the-design-book";

/// The layout of a shop's drive: the drive's template has two headings, and
/// that of the repository `till` three.
const SHOP: &str = r#"template = "house"
instructions = "Name each price."

[repositories]
till = { template = "command-line", instructions = "Show the till." }

[[templates.house.headings]]
title = "Overview"
description = "What it is, and who uses it"

[[templates.house.headings]]
title = "Physical design"
description = "What runs, and where"

[templates.command-line]
instructions = "Show each command with what it prints."

[[templates.command-line.headings]]
title = "Commands"
description = "What a person types"
sections = ["Every command", "When it says no"]

[[templates.command-line.headings]]
title = "Overview"
description = "What the tool is"

[[templates.command-line.headings]]
title = "Terminal"
description = "How a session looks"

[pages]
"Physical design" = ["the-shops-machines"]
Overview = ["what-the-shop-sells", "what-the-till-is", "what-the-stock-is"]
Commands = ["selling-a-thing", "counting-the-stock"]
"#;

/// The pages of [`SHOP`], in the order of its text, each with what it binds.
const PAGES: [(&str, Option<&str>); 6] = [
    ("the-shops-machines", None),
    ("what-the-shop-sells", None),
    ("what-the-till-is", Some("till")),
    ("what-the-stock-is", Some("stock")),
    ("selling-a-thing", Some("till")),
    ("counting-the-stock", Some("stock")),
];

/// Proposes the page `name` of `repository`, or of the whole system, giving
/// `<name>@<version>`.
fn page(place: &Place, name: &str, repository: Option<&str>, body: &str) -> String {
    let binds = repository.map_or(vec!["--system"], |name| vec!["--repository", name]);
    let answer = place.narrative(name, &format!("The page {name}"), body, &binds);
    format!("{name}@{}", answer["version"].as_str().unwrap())
}

/// The arguments that propose the outline whose text is the file `body`.
fn args<'a>(body: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "propose",
        "outline",
        DESIGN,
        "The design book",
        "--view",
        "book",
        "--body",
        body,
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    args
}

/// A store with the repositories `till` and `stock` and the pages of
/// [`SHOP`], giving ada's key.
fn shop(place: &Place) -> String {
    let ada = place.made();
    for name in ["till", "stock"] {
        place.repo_added(&ada, name, &format!("https://example.com/{name}.git"));
    }
    for (name, repository) in PAGES {
        page(place, name, repository, "Words of a page.\n");
    }
    ada
}

/// Each entry of `entries`, a level of the book: its narrative, the heading
/// that it stands under, and the one that its level lacks.
fn entries(entries: &Value) -> Vec<Value> {
    entries
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| json!([entry["narrative"], entry["heading"], entry["lacks"]]))
        .collect()
}

/// The titles of the headings of `answer`, an answer of `boom outline`.
fn titles(answer: &Value) -> Vec<&str> {
    answer["headings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|heading| heading["title"].as_str().unwrap())
        .collect()
}

// The text gives the narratives

#[test]
fn the_pages_of_the_text_follow_those_given_by_name() {
    let place = Place::new();
    shop(&place);
    let free = page(&place, "how-to-read-this-book", None, "Read on.\n");
    let body = place.file("outline.toml", SHOP);
    place.json(&args(&body, &["--narrative", "how-to-read-this-book"]));
    let shown = place.show(DESIGN);
    assert_eq!(shown["newest"]["body"], SHOP, "{shown}");
    let held: Vec<&str> = shown["narratives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| edge["claim"].as_str().unwrap())
        .collect();
    let mut expected = vec!["how-to-read-this-book"];
    expected.extend(PAGES.map(|(name, _)| name));
    assert_eq!(held, expected);
    assert!(place.run(&["show", DESIGN]).stdout.contains(&free));
}

/// The outline that a person approved for the tools' chapters, taken whole:
/// it names no page yet.
#[test]
fn the_approved_outline_is_taken_whole() {
    let text = include_str!("outline.toml");
    let place = Place::new();
    let ada = place.made();
    let tools = [
        "millpond",
        "boom",
        "rollway",
        "flume",
        "sluice",
        "timber",
        "headwater",
    ];
    for name in tools {
        place.repo_added(&ada, name, &format!("https://example.com/{name}.git"));
    }
    let body = place.file("outline.toml", text);
    let answer = place.json(&args(&body, &[]));
    let version = answer["version"].as_str().unwrap();
    place.accepted(DESIGN, version, &ada);
    for name in tools {
        let outline = place.json(&["outline", "--repository", name]);
        assert_eq!(outline["template"], "tool");
        assert_eq!(outline["outline"], format!("{DESIGN}@{version}"));
        assert_eq!(
            titles(&outline),
            [
                "Overview",
                "Commands",
                "Terminal",
                "Page",
                "Agents and MCP",
                "Integrations",
                "How it works inside"
            ]
        );
    }
    let system = place.json(&["outline"]);
    assert_eq!(system["template"], "boom");
}

// The order of a level

#[test]
fn each_level_shows_its_templates_headings_in_their_order() {
    let place = Place::new();
    shop(&place);
    page(&place, "a-page-no-outline-holds", Some("till"), "Alone.\n");
    page(&place, "zero-things-to-know", Some("till"), "Zero.\n");
    let body = place.file("outline.toml", SHOP);
    place.json(&args(&body, &["--narrative", "zero-things-to-know"]));
    let shown = place.show(DESIGN);
    let book = &shown["book"];
    assert_eq!(
        entries(&book["system"]["narratives"]),
        [
            json!(["what-the-shop-sells", "Overview", null]),
            json!(["the-shops-machines", "Physical design", null]),
        ]
    );
    let chapter = |name: &str| {
        let chapters = book["repositories"].as_array().unwrap();
        chapters
            .iter()
            .find(|chapter| chapter["repository"] == name)
            .unwrap_or_else(|| panic!("no chapter {name}: {book}"))
    };
    assert_eq!(
        entries(&chapter("till")["narratives"]),
        [
            json!(["zero-things-to-know", null, null]),
            json!(["selling-a-thing", "Commands", null]),
            json!(["what-the-till-is", "Overview", null]),
            json!(["a-page-no-outline-holds", null, null]),
        ]
    );
    // `stock` takes the drive's template, which has no heading Commands.
    assert_eq!(
        entries(&chapter("stock")["narratives"]),
        [
            json!(["what-the-stock-is", "Overview", null]),
            json!(["counting-the-stock", null, "Commands"]),
        ]
    );
    assert_eq!(shown["unheld"], json!(["a-page-no-outline-holds"]));
    let words = place.run(&["show", DESIGN]).stdout;
    assert!(
        words.contains("proposed, no heading Commands here"),
        "{words}"
    );
    assert!(words.contains("proposed, not in the outline"), "{words}");
    // No level has a page under Terminal, so the book names it nowhere.
    let book = &words[words.find("Part I. The system").unwrap()..];
    assert!(!book.contains("Terminal"), "{book}");
    // The rows of the table give the book that the judge computes.
    place
        .opened()
        .read(|conn| {
            let state = boom::store::view_state(conn)?;
            assert_eq!(boom::view::kept(conn)?, boom::view::book(&state, None));
            assert_eq!(
                boom::ledger::rows_of(conn, "book")?,
                support::book_rows(&state)
            );
            Ok(())
        })
        .unwrap();
}

/// A context's section takes its chapter's template.
#[test]
fn a_context_takes_its_chapters_template() {
    let place = Place::new();
    shop(&place);
    place.json(&[
        "propose",
        "context",
        "the-drawer",
        "The drawer holds the money.",
        "--path",
        "till:drawer/**",
        "--provenance",
        "run-1",
    ]);
    place.narrative(
        "opening-the-drawer",
        "Opening the drawer",
        "It opens.\n",
        &["--context", "the-drawer"],
    );
    let text = SHOP.replace(
        r#"Commands = ["#,
        r#"Terminal = ["opening-the-drawer"]
Commands = ["#,
    );
    let body = place.file("outline.toml", &text);
    place.json(&args(&body, &[]));
    let shown = place.show(DESIGN);
    let till = shown["book"]["repositories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|chapter| chapter["repository"] == "till")
        .unwrap();
    assert_eq!(till["sections"][0]["context"], "the-drawer");
    assert_eq!(
        entries(&till["sections"][0]["narratives"]),
        [json!(["opening-the-drawer", "Terminal", null])]
    );
}

#[test]
fn an_outline_with_no_body_still_gives_its_book() {
    let place = Place::new();
    shop(&place);
    place.json(&[
        "propose",
        "outline",
        DESIGN,
        "The design book",
        "--view",
        "book",
        "--narrative",
        "selling-a-thing",
        "--narrative",
        "what-the-till-is",
        "--provenance",
        "run-1",
    ]);
    let shown = place.show(DESIGN);
    assert_eq!(
        entries(&shown["book"]["repositories"][0]["narratives"]),
        [
            json!(["selling-a-thing", null, null]),
            json!(["what-the-till-is", null, null]),
        ]
    );
    assert_eq!(shown["book"]["repositories"][0]["repository"], "till");
    assert_eq!(place.json(&["outline"])["template"], "boom");
}

// Boom refuses a fault at the proposal

/// Each refusal through the command, which appends nothing. The words of
/// each fault that the text alone shows are held by the judge's own tests.
#[test]
fn a_fault_is_refused_at_the_proposal() {
    let place = Place::new();
    shop(&place);
    let cases = [
        (
            SHOP.replace("till = {", "shelf = {"),
            "line 5 of the outline's text: the repository shelf is not registered",
        ),
        (
            SHOP.replace("what-the-till-is", "a-page-nobody-wrote"),
            "a-page-nobody-wrote",
        ),
        (
            SHOP.replace("[repositories]", "[repository]"),
            "line 4 of the outline's text: the outline has no key repository",
        ),
        (
            SHOP.replace("template = \"house\"", "template = \"home\""),
            "line 1 of the outline's text: nobody defined the template home",
        ),
        (
            SHOP.replace("Commands = [", "Till = ["),
            "no template has the heading Till",
        ),
        (
            "The book, in words.\n".to_owned(),
            "line 1 of the outline's text: it is no TOML",
        ),
    ];
    for (text, why) in cases {
        let body = place.file("outline.toml", &text);
        place.refused(&args(&body, &[]), why);
    }
    let body = place.file("outline.toml", SHOP);
    place.refused(
        &args(&body, &["--narrative", "selling-a-thing"]),
        "the outline holds selling-a-thing two times",
    );
    place.proposed("money-has-currency", "Every amount names its currency.");
    let text = SHOP.replace("what-the-till-is", "money-has-currency");
    let body = place.file("outline.toml", &text);
    place.refused(&args(&body, &[]), "an outline holds narratives");
}

/// An agent's outline under the rule set `rules`, that holds `narratives`
/// and whose body is `text`, as another program writes it.
pub(super) fn by_hand(rules: u32, narratives: &[&str], text: &str) -> Entry {
    let mut claim = Proposal::new(
        Kind::Outline,
        DESIGN,
        "The design book",
        Vec::new(),
        Some(boom::sha256_hex(text.as_bytes())),
        None,
        None,
    );
    claim.view = Some(BOOK.to_owned());
    claim.narratives = narratives.iter().map(|name| (*name).to_owned()).collect();
    claim.version = claim.fingerprint(None);
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: Actor::Agent {
            provenance: "run-9".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    }
}

/// Commits `entry` with its body `text`, and gives its line of the log.
pub(super) fn committed(place: &Place, entry: &Entry, text: &str) -> Value {
    let event = boom::entry::Event::of(
        &entry.signed_part(),
        None,
        &[boom::entry::Blob::of(text.as_bytes())],
    );
    place.commit_by_hand(&[event]);
    place.log().pop().unwrap()
}

/// The judge holds another program's entry to the same faults, and to a
/// page that its narratives lack.
#[test]
fn an_outline_of_another_program_counts_for_nothing_where_its_text_is_at_fault() {
    let place = Place::new();
    shop(&place);
    let held = page(&place, "how-to-read-this-book", None, "Read on.\n");
    let cases = [
        ("Some words.\n", "it is no TOML"),
        (
            "[pages]\nOverview = [\"what-the-shop-sells\"]\n",
            "line 2 of the outline's text: what-the-shop-sells stands under Overview, and the outline's narratives do not hold it",
        ),
        (
            "[repositories]\nshelf = { template = \"boom\" }\n",
            "the repository shelf is not registered",
        ),
    ];
    for (text, why) in cases {
        let logged = committed(&place, &by_hand(boom::judge::RULES, &[&held], text), text);
        assert_eq!(logged["counted"], false, "{logged}");
        assert!(logged["reason"].as_str().unwrap().contains(why), "{logged}");
    }
    let good = "[pages]\nOverview = [\"how-to-read-this-book\"]\n";
    let logged = committed(&place, &by_hand(boom::judge::RULES, &[&held], good), good);
    assert_eq!(logged["counted"], true, "{logged}");
}

// Rule set 15 brings the layout

/// An outline of rule set 13 counts whatever its body, its book is the one
/// that it was, and both stand once the tables are built again.
#[test]
fn rule_set_15_leaves_an_outline_of_rule_set_13_as_it_was() {
    let place = Place::new();
    shop(&place);
    let first = page(&place, "how-to-read-this-book", None, "Read on.\n");
    let text = "The book, in words.\n\n[pages]\n";
    let logged = committed(&place, &by_hand(13, &[&first], text), text);
    assert_eq!(logged["counted"], true, "{logged}");
    let before = place.show(DESIGN);
    assert_eq!(
        entries(&before["book"]["system"]["narratives"])[0],
        json!(["how-to-read-this-book", null, null])
    );
    assert_eq!(place.json(&["outline"])["template"], "boom");
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
    assert_eq!(place.show(DESIGN), before);
}

/// Before rule set 15 an outline holds one narrative at least, whatever its
/// body.
#[test]
fn rule_set_15_lets_an_outline_with_a_layout_hold_no_narrative() {
    let place = Place::new();
    shop(&place);
    let text = "template = \"boom\"\n";
    let logged = committed(&place, &by_hand(14, &[], text), text);
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("an outline holds one narrative at least"),
        "{reason}"
    );
    let logged = committed(&place, &by_hand(15, &[], text), text);
    assert_eq!(logged["counted"], true, "{logged}");
}

// boom outline

#[test]
fn boom_outline_with_no_outline_gives_booms_own_template() {
    let place = Place::new();
    place.made();
    let answer = place.json(&["outline"]);
    assert_eq!(answer["format"], "boom-outline/1");
    assert_eq!(answer["outline"], Value::Null);
    assert_eq!(answer["level"], json!({"system": true}));
    assert_eq!(answer["template"], "boom");
    assert_eq!(answer["instructions"], json!([INSTRUCTIONS]));
    assert_eq!(
        titles(&answer),
        [
            "Overview",
            "Conceptual design",
            "Logical design",
            "Physical design"
        ]
    );
    for heading in answer["headings"].as_array().unwrap() {
        assert_eq!(heading["pages"], json!([]));
        assert_ne!(heading["description"], "");
    }
}

/// The headings of a repository's template with the accepted pages of that
/// repository, the sections that they cover, and the instructions in their
/// order.
#[test]
fn boom_outline_gives_what_a_writer_reads() {
    let place = Place::new();
    let ada = shop(&place);
    let body = place.file("outline.toml", SHOP);
    let answer = place.json(&args(&body, &[]));
    let outline = answer["version"].as_str().unwrap().to_owned();
    place.accepted(DESIGN, &outline, &ada);
    let covering = "One.\n\n## Every  command\n\nWords that say When it says no.\n";
    let base = place.show("selling-a-thing")["newest"]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let file = place.file("again.md", covering);
    let next = place.json(&[
        "propose",
        "narrative",
        "selling-a-thing",
        "Selling a thing",
        "--body",
        &file,
        "--amends",
        &base,
        "--provenance",
        "run-1",
    ]);
    let next = next["version"].as_str().unwrap().to_owned();
    // A page that waits is no accepted page.
    let before = place.json(&["outline", "--repository", "till"]);
    assert_eq!(before["headings"][0]["pages"], json!([]));
    assert_eq!(before["headings"][0]["sections"][0]["covered"], false);
    place.accepted("selling-a-thing", &next, &ada);

    let answer = place.json(&["outline", "--repository", "till"]);
    assert_eq!(answer["outline"], format!("{DESIGN}@{outline}"));
    assert_eq!(answer["level"], json!({"repository": "till"}));
    assert_eq!(answer["template"], "command-line");
    assert_eq!(
        answer["instructions"],
        json!([
            INSTRUCTIONS,
            "Name each price.",
            "Show each command with what it prints.",
            "Show the till."
        ])
    );
    assert_eq!(titles(&answer), ["Commands", "Overview", "Terminal"]);
    assert_eq!(
        answer["headings"][0],
        json!({
            "title": "Commands",
            "description": "What a person types",
            "sections": [
                {"title": "Every command", "covered": true},
                {"title": "When it says no", "covered": false},
            ],
            "pages": [format!("selling-a-thing@{next}")],
        })
    );
    let words = place.run(&["outline", "--repository", "till"]).stdout;
    for line in [
        "Commands: What a person types\n",
        &format!("  page: selling-a-thing@{next}\n"),
        "  section: Every command\n",
        "  section: When it says no, which no page covers\n",
        "Terminal: How a session looks\n  no accepted page\n",
    ] {
        assert!(words.contains(line), "{line}: {words}");
    }

    // A repository with no template of its own takes the drive's.
    let stock = place.json(&["outline", "--repository", "stock"]);
    assert_eq!(stock["template"], "house");
    assert_eq!(titles(&stock), ["Overview", "Physical design"]);
}

// The rows of the book

/// The table `book_headings` holds the drive's headings and those of each
/// repository with a template of its own, and none after an outline with no
/// layout.
#[test]
fn the_headings_are_rows() {
    let place = Place::new();
    shop(&place);
    let body = place.file("outline.toml", SHOP);
    let first = place.json(&args(&body, &[]));
    let rows = |place: &Place| -> Vec<Value> {
        place
            .opened()
            .read(|conn| boom::ledger::rows_of(conn, "book_headings"))
            .unwrap()
            .into_iter()
            .map(|row| json!([row[0], row[1], row[2]]))
            .collect()
    };
    assert_eq!(
        rows(&place),
        [
            json!(["", 0, "Overview"]),
            json!(["", 1, "Physical design"]),
            json!(["till", 0, "Commands"]),
            json!(["till", 1, "Overview"]),
            json!(["till", 2, "Terminal"]),
        ]
    );
    place.json(&[
        "propose",
        "outline",
        DESIGN,
        "The design book",
        "--view",
        "book",
        "--narrative",
        "selling-a-thing",
        "--amends",
        first["version"].as_str().unwrap(),
        "--provenance",
        "run-1",
    ]);
    assert_eq!(rows(&place), Vec::<Value>::new());
}
