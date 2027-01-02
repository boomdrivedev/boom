//! The pages of the design book as rows, which the materializer writes
//! for a reader that runs no judge: the levels, the claims of each level,
//! and the paragraphs, the included claims, the notes, the relationship and
//! the tiers of each version.
//! Each test folds a store's log onto tables in memory, reads the rows by
//! SQL and looks at the statements of the events that it adds
//! (a-stores-materializers-write-what-a-view-reads).

use boom::claim::{Answer, Kind, Proposal};
use boom::db::{Bind as _, SqlValue};
use boom::entry::{Blob, Entry, Event};
use boom::ledger::Logged;
use serde_json::{json, Value};

use super::fold::{self, Fold, Folded};
use super::support::{self, Place};

/// The tables of the book's pages.
const PAGES: [&str; 7] = [
    "levels",
    "level_claims",
    "page_paragraphs",
    "page_claims",
    "page_notes",
    "page_relationships",
    "page_tiers",
];

/// The remote of the repository `name`.
fn remote(name: &str) -> String {
    format!("git@github.com:example/{name}.git")
}

/// A place whose first owner is ada, its log folded onto tables in memory
/// as it grows.
struct Pages {
    place: Place,
    ada: String,
    fold: Fold,
    folded: u64,
}

impl Pages {
    fn new() -> Pages {
        let place = Place::new();
        let ada = place.made();
        let mut pages = Pages {
            place,
            ada,
            fold: Fold::new(),
            folded: 0,
        };
        pages.taken();
        pages
    }

    /// Folds the events that the place's log gained since the last call,
    /// each of which counts, and gives them.
    fn taken(&mut self) -> Vec<Folded> {
        let events: Vec<Logged> = fold::log(&self.place)
            .into_iter()
            .filter(|event| event.number > self.folded)
            .collect();
        let folded = self.fold.fold(&events);
        for event in &folded {
            assert_eq!(self.fold.judgment(event.number), (true, None));
            self.folded = event.number;
        }
        folded
    }

    /// The one event that the place's log gained since the last fold.
    fn one(&mut self) -> Folded {
        let mut folded = self.taken();
        assert_eq!(folded.len(), 1);
        folded.remove(0)
    }

    /// Folds `event`, which the place's log does not hold, and gives it.
    fn put(&mut self, event: Logged) -> Folded {
        self.folded = event.number;
        let folded = self.fold.fold(&[event]).remove(0);
        assert_eq!(self.fold.judgment(folded.number), (true, None));
        folded
    }

    /// The rows that `sql` with the texts `binds` reads.
    fn read(&self, sql: &str, binds: &[&str]) -> Vec<Value> {
        use boom::db::Db as _;
        let binds: Vec<SqlValue> = binds.iter().map(|text| text.bind()).collect();
        self.fold
            .tables
            .rows(sql, &binds)
            .unwrap()
            .into_iter()
            .map(|row| Value::Array(row.0))
            .collect()
    }

    /// The ids of the levels, in the judge's order.
    fn levels(&self) -> Vec<Value> {
        self.read("SELECT level FROM levels ORDER BY repository, context", &[])
            .into_iter()
            .map(|row| row[0].clone())
            .collect()
    }

    /// The version of the context that the level `level` gives.
    fn context_version(&self, level: &str) -> Value {
        self.read(
            "SELECT context_version FROM levels WHERE level = ?",
            &[level],
        )[0][0]
            .clone()
    }

    /// The levels at which `level_claims` holds a version of `claim`, each
    /// `<name>@<version>`.
    fn at(&self, claim: &str) -> Vec<Value> {
        let (name, version) = claim.split_once('@').unwrap();
        self.read(
            "SELECT level FROM level_claims WHERE claim = ? AND version = ? ORDER BY level",
            &[name, version],
        )
        .into_iter()
        .map(|row| row[0].clone())
        .collect()
    }

    /// An agent's proposal of a version of `kind` `name`, giving its
    /// `<name>@<version>`.
    fn proposed(&self, kind: &str, name: &str, statement: &str, extra: &[&str]) -> String {
        let mut args = vec!["propose", kind, name, statement];
        let body = self.place.decision_body();
        if kind == "decision" && !extra.contains(&"--body") {
            args.extend(["--body", &body]);
        }
        args.extend(extra);
        args.extend(["--provenance", "run-1"]);
        format!("{name}@{}", fold::version(&self.place.json(&args)))
    }

    /// Ada's accept of `target`.
    fn accept(&self, target: &str) {
        self.place.json(&["accept", target, "--key", &self.ada]);
    }

    /// The withdrawal of `target` by the agent that proposed it.
    fn withdraw(&self, target: &str) {
        self.place.json(&[
            "withdraw",
            target,
            "--reason",
            "Said elsewhere.",
            "--provenance",
            "run-1",
        ]);
    }

    /// A version of the context `name` that owns `globs`, which ada
    /// accepts.
    fn context(&self, name: &str, globs: &[&str], amends: Option<&str>) -> String {
        let context = self.context_proposed(name, globs, amends);
        self.accept(&context);
        context
    }

    fn context_proposed(&self, name: &str, globs: &[&str], amends: Option<&str>) -> String {
        let mut extra = Vec::new();
        for glob in globs {
            extra.extend(["--path", *glob]);
        }
        if let Some(amends) = amends {
            extra.extend(["--amends", amends.split_once('@').unwrap().1]);
        }
        let statement = format!("The part {name} of the work.");
        self.proposed("context", name, &statement, &extra)
    }
}

/// The statements of `folded` that write or delete a row of one of
/// `tables`.
fn on<'a>(folded: &'a Folded, tables: &[&str]) -> Vec<&'a boom::db::SqlStatement> {
    folded
        .writes
        .iter()
        .filter(|statement| {
            tables.iter().any(|table| {
                [
                    format!("INTO {table} "),
                    format!("UPDATE {table} "),
                    format!("DELETE FROM {table} "),
                ]
                .iter()
                .any(|words| statement.sql.contains(words))
            })
        })
        .collect()
}

/// The rows give each level of the store.
#[test]
fn each_level_of_the_store() {
    // Before the first event there is no level.
    assert!(Fold::new().rows("levels").is_empty());

    // Three levels.
    let mut pages = Pages::new();
    assert_eq!(pages.levels(), ["system"]);
    pages
        .place
        .repo_added(&pages.ada, "shop", support::SHOP_REMOTE);
    let billing = pages.context("billing", &["shop:src/billing/**"], None);
    pages.taken();
    assert_eq!(pages.levels(), ["system", "shop", "shop/billing"]);
    let first = billing.split_once('@').unwrap().1.to_owned();
    assert_eq!(
        pages.read("SELECT * FROM levels ORDER BY repository, context", &[]),
        [
            json!(["system", null, null, null]),
            json!(["shop", "shop", null, null]),
            json!(["shop/billing", "shop", "billing", first]),
        ]
    );

    // A repository that only a version names.
    let books = pages.proposed(
        "invariant",
        "books-balance",
        "The books balance.",
        &["--repository", "books"],
    );
    pages.taken();
    assert_eq!(pages.levels(), ["system", "books", "shop", "shop/billing"]);
    pages.withdraw(&books);
    pages.taken();
    assert_eq!(pages.levels(), ["system", "books", "shop", "shop/billing"]);

    // A newer version of an accepted context.
    let next = pages.context_proposed("billing", &["shop:src/bills/**"], Some(&billing));
    pages.taken();
    assert_eq!(pages.context_version("shop/billing"), first);
    pages.accept(&next);
    pages.taken();
    assert_eq!(
        pages.context_version("shop/billing"),
        next.split_once('@').unwrap().1
    );

    // A context that leaves a repository.
    let ledger = pages.context(
        "ledger",
        &["shop:src/ledger/**", "till:src/ledger/**"],
        None,
    );
    pages.taken();
    assert_eq!(
        pages.levels(),
        [
            "system",
            "books",
            "shop",
            "shop/billing",
            "shop/ledger",
            "till",
            "till/ledger"
        ]
    );
    pages.context("ledger", &["till:src/ledger/**"], Some(&ledger));
    pages.taken();
    assert_eq!(
        pages.levels(),
        [
            "system",
            "books",
            "shop",
            "shop/billing",
            "till",
            "till/ledger"
        ]
    );
}

/// The rows give each level that a version binds.
#[test]
fn each_level_that_a_version_binds() {
    let mut pages = Pages::new();
    pages.context("billing", &["shop:src/billing/**"], None);

    // A version of a repository and a context.
    let refunds = pages.proposed(
        "invariant",
        "refunds-name-their-payment",
        "A refund names its payment.",
        &["--repository", "shop", "--context", "billing"],
    );
    pages.taken();
    assert_eq!(pages.at(&refunds), ["shop", "shop/billing"]);

    // An accept writes no row.
    pages.accept(&refunds);
    let accept = pages.one();
    assert!(on(&accept, &["level_claims"]).is_empty());
    assert_eq!(
        pages.read(
            "SELECT status FROM versions WHERE name = 'refunds-name-their-payment'",
            &[]
        ),
        [json!(["accepted"])]
    );

    // A context whose repositories change.
    let ledger = pages.context(
        "ledger",
        &["shop:src/ledger/**", "till:src/ledger/**"],
        None,
    );
    let entries = pages.proposed(
        "invariant",
        "entries-balance",
        "The entries of a ledger balance.",
        &["--context", "ledger"],
    );
    let days = pages.proposed(
        "invariant",
        "days-close",
        "A day closes one time.",
        &["--context", "ledger"],
    );
    pages.taken();
    for claim in [&entries, &days] {
        assert_eq!(pages.at(claim), ["shop/ledger", "till/ledger"]);
    }
    pages.context("ledger", &["till:src/ledger/**"], Some(&ledger));
    pages.taken();
    for claim in [&entries, &days] {
        assert_eq!(pages.at(claim), ["till/ledger"]);
    }
    assert_eq!(pages.at(&refunds), ["shop", "shop/billing"]);

    // A context of no repository. No proposal of a context without a glob
    // counts, so the tables are given one by hand.
    pages.context("drafts", &["shop:drafts/**"], None);
    pages.taken();
    for sql in [
        "UPDATE versions SET repositories = '[]' WHERE name = 'drafts'",
        "DELETE FROM paths WHERE name = 'drafts'",
        "DELETE FROM levels WHERE context = 'drafts'",
    ] {
        assert_eq!(pages.fold.tables.execute(sql, []).unwrap(), 1, "{sql}");
    }
    let drafts = pages.proposed(
        "invariant",
        "drafts-are-kept",
        "A draft is kept.",
        &["--context", "drafts"],
    );
    pages.taken();
    assert_eq!(pages.at(&drafts), ["system"]);

    // A repository named system.
    let mut pages = Pages::new();
    pages
        .place
        .repo_added(&pages.ada, "system", &remote("system"));
    let clocks = pages.proposed(
        "invariant",
        "clocks-agree",
        "The clocks agree.",
        &["--repository", "system"],
    );
    pages.taken();
    assert_eq!(
        pages.fold.rows("levels"),
        [json!(["system", null, null, null])]
    );
    assert_eq!(pages.at(&clocks), ["system"]);

    // No row of a claim of another kind.
    pages.context("billing", &["shop:src/billing/**"], None);
    fold::narrating(&pages.place, "the-shop", &[&clocks]);
    pages.taken();
    assert_eq!(pages.fold.rows("level_claims").len(), 1);
}

/// The rows of `page_paragraphs` of `target`, `<name>@<version>`: each
/// one's number, kind and HTML.
fn paragraphs(pages: &Pages, target: &str) -> Vec<Value> {
    let (name, version) = target.split_once('@').unwrap();
    pages.read(
        "SELECT number, kind, html FROM page_paragraphs WHERE claim = ? AND version = ? \
         ORDER BY number",
        &[name, version],
    )
}

/// The rows give each paragraph of each version, and a row's HTML names
/// an image by its fingerprint.
#[test]
fn each_paragraph_of_a_version() {
    // A narrative and an invariant.
    let mut pages = Pages::new();
    let amounts = pages.proposed(
        "invariant",
        "amounts-in-cents",
        "An amount is in cents & <whole>.",
        &[],
    );
    let story = pages.place.narrative(
        "the-shop",
        "The shop, end to end",
        "# The shop\n\nA shop sells things.\n\n- A cart holds them.\n- A till sells them.\n",
        &[],
    );
    let story = format!("the-shop@{}", fold::version(&story));
    pages.taken();
    assert_eq!(
        paragraphs(&pages, &amounts),
        [json!([
            0,
            "statement",
            "<p>An amount is in cents &amp; &lt;whole&gt;.</p>"
        ])]
    );
    let kinds: Vec<Value> = paragraphs(&pages, &story)
        .iter()
        .map(|row| json!([row[0], row[1]]))
        .collect();
    assert_eq!(
        kinds,
        [
            json!([0, "statement"]),
            json!([1, "heading"]),
            json!([2, "text"]),
            json!([3, "item"]),
            json!([4, "item"]),
        ]
    );

    // A body with many paragraphs.
    let mut body = support::DECISION.to_owned();
    let held = boom::narrative::paragraphs(&body).len();
    for at in held..250 {
        body.push_str(&format!("\nThe part {at} follows it.\n"));
    }
    assert_eq!(boom::narrative::paragraphs(&body).len(), 250);
    let file = pages.place.file("long.md", &body);
    let long = pages.proposed(
        "decision",
        "one-way-for-each-part",
        "Each part goes one way.",
        &["--body", &file],
    );
    let proposal = pages.one();
    assert_eq!(paragraphs(&pages, &long).len(), 251);
    assert_eq!(on(&proposal, &["page_paragraphs"]).len(), 3);

    // An image that the version names, and one that it does not.
    let image = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    let hex = boom::sha256_hex(image);
    std::fs::write(pages.place.dir.path().join("parts.svg"), image).unwrap();
    let pictured = pages.place.narrative(
        "the-parts",
        "The parts of the shop",
        "# The parts\n\n![The parts](parts.svg)\n",
        &[],
    );
    let pictured = format!("the-parts@{}", fold::version(&pictured));
    pages.taken();
    let html = paragraphs(&pages, &pictured)[2][2]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        html.contains(&format!(
            "<img src=\"blob:sha256-{hex}\" alt=\"The parts\">"
        )),
        "{html}"
    );
    let linked = by_hand(
        &pages,
        "the-linked-parts",
        b"![The parts](https://example.com/parts.svg)\n",
    );
    let target = named(&linked);
    pages.put(linked);
    let html = paragraphs(&pages, &target)[1][2]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(html.contains("[image: The parts]"), "{html}");
    assert!(!html.contains("example.com"), "{html}");

    // A body that is not text.
    let garbled = by_hand(&pages, "the-garbled-parts", &[0x23, 0x20, 0xff, 0xfe, 0x0a]);
    let target = named(&garbled);
    pages.put(garbled);
    assert_eq!(
        paragraphs(&pages, &target),
        [json!([0, "statement", "<p>The parts.</p>"])]
    );
    let after = by_hand(&pages, "the-next-parts", b"The next part.\n");
    let target = named(&after);
    pages.put(after);
    assert_eq!(paragraphs(&pages, &target).len(), 2);
}

/// The event of an agent's proposal of the narrative `name` with the body
/// `body`, whatever its bytes are, after the last that `pages` folded.
fn by_hand(pages: &Pages, name: &str, body: &[u8]) -> Logged {
    let blob = Blob::of(body);
    let proposal = Proposal::new(
        Kind::Narrative,
        name,
        "The parts.",
        Vec::new(),
        Some(blob.fingerprint.clone()),
        None,
        None,
    );
    let entry = fold::proposed("run-1", proposal);
    let event = Event::of(&entry.signed_part(), None, &[blob]);
    Logged {
        number: pages.folded + 1,
        parent: pages.folded,
        name: event.name.clone(),
        args: event.args(),
        client: "a-client".to_owned(),
        session: "a-session".to_owned(),
    }
}

/// The `<name>@<version>` that `event` proposes.
fn named(event: &Logged) -> String {
    let entry = Entry::parse(&Event::signed_of(&event.args)).unwrap();
    let (name, version) = entry.act.targets()[0];
    format!("{name}@{version}")
}

/// The rows give the claims that a narrative includes.
#[test]
fn the_claims_that_a_narrative_includes() {
    let mut pages = Pages::new();
    let refunds = pages.proposed(
        "invariant",
        "refunds-name-an-order",
        "A refund names its order.",
        &[],
    );
    let amounts = pages.proposed(
        "invariant",
        "amounts-in-cents",
        "An amount is in cents.",
        &[],
    );
    // Paragraphs 2 and 4 name the first claim, and none the second.
    let story = pages.place.narrative(
        "the-shop",
        "The shop, end to end",
        "# The shop\n\nA refund names its order: `refunds-name-an-order`.\n\nA till sells.\n\n\
         By `refunds-name-an-order`, no refund stands alone.\n",
        &["--includes", &refunds, "--includes", &amounts],
    );
    let story = fold::version(&story);
    pages.taken();
    let row = |position: u64, target: &str, paragraph: Value| {
        let (name, version) = target.split_once('@').unwrap();
        json!(["the-shop", story, position, name, version, paragraph])
    };
    let rows = [row(0, &refunds, json!(2)), row(1, &amounts, json!(null))];
    assert_eq!(pages.fold.rows("page_claims"), rows);

    // An included claim that is accepted.
    pages.accept(&refunds);
    let accept = pages.one();
    assert!(on(&accept, &["page_claims"]).is_empty());
    assert_eq!(pages.fold.rows("page_claims"), rows);
    assert_eq!(
        pages.read(
            "SELECT status FROM versions WHERE name = 'refunds-name-an-order'",
            &[]
        ),
        [json!(["accepted"])]
    );
}

/// The rows give how the contexts of each version of a relationship relate,
/// before a person accepts it, and an accept writes none of them.
#[test]
fn how_the_contexts_of_a_relationship_relate() {
    let mut pages = Pages::new();
    for name in ["catalog", "checkout"] {
        pages.context(name, &[&format!("shop:src/{name}/**")], None);
    }
    let related = pages.proposed(
        "relationship",
        "checkout-conforms-to-catalog",
        "It takes each price as it is.",
        &[
            "--pattern",
            "conformist",
            "--upstream",
            "catalog",
            "--downstream",
            "checkout",
        ],
    );
    pages.taken();
    let (name, version) = related.split_once('@').unwrap();
    let rows = pages.fold.rows("page_relationships");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((&rows[0][0], &rows[0][1]), (&json!(name), &json!(version)));
    let held: Value = serde_json::from_str(rows[0][2].as_str().unwrap()).unwrap();
    assert_eq!(held["pattern"], "conformist");
    assert_eq!(rows[0][3], "catalog -> checkout: conformist");
    assert!(pages.fold.rows("map_relationships").is_empty());
    assert_eq!(paragraphs(&pages, &related).len(), 1);
    // It binds no level.
    assert!(pages.at(&related).is_empty());

    pages.accept(&related);
    let accept = pages.one();
    assert!(on(&accept, &PAGES).is_empty());
    assert_eq!(pages.fold.rows("page_relationships"), rows);
}

/// The rows give the tiers of each version of a context, and each glob
/// whose paths can get a lighter tier by the accept of a version that
/// waits, written again where an act on another version changes them.
#[test]
fn the_tiers_of_each_version_of_a_context() {
    const GLOB: &str = "shop:src/payments/**";
    let tiers = |pages: &Pages, target: &str| {
        let (name, version) = target.split_once('@').unwrap();
        let row = pages
            .read(
                "SELECT testing_tier, planning_tier, lighter FROM page_tiers \
                 WHERE claim = ? AND version = ?",
                &[name, version],
            )
            .remove(0);
        let lighter: Value = serde_json::from_str(row[2].as_str().unwrap()).unwrap();
        json!([row[0], row[1], lighter])
    };
    let lighter = |from: &str, to: &str| json!([{"tier": "testing_tier", "glob": GLOB, "from": from, "to": to}]);
    let mut pages = Pages::new();
    let payments = |pages: &Pages, statement: &str, extra: &[&str]| {
        let args = [&["--path", GLOB][..], extra].concat();
        pages.proposed("context", "payments", statement, &args)
    };
    let first = payments(
        &pages,
        "Payments charges a card.",
        &["--testing-tier", "critical"],
    );
    pages.accept(&first);
    // A claim of another kind has no row.
    pages.proposed("invariant", "clocks-agree", "The clocks agree.", &[]);
    pages.taken();
    assert_eq!(tiers(&pages, &first), json!(["critical", null, []]));
    assert_eq!(pages.fold.rows("page_tiers").len(), 1);

    // Two versions that wait, each compared with the accepted one.
    let (_, base) = first.split_once('@').unwrap();
    let low = payments(
        &pages,
        "Payments charges a card.",
        &["--testing-tier", "low", "--amends", base],
    );
    let standard = payments(
        &pages,
        "Payments charges a card.",
        &[
            "--testing-tier",
            "standard",
            "--planning-tier",
            "manual",
            "--amends",
            base,
        ],
    );
    pages.taken();
    assert_eq!(
        tiers(&pages, &low),
        json!(["low", null, lighter("critical", "low")])
    );
    let waiting = json!(["standard", "manual", lighter("critical", "standard")]);
    assert_eq!(tiers(&pages, &standard), waiting);

    // The end of one's wait empties its row, and writes no other.
    pages
        .place
        .json(&["reject", &low, "--drop", "--key", &pages.ada]);
    let drop = pages.one();
    let written = on(&drop, &PAGES);
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(written[0].sql.contains("INTO page_tiers "), "{written:?}");
    assert_eq!(tiers(&pages, &low), json!(["low", null, []]));
    assert_eq!(tiers(&pages, &standard), waiting);

    // So does an accept, and the accepted version's row stays.
    pages.accept(&standard);
    pages.taken();
    assert_eq!(tiers(&pages, &standard), json!(["standard", "manual", []]));
    assert_eq!(tiers(&pages, &first), json!(["critical", null, []]));
    support::held_to_every_page(&pages.fold.tables, "the accept");
}

/// A term of a context stands at the context's level, and one that moves
/// there leaves its row at its repository, whose version is out of force.
#[test]
fn a_term_that_moves_to_a_context() {
    let mut pages = Pages::new();
    pages.context("billing", &["shop:src/billing/**"], None);
    let wide = pages.proposed(
        "term",
        "refund",
        "Money that goes back.",
        &["--repository", "shop"],
    );
    pages.accept(&wide);
    let (_, base) = wide.split_once('@').unwrap();
    let noted = pages.place.noted(&wide, 0, "Say to whom.");
    let answer = format!("{}=To a customer.", noted["note"].as_str().unwrap());
    pages.taken();
    assert_eq!(the_note(&pages).0, 1);
    let moved = pages.proposed(
        "term",
        "refund",
        "Money that a customer gets back.",
        &[
            "--amends",
            base,
            "--context",
            "billing",
            "--answers",
            &answer,
        ],
    );
    pages.taken();
    // The answer is a version of the context's term, and the note is on the
    // repository's.
    let (open, shown) = the_note(&pages);
    assert_eq!(open, 0);
    assert_eq!(shown["answer"]["version"], moved.split_once('@').unwrap().1);
    assert_eq!(pages.at(&wide), ["shop"]);
    assert_eq!(pages.at(&moved), ["shop/billing"]);
    pages.accept(&moved);
    pages.taken();
    support::held_to_every_page(&pages.fold.tables, "the move");
    assert_eq!(
        pages.read(
            "SELECT count(*) FROM versions WHERE status = 'accepted' AND name = 'refund'",
            &[]
        ),
        [json!([1])]
    );
}

/// The one row of `page_notes`: whether it is open, and the note as
/// shown.
fn the_note(pages: &Pages) -> (Value, Value) {
    let rows = pages.read("SELECT open, shown FROM page_notes", &[]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let shown = serde_json::from_str(rows[0][1].as_str().unwrap()).unwrap();
    (rows[0][0].clone(), shown)
}

/// The rows give each note with whether it is open.
#[test]
fn a_note_open_and_answered() {
    // A note, its answer and the answer's end.
    let mut pages = Pages::new();
    let first = pages.proposed("invariant", "carts-expire", "A cart expires.", &[]);
    let (_, base) = first.split_once('@').unwrap();
    let noted = pages.place.noted(&first, 0, "Say from when.");
    let name = noted["note"].as_str().unwrap().to_owned();
    pages.taken();
    let (open, shown) = the_note(&pages);
    assert_eq!(open, 1);
    assert_eq!(
        (&shown["note"], &shown["answer"]),
        (&json!(name), &json!(null))
    );
    assert_eq!(
        pages.read(
            "SELECT note, claim, version, paragraph, entry FROM page_notes",
            &[]
        ),
        [json!([name, "carts-expire", base, 0, pages.folded])]
    );
    let answer = |words: &str| format!("{name}={words}");
    let second = pages.proposed(
        "invariant",
        "carts-expire",
        "A cart expires a day after its last change.",
        &[
            "--amends",
            base,
            "--answers",
            &answer("From its last change."),
        ],
    );
    pages.taken();
    let (open, shown) = the_note(&pages);
    assert_eq!(open, 0);
    assert_eq!(
        shown["answer"],
        json!({
            "version": second.split_once('@').unwrap().1,
            "words": "From its last change."
        })
    );
    pages.withdraw(&second);
    pages.taken();
    let (open, shown) = the_note(&pages);
    assert_eq!((open, &shown["answer"]), (json!(1), &json!(null)));

    // An answer that a person rejects, where a later version answers the
    // note too. The judge counts no answer to a note that is not open, so
    // the later version's is put in the tables by hand.
    let third = pages.proposed(
        "invariant",
        "carts-expire",
        "A cart expires in a day.",
        &["--answers", &answer("In a day.")],
    );
    let (_, base) = third.split_once('@').unwrap();
    let fourth = pages.proposed(
        "invariant",
        "carts-expire",
        "A cart expires in a day and a night.",
        &["--amends", base],
    );
    pages.taken();
    let (_, later) = fourth.split_once('@').unwrap();
    let held = pages.read("SELECT proposal FROM versions WHERE version = ?", &[later]);
    let mut proposal: Proposal = serde_json::from_str(held[0][0].as_str().unwrap()).unwrap();
    proposal.answers.push(Answer {
        note: name.clone(),
        words: "In a day and a night.".to_owned(),
    });
    let changed = pages
        .fold
        .tables
        .execute(
            "UPDATE versions SET proposal = ?1 WHERE version = ?2",
            [serde_json::to_string(&proposal).unwrap(), later.to_owned()],
        )
        .unwrap();
    assert_eq!(changed, 1);
    // The newer draft superseded the first, which waits again here, so
    // that a person can reject it.
    pages
        .fold
        .tables
        .execute(
            "UPDATE versions SET status = 'proposed' WHERE version = ?1",
            [base],
        )
        .unwrap();
    let last = fold::log(&pages.place).pop().unwrap();
    let reject = signed_reject(&pages, &last, &third);
    pages.put(reject);
    let (open, shown) = the_note(&pages);
    assert_eq!(open, 0);
    assert_eq!(shown["answer"]["version"], later);

    // A send.
    let mut pages = Pages::new();
    let carts = pages.proposed("invariant", "carts-expire", "A cart expires.", &[]);
    pages.accept(&carts);
    pages.place.noted(&carts, 0, "Say from when.");
    pages.taken();
    let before = pages.fold.rows("page_notes");
    pages.place.json(&["send"]);
    let send = pages.one();
    assert!(on(&send, &["page_notes"]).is_empty());
    assert_eq!(pages.fold.rows("page_notes"), before);
}

/// The event of ada's signed reject of `target` after `last`, the log's
/// last event, read up to it as the tables of `pages` hold the log.
fn signed_reject(pages: &Pages, last: &Logged, target: &str) -> Logged {
    let (name, version) = target.split_once('@').unwrap();
    let entry = Entry {
        read: Some(boom::entry::Read {
            read_up_to: boom::entry::ReadUpTo {
                number: last.number,
                head: boom::store::head_at(&pages.fold.tables, last.number)
                    .unwrap()
                    .unwrap(),
            },
            signers_last_act: boom::store::last_signed(&pages.fold.tables, "ada").unwrap(),
        }),
        act: boom::entry::Act::Rejected {
            versions: vec![boom::entry::Named {
                name: name.to_owned(),
                version: version.to_owned(),
            }],
            reason: "Too short.".to_owned(),
            round: None,
        },
        ..support::accept_entry("ada", name, version)
    };
    let signed = entry.signed_part();
    let signature =
        pages
            .place
            .keys
            .sign_with(std::path::Path::new(&pages.ada), "boom", signed.as_bytes());
    let event = Event::of(&signed, Some(&signature), &[]);
    Logged {
        number: last.number + 1,
        parent: last.number,
        name: event.name.clone(),
        args: event.args(),
        client: last.client.clone(),
        session: last.session.clone(),
    }
}

/// The names of the rows of `book` that `folded` writes, each time that it
/// writes one.
fn written(folded: &Folded) -> Vec<String> {
    on(folded, &["book"])
        .iter()
        .map(|statement| {
            // An insert gives the name first, and an update last.
            let name = if statement.sql.contains("INTO book ") {
                statement.binds.first()
            } else {
                statement.binds.last()
            };
            match name {
                Some(SqlValue::Text(name)) => name.clone(),
                other => panic!("{}: {other:?}", statement.sql),
            }
        })
        .collect()
}

/// The rows of `book`, which are those of the judge's book.
fn books(pages: &Pages) -> Vec<Value> {
    let state = boom::store::view_state(&pages.fold.tables).unwrap();
    let rows = pages.fold.rows("book");
    assert_eq!(rows, support::book_rows(&state));
    assert_eq!(
        boom::view::kept(&pages.fold.tables).unwrap(),
        boom::view::book(&state, None)
    );
    rows
}

/// An event writes only the rows of the book that it changes, and reads
/// none of the others.
#[test]
fn an_event_writes_the_changed_rows_of_the_book() {
    // Twenty narratives, `part-00` to `part-20` without `part-10`, in no
    // outline.
    let mut pages = Pages::new();
    for at in (0..=20).filter(|at| *at != 10) {
        fold::narrating(&pages.place, &format!("part-{at:02}"), &[]);
    }
    pages.taken();
    let before = books(&pages);
    assert_eq!(before.len(), 20);
    let reads_no_book = |folded: &Folded| {
        for read in &folded.reads {
            assert!(!read.sql.contains("FROM book"), "{}", read.sql);
        }
    };

    // A note on one narrative among twenty.
    let version = pages.read("SELECT version FROM book WHERE name = 'part-03'", &[]);
    let target = format!("part-03@{}", version[0][0].as_str().unwrap());
    pages.place.noted(&target, 2, "Say what a claim is.");
    let note = pages.one();
    assert_eq!(written(&note), ["part-03"]);
    reads_no_book(&note);
    let mut noted = before.clone();
    assert_eq!(noted[3][9], 0);
    noted[3][9] = json!(1);
    assert_eq!(books(&pages), noted);

    // A note on a claim that is no narrative.
    let carts = pages.proposed("invariant", "carts-expire", "A cart expires.", &[]);
    pages.taken();
    pages.place.noted(&carts, 0, "Say from when.");
    let note = pages.one();
    assert!(on(&note, &["book"]).is_empty());
    reads_no_book(&note);

    // A narrative that enters the middle.
    let entering = fold::narrating(&pages.place, "part-10", &[]);
    let proposal = pages.one();
    assert_eq!(written(&proposal), ["part-10"]);
    reads_no_book(&proposal);
    assert_eq!(books(&pages).len(), 21);

    // A narrative that leaves.
    pages.withdraw(&entering);
    let withdrawal = pages.one();
    assert!(written(&withdrawal).iter().all(|name| name == "part-10"));
    assert_eq!(books(&pages), noted);

    // A draft of an accepted narrative, which the book does not show.
    let standing = pages.read("SELECT version FROM book WHERE name = 'part-04'", &[]);
    let standing = standing[0][0].as_str().unwrap().to_owned();
    pages.accept(&format!("part-04@{standing}"));
    let accept = pages.one();
    assert_eq!(written(&accept), ["part-04"]);
    reads_no_book(&accept);
    let accepted = books(&pages);
    assert_eq!(accepted[4][8], "accepted");
    let answer = pages.place.narrative(
        "part-04",
        "The shop, from the till",
        support::NARRATIVE,
        &["--amends", &standing],
    );
    let draft = pages.one();
    assert!(on(&draft, &["book"]).is_empty());
    reads_no_book(&draft);
    assert_eq!(books(&pages), accepted);

    // The accept of the draft, which the book then shows.
    pages.accept(&format!("part-04@{}", fold::version(&answer)));
    let accept = pages.one();
    assert_eq!(written(&accept), ["part-04"]);
    reads_no_book(&accept);
    let shown = books(&pages);
    assert_eq!(shown[4][6], answer["version"]);
    assert_eq!(shown[4][7], "The shop, from the till");
}

/// An outline gives each narrative that it holds its place, a new version
/// of it writes the places that it changes, and a narrative that it holds
/// keeps its row where each version of it is closed.
#[test]
fn an_outline_places_the_rows_of_the_book() {
    let mut pages = Pages::new();
    let parts: Vec<String> = (0..4)
        .map(|at| fold::narrating(&pages.place, &format!("part-{at}"), &[]))
        .collect();
    pages.taken();
    let outline = |pages: &Pages, base: Option<&str>, held: &[&String]| {
        let mut args = vec![
            "propose",
            "outline",
            "the-design-book",
            "The design book",
            "--view",
            "book",
            "--provenance",
            "run-1",
        ];
        for narrative in held {
            args.extend(["--narrative", narrative.as_str()]);
        }
        if let Some(base) = base {
            args.extend(["--amends", base]);
        }
        fold::version(&pages.place.json(&args))
    };
    let places = |pages: &Pages| -> Vec<Value> {
        books(pages)
            .iter()
            .filter(|row| row[1] != "outline")
            .map(|row| json!([row[0], row[4]]))
            .collect()
    };
    let first = outline(&pages, None, &[&parts[2], &parts[0], &parts[1]]);
    pages.taken();
    assert_eq!(
        places(&pages),
        [
            json!(["part-0", 1]),
            json!(["part-1", 2]),
            json!(["part-2", 0]),
            json!(["part-3", null]),
        ]
    );

    // A withdrawn narrative stays where the outline holds it, and leaves
    // where it does not.
    pages.withdraw(&parts[1]);
    pages.withdraw(&parts[3]);
    pages.taken();
    let held = [
        json!(["part-0", 1]),
        json!(["part-1", 2]),
        json!(["part-2", 0]),
    ];
    assert_eq!(places(&pages), held);

    // The next version keeps the place of `part-2`, leaves the withdrawn
    // one out and takes in the one that had left.
    let second = outline(&pages, Some(&first), &[&parts[2], &parts[3], &parts[0]]);
    let event = pages.one();
    assert!(!written(&event).contains(&"part-2".to_owned()));
    assert_eq!(
        places(&pages),
        [
            json!(["part-0", 2]),
            json!(["part-2", 0]),
            json!(["part-3", 1]),
        ]
    );

    // The outline's newest version, withdrawn: the rows are the judge's book
    // still.
    pages.withdraw(&format!("the-design-book@{second}"));
    pages.taken();
    books(&pages);
}

/// The rows give the judge's levels, its book and its page of every
/// version after each event of a log with each change of a page.
#[test]
fn the_rows_are_the_judges_pages_after_each_event() {
    let pages = Pages::new();
    let place = &pages.place;
    place.repo_added(&pages.ada, "shop", support::SHOP_REMOTE);
    place.repo_added(&pages.ada, "till", &remote("till"));
    // Contexts of one and of two repositories, one with a version that
    // waits.
    let billing = pages.context("billing", &["shop:src/billing/**"], None);
    let ledger = pages.context(
        "ledger",
        &["shop:src/ledger/**", "till:src/ledger/**"],
        None,
    );
    pages.context_proposed("drafts", &["books:drafts/**"], None);
    // A context with a tier, and two versions that wait and give its paths
    // a lighter one: the one is dropped, and the other accepted.
    let tiered = |tier: &str, extra: &[&str]| {
        let mut args = vec!["--path", "shop:src/payments/**", "--testing-tier", tier];
        args.extend(extra);
        pages.proposed("context", "payments", "Payments charges a card.", &args)
    };
    let critical = tiered("critical", &[]);
    pages.accept(&critical);
    let (_, base) = critical.split_once('@').unwrap();
    let low = tiered("low", &["--amends", base]);
    let standard = tiered("standard", &["--amends", base]);
    place.json(&["reject", &low, "--drop", "--key", &pages.ada]);
    pages.accept(&standard);
    // Claims that bind each level.
    let clocks = pages.proposed("invariant", "clocks-agree", "The clocks agree.", &[]);
    pages.accept(&clocks);
    let prices = pages.proposed(
        "decision",
        "prices-with-tax",
        "Prices are shown with their tax.",
        &["--repository", "shop", "--repository", "till"],
    );
    pages.accept(&prices);
    let entries = pages.proposed(
        "invariant",
        "entries-balance",
        "The entries of a ledger balance.",
        &["--context", "ledger"],
    );
    pages.accept(&entries);
    let refunds = pages.proposed(
        "assumption",
        "refunds-are-few",
        "Few orders are refunded.",
        &["--repository", "shop", "--context", "billing"],
    );
    // A term of one word in two repositories, each with a note.
    for repository in ["shop", "till"] {
        let term = pages.proposed(
            "term",
            "order",
            &format!("What a customer buys at the {repository}."),
            &["--repository", repository],
        );
        pages.accept(&term);
        place.noted(
            &term,
            0,
            &format!("Say which customer of the {repository}."),
        );
    }
    // A narrative that includes claims, a note on it, its send back, and
    // its next version, which answers the note.
    let story = fold::narrating(place, "the-shop", &[&clocks, &refunds]);
    let note = place.noted(&story, 2, "Say what a claim is.");
    let note = note["note"].as_str().unwrap().to_owned();
    place.json(&["reject", &story, "--send-back", "--key", &pages.ada]);
    let (_, base) = story.split_once('@').unwrap();
    let next = place.narrative(
        "the-shop",
        "The shop, from end to end",
        &format!(
            "{}\nBy `clocks-agree`, each till has one time.\n",
            support::NARRATIVE
        ),
        &[
            "--amends",
            base,
            "--answers",
            &format!("{note}=Paragraph 6 says it."),
            "--includes",
            &clocks,
            "--includes",
            &entries,
        ],
    );
    let next = format!("the-shop@{}", fold::version(&next));
    // An outline that holds it, and an accept of the narrative.
    pages.proposed(
        "outline",
        "the-design-book",
        "The design book",
        &["--view", "book", "--narrative", &next],
    );
    pages.accept(&next);
    // The contexts' repositories change: one leaves the shop, and one
    // comes to the till.
    pages.context("ledger", &["till:src/ledger/**"], Some(&ledger));
    pages.context(
        "billing",
        &["shop:src/billing/**", "till:src/billing/**"],
        Some(&billing),
    );
    // A note answered, and the answer withdrawn.
    let note = place.noted(&entries, 0, "Say when.");
    let note = note["note"].as_str().unwrap().to_owned();
    let (_, base) = entries.split_once('@').unwrap();
    let answering = pages.proposed(
        "invariant",
        "entries-balance",
        "The entries of a ledger balance each night.",
        &[
            "--amends",
            base,
            "--answers",
            &format!("{note}=Each night."),
            "--context",
            "ledger",
        ],
    );
    pages.withdraw(&answering);
    // A supersession.
    let superseding = place.json(&[
        "supersede",
        "clocks-agree",
        "clocks-follow-one",
        "Each clock follows one.",
        "--reason",
        "Two clocks never agree.",
        "--provenance",
        "run-1",
    ]);
    pages.accept(&format!(
        "clocks-follow-one@{}",
        fold::version(&superseding)
    ));
    // A term that moves from its repository to a context, where the version
    // that moves it answers the note on the wider term: its drop opens the
    // note again, and its next version is accepted.
    let refund = pages.proposed(
        "term",
        "refund",
        "Money that goes back.",
        &["--repository", "shop"],
    );
    pages.accept(&refund);
    let note = place.noted(&refund, 0, "Say to whom.");
    let note = note["note"].as_str().unwrap().to_owned();
    let (_, base) = refund.split_once('@').unwrap();
    let moving = |meaning: &str| {
        pages.proposed(
            "term",
            "refund",
            meaning,
            &[
                "--amends",
                base,
                "--context",
                "billing",
                "--answers",
                &format!("{note}=To the customer."),
            ],
        )
    };
    let moved = moving("Money that goes back to a customer.");
    place.json(&["reject", &moved, "--drop", "--key", &pages.ada]);
    let moved = moving("Money that a customer gets back.");
    pages.accept(&moved);
    // A relationship with a note, its next version, which turns it, and
    // the accept of that.
    let relating = |upstream: &str, downstream: &str, extra: &[&str]| {
        let mut args = vec![
            "--pattern",
            "conformist",
            "--upstream",
            upstream,
            "--downstream",
            downstream,
        ];
        args.extend(extra);
        pages.proposed(
            "relationship",
            "ledger-and-billing",
            "One takes the words of the other.",
            &args,
        )
    };
    let related = relating("billing", "ledger", &["--term", "refund=billing"]);
    let note = place.noted(&related, 0, "Say which.");
    let answer = format!("{}=The ledger.", note["note"].as_str().unwrap());
    let (_, base) = related.split_once('@').unwrap();
    let turned = relating(
        "ledger",
        "billing",
        &["--amends", base, "--answers", &answer],
    );
    pages.accept(&turned);
    fold::narrating(place, "the-parts-of-the-shop", &[&turned, &moved]);

    let fold = Fold::new();
    for event in fold::log(place) {
        let at = format!("entry {}, {}", event.number, event.name);
        fold.fold(std::slice::from_ref(&event));
        assert_eq!(fold.judgment(event.number), (true, None), "{at}");
        support::held_to_every_page(&fold.tables, &at);
    }
    // The log comes to each part of a page.
    for table in PAGES {
        assert!(!fold.rows(table).is_empty(), "{table}");
    }
}

/// An event writes only the rows of the seven tables that it changes.
#[test]
fn an_event_writes_the_rows_that_it_changes() {
    // One version among others.
    let counted = |claims: usize| {
        let mut pages = Pages::new();
        let mut first = String::new();
        for at in 0..claims {
            let claim = pages.proposed(
                "invariant",
                &format!("part-{at}-holds"),
                &format!("The part {at} holds."),
                &[],
            );
            pages.place.noted(&claim, 0, "Say what it holds.");
            if at == 0 {
                first = claim;
            }
        }
        pages.taken();
        let notes = pages.read(
            "SELECT note FROM page_notes WHERE claim = 'part-0-holds'",
            &[],
        );
        let note = notes[0][0].as_str().unwrap();
        pages.proposed(
            "invariant",
            "part-0-holds",
            "The part 0 holds a day.",
            &[
                "--amends",
                first.split_once('@').unwrap().1,
                "--answers",
                &format!("{note}=A day."),
            ],
        );
        let version = pages.one();
        let written = on(&version, &PAGES);
        for statement in &written {
            assert!(
                statement
                    .binds
                    .contains(&SqlValue::Text("part-0-holds".to_owned())),
                "{statement:?}"
            );
        }
        written.len()
    };
    let five = counted(5);
    assert!(five > 0);
    assert_eq!(counted(50), five);

    // Events that change no page.
    let mut pages = Pages::new();
    let prices = pages.proposed(
        "decision",
        "prices-with-tax",
        "Prices are shown with their tax.",
        &[],
    );
    pages.taken();
    pages.accept(&prices);
    fold::committed(&pages.place, &[fold::of_another_tool()]);
    let key = pages.place.key("adas-second", 9);
    pages.place.json(&[
        "key",
        "add",
        "ada",
        &format!("{key}.pub"),
        "--key",
        &pages.ada,
    ]);
    let events = pages.taken();
    assert_eq!(events.len(), 3);
    for event in &events {
        let written = on(event, &PAGES);
        assert!(written.is_empty(), "{written:?}");
    }

    // A context's version with the same repositories.
    let mut pages = Pages::new();
    let billing = pages.context("billing", &["shop:src/billing/**"], None);
    for at in 0..40 {
        pages.proposed(
            "invariant",
            &format!("part-{at}-holds"),
            &format!("The part {at} holds."),
            &["--context", "billing"],
        );
    }
    let next = pages.context_proposed("billing", &["shop:src/bills/**"], Some(&billing));
    pages.taken();
    pages.accept(&next);
    let accept = pages.one();
    let written = on(&accept, &PAGES);
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(written[0].sql.contains("INTO levels "), "{written:?}");
    assert_eq!(
        written[0].binds[0],
        SqlValue::Text("shop/billing".to_owned())
    );
}
