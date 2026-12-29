//! The context map as the materializer writes it, in rows for a reader
//! that runs no judge: each repository with its counts, each accepted
//! context one time, each accepted relationship with its direction, the
//! claims and the terms of each, and the narratives that cross each. The
//! logs are made by commands and folded onto tables in memory, and each
//! test reads the rows with SQL alone, as a page does
//! (a-stores-materializers-write-what-a-view-reads).

use boom::ledger::{self, Logged};
use serde_json::{json, Value};

use super::support::{self, Place, SHOP_REMOTE};

/// The tables of the map, in the store's order.
const TABLES: [&str; 6] = [
    "map_repositories",
    "map_contexts",
    "map_relationships",
    "map_claims",
    "map_terms",
    "map_narratives",
];

const CONFORMS: &str = "checkout-conforms-to-catalog";
const ORDERS: &str = "catalog-reads-the-orders";
const WHY: &str = "The team of one takes the words of the other as they are.";

/// The flags of a relationship where `downstream` conforms to `upstream`.
fn conforms<'a>(upstream: &'a str, downstream: &'a str) -> Vec<&'a str> {
    vec![
        "--pattern",
        "conformist",
        "--upstream",
        upstream,
        "--downstream",
        downstream,
    ]
}

/// The flags of a shared kernel of the two equals `one` and `other`.
fn kernel<'a>(one: &'a str, other: &'a str) -> Vec<&'a str> {
    vec![
        "--pattern",
        "shared_kernel",
        "--between",
        one,
        "--between",
        other,
    ]
}

/// The version of `<name>@<version>`.
fn version(target: &str) -> &str {
    target.split_once('@').unwrap().1
}

/// A store that ada owns, whose log is folded onto tables in memory.
struct Shop {
    place: Place,
    ada: String,
}

impl Shop {
    /// A store with ada alone.
    fn new() -> Shop {
        let place = Place::new();
        let ada = place.made();
        Shop { place, ada }
    }

    /// A store with the contexts `names` of `shop` accepted.
    fn with(names: &[&str]) -> Shop {
        let shop = Shop::new();
        for name in names {
            shop.context(name);
        }
        shop
    }

    /// An agent's proposal of `kind` `name`, giving its `<name>@<version>`.
    fn proposed(&self, kind: &str, name: &str, words: &str, extra: &[&str]) -> String {
        let body = self.place.decision_body();
        let mut args = vec!["propose", kind, name, words];
        if kind == "decision" {
            args.extend(["--body", &body]);
        }
        args.extend(extra);
        args.extend(["--provenance", "run-1"]);
        let answer = self.place.json(&args);
        format!("{name}@{}", answer["version"].as_str().unwrap())
    }

    /// Accepts `targets`, each `<name>@<version>`, in one act of ada's.
    fn accept(&self, targets: &[&str]) {
        let mut args = vec!["accept"];
        args.extend(targets);
        args.extend(["--key", &self.ada]);
        self.place.json(&args);
    }

    /// The proposal of [`Shop::proposed`], which ada accepts.
    fn accepted(&self, kind: &str, name: &str, words: &str, extra: &[&str]) -> String {
        let target = self.proposed(kind, name, words, extra);
        self.accept(&[&target]);
        target
    }

    /// The context `name` of `shop`, `src/<name>/**`, accepted.
    fn context(&self, name: &str) -> String {
        let glob = format!("shop:src/{name}/**");
        self.accepted("context", name, "It owns its part.", &["--path", &glob])
    }

    /// An accepted invariant with `extra`, whose statement is its name.
    fn invariant(&self, name: &str, extra: &[&str]) -> String {
        self.accepted("invariant", name, &format!("It says {name}."), extra)
    }

    /// The accepted next version of `target`, a claim of `kind`.
    fn amended(&self, kind: &str, target: &str, words: &str, extra: &[&str]) -> String {
        let (name, base) = target.split_once('@').unwrap();
        let mut all = vec!["--amends", base];
        all.extend(extra);
        self.accepted(kind, name, words, &all)
    }

    /// The accepted relationship `name` with `flags` and `extra`.
    fn relates(&self, name: &str, flags: &[&str], extra: &[&str]) -> String {
        self.accepted("relationship", name, WHY, &[flags, extra].concat())
    }

    /// An agent's proposal of the narrative `name` titled `title`.
    fn told(&self, name: &str, title: &str, extra: &[&str]) -> String {
        let answer = self.place.narrative(name, title, support::NARRATIVE, extra);
        format!("{name}@{}", answer["version"].as_str().unwrap())
    }

    /// The narrative `name`, titled by its name, that includes each of
    /// `includes`, which ada accepts.
    fn narrates(&self, name: &str, includes: &[&str]) -> String {
        let mut extra = Vec::new();
        for include in includes {
            extra.extend(["--includes", *include]);
        }
        let target = self.told(name, name, &extra);
        self.accept(&[&target]);
        target
    }

    /// The accepted version of the claim `name`.
    fn standing(&self, name: &str) -> String {
        self.place
            .sqlite()
            .query_row(
                "SELECT standing FROM claims WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// The store's log.
    fn log(&self) -> Vec<Logged> {
        self.place.opened().events().unwrap()
    }

    /// The tables that the whole log makes, in memory.
    fn tables(&self) -> boom::db::Sqlite {
        ledger::replay(&self.log()).unwrap()
    }

    /// The rows of `table`.
    fn rows(&self, table: &str) -> Vec<Value> {
        ledger::rows_of(&self.tables(), table).unwrap()
    }

    /// The rows that `sql` reads, each the list of its values.
    fn read(&self, sql: &str) -> Vec<Value> {
        use boom::db::Db as _;
        self.tables()
            .rows(sql, &[])
            .unwrap()
            .into_iter()
            .map(|row| Value::Array(row.0))
            .collect()
    }

    /// The invariants, the decisions, the assumptions and the terms that
    /// `table` counts for the row of `name`, whose key is `key`.
    fn counts(&self, table: &str, key: &str, name: &str) -> Value {
        let rows = self.read(&format!(
            "SELECT invariants, decisions, assumptions, terms FROM {table} WHERE {key} = '{name}'"
        ));
        assert_eq!(rows.len(), 1, "{table} {name}: {rows:?}");
        rows[0].clone()
    }

    /// Folds the log onto tables in memory, and after each event holds the
    /// rows of the map to the judge's own map. Gives the tables.
    fn held_after_each_event(&self) -> boom::db::Sqlite {
        let tables = ledger::in_memory().unwrap();
        for event in self.log() {
            let writes = ledger::materialize(&event, &tables).unwrap();
            boom::db::run(&tables, &writes).unwrap();
            support::held_to_the_map(&tables, &format!("entry {}, {}", event.number, event.name));
        }
        tables
    }

    /// The narratives that cross `name`, each with the kind of what it
    /// crosses.
    fn crossing(&self, name: &str) -> Vec<Value> {
        self.read(&format!(
            "SELECT narrative, kind FROM map_narratives WHERE crossed = '{name}' \
             ORDER BY narrative"
        ))
    }
}

/// Whether `sql` writes a table of the map.
fn writes_the_map(sql: &str) -> bool {
    TABLES.iter().any(|table| {
        [
            "INSERT INTO",
            "INSERT OR REPLACE INTO",
            "UPDATE",
            "DELETE FROM",
        ]
        .iter()
        .any(|write| sql.starts_with(&format!("{write} {table} ")))
    })
}

/// Folds `log` onto tables in memory, giving for each event its
/// statements, each with the number of rows that it wrote.
fn folded(log: &[Logged]) -> Vec<Vec<(String, usize)>> {
    let tables = ledger::in_memory().unwrap();
    log.iter()
        .map(|event| {
            ledger::materialize(event, &tables)
                .unwrap()
                .iter()
                .map(|statement| {
                    let binds = statement.binds.iter().map(boom::db::to_sql);
                    let written = tables
                        .execute(&statement.sql, rusqlite::params_from_iter(binds))
                        .unwrap();
                    (statement.sql.clone(), written)
                })
                .collect()
        })
        .collect()
}

#[test]
fn each_accepted_context_one_time() {
    let shop = Shop::new();
    // A context of two repositories.
    let first = shop.accepted(
        "context",
        "catalog",
        "What the shop sells.",
        &[
            "--path",
            "shop:src/catalog/**",
            "--path",
            "shop:src/prices/**",
            "--path",
            "till:src/catalog/**",
        ],
    );
    let of_two = json!([
        "catalog",
        version(&first),
        "What the shop sells.",
        r#"["shop","till"]"#,
        0,
        0,
        0,
        0
    ]);
    assert_eq!(shop.rows("map_contexts"), std::slice::from_ref(&of_two));
    // A context that waits.
    shop.proposed(
        "context",
        "shipping",
        "How an order reaches the person.",
        &["--path", "shop:src/shipping/**"],
    );
    assert_eq!(shop.rows("map_contexts"), [of_two]);
    // A next version of a context.
    let next = shop.amended(
        "context",
        &first,
        "What the shop sells, and at what price.",
        &["--path", "shop:src/catalog/**"],
    );
    let of_one = json!([
        "catalog",
        version(&next),
        "What the shop sells, and at what price.",
        r#"["shop"]"#,
        0,
        0,
        0,
        0
    ]);
    assert_eq!(shop.rows("map_contexts"), std::slice::from_ref(&of_one));
    // A context with no relationship.
    let alone = shop.context("core-utils");
    assert_eq!(
        shop.rows("map_contexts"),
        [
            of_one,
            json!([
                "core-utils",
                version(&alone),
                "It owns its part.",
                r#"["shop"]"#,
                0,
                0,
                0,
                0
            ])
        ]
    );
    assert_eq!(shop.rows("map_relationships"), Vec::<Value>::new());
}

#[test]
fn each_repository_with_its_counts() {
    // A store with repositories and no context.
    let shop = Shop::new();
    shop.place.repo_added(&shop.ada, "shop", SHOP_REMOTE);
    shop.place
        .repo_added(&shop.ada, "till", "git@github.com:example/till.git");
    shop.invariant("each-sale-has-a-price", &["--repository", "shop"]);
    shop.invariant("each-price-has-tax", &["--repository", "shop"]);
    shop.accepted(
        "decision",
        "prices-in-cents",
        "Prices are in cents.",
        &["--repository", "shop"],
    );
    let two = [json!(["shop", 2, 1, 0, 0]), json!(["till", 0, 0, 0, 0])];
    assert_eq!(shop.rows("map_repositories"), two);
    assert_eq!(shop.rows("map_contexts"), Vec::<Value>::new());

    // A repository that only a version names.
    let waits = shop.proposed(
        "invariant",
        "each-entry-balances",
        "Each entry balances.",
        &["--repository", "books"],
    );
    let books = |invariants: u64| json!(["books", invariants, 0, 0, 0]);
    assert_eq!(
        shop.rows("map_repositories"),
        [books(0), two[0].clone(), two[1].clone()]
    );
    shop.accept(&[&waits]);
    assert_eq!(shop.rows("map_repositories")[0], books(1));

    // A claim that leaves a repository.
    let both = shop.accepted(
        "decision",
        "receipts-are-printed",
        "Receipts are printed.",
        &["--repository", "shop", "--repository", "till"],
    );
    let counts = |name: &str| shop.counts("map_repositories", "repository", name);
    assert_eq!(counts("shop"), json!([2, 2, 0, 0]));
    assert_eq!(counts("till"), json!([0, 1, 0, 0]));
    shop.amended(
        "decision",
        &both,
        "The till prints each receipt.",
        &["--repository", "till"],
    );
    assert_eq!(counts("shop"), json!([2, 1, 0, 0]));
    assert_eq!(counts("till"), json!([0, 1, 0, 0]));

    // A claim of a context.
    shop.context("catalog");
    let before = shop.rows("map_repositories");
    shop.invariant("each-thing-has-a-name", &["--context", "catalog"]);
    assert_eq!(shop.rows("map_repositories"), before);
}

#[test]
fn each_accepted_relationship_with_its_direction() {
    let shop = Shop::with(&["catalog", "checkout", "core-utils"]);
    for name in ["price", "order-placed"] {
        shop.accepted("term", name, "A word.", &["--repository", "shop"]);
    }
    // The columns that say how two contexts relate.
    let relating = |name: &str| {
        shop.read(&format!(
            "SELECT first_context, second_context, equals, first_roles, second_roles \
             FROM map_relationships WHERE relationship = '{name}'"
        ))
    };

    // An upstream and a downstream context.
    let served = shop.relates(
        CONFORMS,
        &[
            "--pattern",
            "open_host_service",
            "--upstream",
            "catalog",
            "--upstream-role",
            "published_language",
            "--downstream",
            "checkout",
            "--downstream-role",
            "conformist",
        ],
        &["--term", "price=catalog"],
    );
    let line = "catalog -> checkout: open host service; catalog offers a published language; \
                checkout conforms; price crosses, catalog defines it";
    assert_eq!(
        shop.rows("map_relationships"),
        [json!([
            CONFORMS,
            version(&served),
            WHY,
            "open_host_service",
            "open host service",
            line,
            "catalog",
            "checkout",
            0,
            r#"["open_host_service","published_language"]"#,
            r#"["conformist"]"#
        ])]
    );
    let shown = shop.place.run(&["show", CONFORMS]);
    assert!(shown.stdout.contains(line), "{shown:?}");

    // Two equals.
    let shares = "checkout-shares-core-utils";
    shop.relates(shares, &kernel("core-utils", "checkout"), &[]);
    assert_eq!(
        relating(shares),
        [json!(["checkout", "core-utils", 1, "[]", "[]"])]
    );

    // Two relationships of the same two contexts.
    let orders = shop.relates(
        ORDERS,
        &conforms("checkout", "catalog"),
        &["--term", "order-placed=checkout"],
    );
    let of_orders = json!(["checkout", "catalog", 0, "[]", r#"["conformist"]"#]);
    assert_eq!(relating(ORDERS), std::slice::from_ref(&of_orders));
    assert_eq!(relating(CONFORMS)[0][0], "catalog");

    // A relationship that waits, and a next version that waits.
    let before = shop.rows("map_relationships");
    assert_eq!(before.len(), 3);
    shop.proposed(
        "relationship",
        "core-utils-reads-catalog",
        WHY,
        &conforms("catalog", "core-utils"),
    );
    let turned = [
        &conforms("catalog", "checkout")[..],
        &["--term", "order-placed=checkout"],
        &["--amends", version(&orders)],
    ]
    .concat();
    let next = shop.proposed("relationship", ORDERS, WHY, &turned);
    assert_eq!(shop.rows("map_relationships"), before);

    // An amendment that turns the sides.
    shop.accept(&[&next]);
    assert_eq!(
        relating(ORDERS),
        [json!(["catalog", "checkout", 0, "[]", r#"["conformist"]"#])]
    );
    assert_eq!(
        shop.read(&format!(
            "SELECT version FROM map_relationships WHERE relationship = '{ORDERS}'"
        )),
        [json!([version(&next)])]
    );
}

#[test]
fn the_neighbours_of_a_context() {
    let shop = Shop::with(&["catalog", "checkout", "core-utils", "shipping"]);
    shop.relates(CONFORMS, &conforms("catalog", "checkout"), &[]);
    shop.relates(
        "shipping-reads-checkout",
        &[
            "--pattern",
            "customer_supplier",
            "--upstream",
            "checkout",
            "--downstream",
            "shipping",
        ],
        &[],
    );
    shop.relates(
        "checkout-shares-core-utils",
        &kernel("checkout", "core-utils"),
        &[],
    );
    // Each neighbour of `context`, how it stands to it, and the pattern.
    let neighbours = |context: &str| {
        shop.read(&format!(
            "SELECT CASE WHEN first_context = '{context}' THEN second_context \
             ELSE first_context END AS neighbour, \
             CASE WHEN equals = 1 THEN 'equal' WHEN second_context = '{context}' \
             THEN 'serves it' ELSE 'relies on it' END AS stands, words \
             FROM map_relationships \
             WHERE first_context = '{context}' OR second_context = '{context}' \
             ORDER BY neighbour"
        ))
    };
    assert_eq!(
        neighbours("checkout"),
        [
            json!(["catalog", "serves it", "conformist"]),
            json!(["core-utils", "equal", "shared kernel"]),
            json!(["shipping", "relies on it", "customer and supplier"]),
        ]
    );
    assert_eq!(
        neighbours("catalog"),
        [json!(["checkout", "relies on it", "conformist"])]
    );
}

#[test]
fn the_counts_of_a_context() {
    let shop = Shop::new();
    shop.accepted(
        "context",
        "catalog",
        "What the shop sells.",
        &[
            "--path",
            "shop:src/catalog/**",
            "--path",
            "till:src/catalog/**",
        ],
    );
    shop.context("checkout");
    let counts = |name: &str| shop.counts("map_contexts", "context", name);
    let moves = shop.invariant("each-thing-has-a-name", &["--context", "catalog"]);
    shop.invariant("each-thing-has-a-price", &["--context", "catalog"]);
    shop.accepted(
        "decision",
        "prices-in-cents",
        "Prices are in cents.",
        &["--context", "catalog"],
    );
    shop.accepted(
        "assumption",
        "a-shop-has-one-till",
        "A shop has one till.",
        &["--context", "checkout"],
    );
    shop.proposed(
        "invariant",
        "each-thing-has-a-picture",
        "Each thing has a picture.",
        &["--context", "catalog"],
    );
    assert_eq!(counts("catalog"), json!([2, 1, 0, 0]));
    assert_eq!(counts("checkout"), json!([0, 0, 1, 0]));

    // A term of a repository of the context counts for the repository alone.
    shop.accepted(
        "term",
        "price",
        "What a thing costs.",
        &["--repository", "shop"],
    );
    assert_eq!(counts("catalog"), json!([2, 1, 0, 0]));

    // A claim that moves to another context.
    shop.amended(
        "invariant",
        &moves,
        "Each thing in a basket has a name.",
        &["--context", "checkout"],
    );
    assert_eq!(counts("catalog"), json!([1, 1, 0, 0]));
    assert_eq!(counts("checkout"), json!([1, 0, 1, 0]));

    // A claim that a version of a claim of the whole system supersedes.
    shop.accepted(
        "decision",
        "money-in-cents",
        "Money is in cents.",
        &["--system"],
    );
    let answer = shop.place.json(&[
        "supersede",
        "prices-in-cents",
        "money-in-cents",
        "--reason",
        "a duplicate",
        "--provenance",
        "run-1",
    ]);
    shop.accept(&[&format!(
        "money-in-cents@{}",
        answer["version"].as_str().unwrap()
    )]);
    assert_eq!(counts("catalog"), json!([1, 0, 0, 0]));

    // A claim of the repository.
    let before = shop.rows("map_contexts");
    shop.invariant("each-sale-has-a-price", &["--repository", "shop"]);
    assert_eq!(shop.rows("map_contexts"), before);
}

#[test]
fn an_accepted_term_of_a_context() {
    let shop = Shop::with(&["catalog", "checkout"]);
    let counts = |name: &str| shop.counts("map_contexts", "context", name);
    let waits = shop.proposed(
        "term",
        "price",
        "What a thing costs.",
        &["--context", "catalog"],
    );
    assert_eq!(counts("catalog"), json!([0, 0, 0, 0]));
    let repositories = shop.rows("map_repositories");
    shop.accept(&[&waits]);
    assert_eq!(counts("catalog"), json!([0, 0, 0, 1]));
    assert_eq!(counts("checkout"), json!([0, 0, 0, 0]));
    assert_eq!(shop.rows("map_repositories"), repositories);

    // The same word in the other context is a term of its own.
    shop.accepted(
        "term",
        "price",
        "What a person pays.",
        &["--context", "checkout"],
    );
    assert_eq!(counts("catalog"), json!([0, 0, 0, 1]));
    assert_eq!(counts("checkout"), json!([0, 0, 0, 1]));
    shop.held_after_each_event();
}

#[test]
fn a_term_that_moves_from_a_repository_to_a_context() {
    let shop = Shop::with(&["catalog", "checkout"]);
    let of_context = |name: &str| shop.counts("map_contexts", "context", name);
    let of_shop = || shop.counts("map_repositories", "repository", "shop");
    let wide = shop.accepted(
        "term",
        "price",
        "What a thing costs.",
        &["--repository", "shop"],
    );
    assert_eq!(of_shop(), json!([0, 0, 0, 1]));
    assert_eq!(of_context("catalog"), json!([0, 0, 0, 0]));

    // The move changes no count until a person accepts it.
    let moves = shop.proposed(
        "term",
        "price",
        "What a thing of the catalog costs.",
        &["--amends", version(&wide), "--context", "catalog"],
    );
    assert_eq!(of_shop(), json!([0, 0, 0, 1]));
    assert_eq!(of_context("catalog"), json!([0, 0, 0, 0]));
    shop.accept(&[&moves]);
    assert_eq!(of_shop(), json!([0, 0, 0, 0]));
    assert_eq!(of_context("catalog"), json!([0, 0, 0, 1]));
    assert_eq!(of_context("checkout"), json!([0, 0, 0, 0]));

    // A narrative that includes the moved term crosses its context.
    shop.narrates("the-prices", &[&moves]);
    assert_eq!(shop.crossing("catalog"), [json!(["the-prices", "context"])]);
    shop.held_after_each_event();
}

#[test]
fn the_terms_that_cross_a_relationship() {
    let shop = Shop::with(&["catalog", "checkout"]);
    let price = shop.accepted(
        "term",
        "price",
        "What a thing costs.",
        &["--repository", "shop"],
    );
    let placed = shop.accepted(
        "term",
        "order-placed",
        "A person bought what an order names.",
        &["--repository", "shop"],
    );
    let flags = conforms("catalog", "checkout");
    let first = shop.relates(
        CONFORMS,
        &flags,
        &["--term", "price=catalog", "--term", "order-placed=checkout"],
    );
    assert_eq!(
        shop.rows("map_terms"),
        [
            json!([
                CONFORMS,
                0,
                "price",
                version(&price),
                "What a thing costs.",
                "catalog"
            ]),
            json!([
                CONFORMS,
                1,
                "order-placed",
                version(&placed),
                "A person bought what an order names.",
                "checkout"
            ]),
        ]
    );
    // An amendment with no term.
    shop.amended("relationship", &first, WHY, &flags);
    assert_eq!(shop.rows("map_terms"), Vec::<Value>::new());
}

#[test]
fn the_claims_behind_a_relationship() {
    const PRICES: &str = "prices-name-their-currency";
    const KEPT: &str = "orders-keep-their-price";
    let shop = Shop::with(&["catalog", "checkout"]);
    let prices = shop.invariant(PRICES, &["--context", "catalog"]);
    let kept = shop.accepted(
        "decision",
        KEPT,
        "An order keeps its price.",
        &["--context", "checkout"],
    );
    shop.narrates("the-prices", &[PRICES]);
    // A claim that binds both contexts, which the relationship does not
    // name.
    shop.invariant(
        "each-price-has-tax",
        &["--context", "catalog", "--context", "checkout"],
    );
    let flags = conforms("catalog", "checkout");
    let first = shop.relates(CONFORMS, &flags, &["--source", PRICES, "--source", KEPT]);
    let behind = |position: u64, in_narrative: u64| match position {
        0 => json!([
            CONFORMS,
            0,
            PRICES,
            version(&prices),
            "invariant",
            format!("It says {PRICES}."),
            in_narrative
        ]),
        _ => json!([
            CONFORMS,
            1,
            KEPT,
            version(&kept),
            "decision",
            "An order keeps its price.",
            in_narrative
        ]),
    };
    assert_eq!(shop.rows("map_claims"), [behind(0, 1), behind(1, 0)]);
    // A narrative accepted later.
    shop.narrates("the-orders", &[KEPT]);
    assert_eq!(shop.rows("map_claims"), [behind(0, 1), behind(1, 1)]);
    // An amendment with another source.
    shop.amended(
        "relationship",
        &first,
        "The checkout takes each price as it is.",
        &[&flags[..], &["--source", PRICES]].concat(),
    );
    assert_eq!(shop.rows("map_claims"), [behind(0, 1)]);
}

#[test]
fn the_narratives_that_cross_a_context() {
    let shop = Shop::with(&["catalog", "checkout"]);
    let moves = shop.invariant("each-thing-has-a-name", &["--context", "catalog"]);
    shop.invariant("each-thing-has-a-price", &["--context", "catalog"]);
    shop.relates(CONFORMS, &conforms("catalog", "checkout"), &[]);
    // Each way that a narrative crosses a context.
    let bound = shop.told("a-binds-it", "a-binds-it", &["--context", "catalog"]);
    shop.accept(&[&bound]);
    shop.narrates("b-includes-it", &["catalog"]);
    shop.narrates("c-includes-a-relationship", &[CONFORMS]);
    shop.narrates("d-includes-a-claim", &["each-thing-has-a-name"]);
    let of = |names: &[&str]| -> Vec<Value> {
        names.iter().map(|name| json!([name, "context"])).collect()
    };
    assert_eq!(
        shop.crossing("catalog"),
        of(&[
            "a-binds-it",
            "b-includes-it",
            "c-includes-a-relationship",
            "d-includes-a-claim"
        ])
    );
    assert_eq!(
        shop.crossing("checkout"),
        of(&["c-includes-a-relationship"])
    );
    assert_eq!(
        shop.read(
            "SELECT version, title FROM map_narratives \
             WHERE crossed = 'catalog' AND narrative = 'a-binds-it'"
        ),
        [json!([version(&bound), "a-binds-it"])]
    );

    // A narrative that crosses a context two ways.
    let twice = shop.told(
        "e-crosses-it-twice",
        "Two ways",
        &[
            "--context",
            "catalog",
            "--includes",
            "each-thing-has-a-name",
            "--includes",
            "each-thing-has-a-price",
        ],
    );
    shop.accept(&[&twice]);
    assert_eq!(
        shop.read("SELECT crossed FROM map_narratives WHERE narrative = 'e-crosses-it-twice'"),
        [json!(["catalog"])]
    );

    // An included claim that moves to another context.
    shop.amended(
        "invariant",
        &moves,
        "Each thing in a basket has a name.",
        &["--context", "checkout"],
    );
    assert_eq!(
        shop.crossing("catalog"),
        of(&[
            "a-binds-it",
            "b-includes-it",
            "c-includes-a-relationship",
            "e-crosses-it-twice"
        ])
    );
    assert_eq!(
        shop.crossing("checkout"),
        of(&[
            "c-includes-a-relationship",
            "d-includes-a-claim",
            "e-crosses-it-twice"
        ])
    );

    // A narrative that waits.
    let before = shop.rows("map_narratives");
    shop.told("f-waits", "It waits", &["--includes", "catalog"]);
    assert_eq!(shop.rows("map_narratives"), before);
}

#[test]
fn the_narratives_that_cross_a_relationship() {
    let shop = Shop::with(&["catalog", "checkout"]);
    shop.invariant("each-thing-has-a-price", &["--system"]);
    shop.relates(
        CONFORMS,
        &conforms("catalog", "checkout"),
        &["--source", "each-thing-has-a-price"],
    );
    let first = shop.narrates("a-includes-it", &[CONFORMS]);
    shop.narrates("b-includes-a-source", &["each-thing-has-a-price"]);
    shop.narrates("c-includes-its-contexts", &["catalog", "checkout"]);
    assert_eq!(
        shop.crossing(CONFORMS),
        [
            json!(["a-includes-it", "relationship"]),
            json!(["b-includes-a-source", "relationship"]),
        ]
    );
    // A next version of a narrative.
    let next = shop.told(
        "a-includes-it",
        "Another title",
        &["--amends", version(&first), "--includes", "catalog"],
    );
    shop.accept(&[&next]);
    assert_eq!(
        shop.crossing(CONFORMS),
        [json!(["b-includes-a-source", "relationship"])]
    );
    assert_eq!(
        shop.read("SELECT crossed, title FROM map_narratives WHERE narrative = 'a-includes-it'"),
        [json!(["catalog", "Another title"])]
    );
}

#[test]
fn the_rows_are_the_map_after_each_event() {
    let shop = Shop::new();
    shop.place.repo_added(&shop.ada, "shop", SHOP_REMOTE);
    // A context accepted after a claim and two narratives that name it.
    let catalog = shop.proposed(
        "context",
        "catalog",
        "What the shop sells.",
        &["--path", "shop:src/catalog/**"],
    );
    let named = shop.invariant("each-thing-has-a-name", &["--context", "catalog"]);
    shop.narrates("the-names", &["each-thing-has-a-name"]);
    let bound = shop.told("the-catalog", "The catalog", &["--context", "catalog"]);
    shop.accept(&[&bound]);
    shop.accept(&[&catalog]);
    shop.context("checkout");

    // One word with a term in each of two repositories, one of them behind
    // a relationship and the other in a narrative.
    let price = shop.accepted(
        "term",
        "price",
        "What a thing costs.",
        &["--repository", "shop"],
    );
    let other = shop.accepted(
        "term",
        "price",
        "What a book costs.",
        &["--repository", "books"],
    );
    let story = shop.narrates("the-books", &[&other]);
    let cents = shop.accepted(
        "decision",
        "prices-in-cents",
        "Prices are in cents.",
        &["--context", "catalog", "--repository", "shop"],
    );
    let flags = conforms("catalog", "checkout");
    let relates = shop.relates(
        CONFORMS,
        &flags,
        &[
            "--source",
            "prices-in-cents",
            "--source",
            &price,
            "--term",
            "price=catalog",
        ],
    );

    // One act that accepts a narrative, a relationship and its contexts.
    for name in ["shipping", "billing"] {
        let glob = format!("till:src/{name}/**");
        shop.proposed("context", name, "It owns its part.", &["--path", &glob]);
    }
    shop.proposed(
        "relationship",
        "billing-and-shipping",
        WHY,
        &[
            &kernel("shipping", "billing")[..],
            &["--source", "each-thing-has-a-name"],
        ]
        .concat(),
    );
    shop.narrates(
        "the-delivery",
        &["shipping", "billing", "billing-and-shipping"],
    );

    // A source and an included claim that move to another context.
    shop.amended(
        "invariant",
        &named,
        "Each thing in a basket has a name.",
        &["--context", "checkout"],
    );
    let cents = shop.amended(
        "decision",
        &cents,
        "Each price is in cents.",
        &["--context", "checkout", "--repository", "till"],
    );
    // Next versions of a context, a relationship and a narrative.
    shop.amended(
        "context",
        &catalog,
        "What the shop sells, and at what price.",
        &["--path", "shop:src/catalog/**", "--path", "till:src/**"],
    );
    shop.amended(
        "relationship",
        &relates,
        WHY,
        &[
            &conforms("checkout", "catalog")[..],
            &["--source", "each-thing-has-a-name"],
        ]
        .concat(),
    );
    let next = shop.told(
        "the-books",
        "The books and the prices",
        &[
            "--amends",
            version(&story),
            "--includes",
            &price,
            "--includes",
            &cents,
            "--includes",
            CONFORMS,
        ],
    );
    shop.accept(&[&next]);
    // A claim taken out of force, a reject and a withdrawal.
    shop.accepted(
        "decision",
        "money-in-cents",
        "Money is in cents.",
        &["--system"],
    );
    let answer = shop.place.json(&[
        "supersede",
        "prices-in-cents",
        "money-in-cents",
        "--reason",
        "a duplicate",
        "--provenance",
        "run-1",
    ]);
    shop.accept(&[&format!(
        "money-in-cents@{}",
        answer["version"].as_str().unwrap()
    )]);
    for ends in ["reject", "withdraw"] {
        let waits = shop.proposed(
            "invariant",
            &format!("a-claim-to-{ends}"),
            "Each thing has a picture.",
            &["--context", "catalog"],
        );
        let by = match ends {
            "reject" => ["--key", &shop.ada],
            _ => ["--provenance", "run-1"],
        };
        let args = [ends, &waits, "--reason", "Said elsewhere."];
        shop.place.json(&[&args[..], &by].concat());
    }

    let tables = shop.held_after_each_event();
    for table in ["map_repositories", "map_contexts", "map_relationships"] {
        assert!(
            !ledger::rows_of(&tables, table).unwrap().is_empty(),
            "{table}"
        );
    }
    assert_eq!(
        shop.crossing(CONFORMS),
        [
            json!(["the-books", "relationship"]),
            json!(["the-names", "relationship"])
        ]
    );
}

#[test]
fn an_event_that_changes_no_part_of_the_map() {
    let shop = Shop::with(&["catalog", "checkout"]);
    let story = shop.narrates("the-catalog", &["catalog"]);
    let writes = |from: usize| -> Vec<String> {
        folded(&shop.log())
            .into_iter()
            .skip(from)
            .flatten()
            .map(|(sql, _)| sql)
            .collect()
    };
    let before = shop.log().len();
    assert!(writes(0).iter().any(|sql| writes_the_map(sql)));
    shop.proposed(
        "context",
        "shipping",
        "How an order reaches the person.",
        &["--path", "shop:src/shipping/**"],
    );
    shop.invariant("a-store-keeps-one-log", &["--system"]);
    shop.proposed(
        "invariant",
        "each-sale-has-a-price",
        "Each sale has a price.",
        &["--repository", "shop"],
    );
    shop.place.noted(&story, 1, "Say what a catalog is.");
    let flags = conforms("catalog", "checkout");
    let rejected = shop.proposed("relationship", CONFORMS, WHY, &flags);
    shop.place.json(&[
        "reject",
        &rejected,
        "--reason",
        "They do not.",
        "--key",
        &shop.ada,
    ]);
    let withdrawn = shop.proposed("relationship", ORDERS, WHY, &flags);
    shop.place.json(&[
        "withdraw",
        &withdrawn,
        "--reason",
        "Said elsewhere.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(shop.log().len(), before + 9);
    let after = writes(before);
    assert!(!after.is_empty());
    for sql in &after {
        assert!(!sql.contains("map_"), "{sql}");
    }

    // A store with no context.
    let shop = Shop::new();
    shop.invariant("a-store-keeps-one-log", &["--system"]);
    shop.narrates("the-log", &["a-store-keeps-one-log"]);
    for table in TABLES {
        assert_eq!(shop.rows(table), Vec::<Value>::new(), "{table}");
    }
}

#[test]
fn one_context_among_others() {
    // The rows of the map's tables that the accept of an invariant of one
    // context writes, where the store holds `contexts` of them, each with
    // an invariant and a narrative of its own, and a line to the next.
    let written = |contexts: usize| -> usize {
        let names: Vec<String> = (0..contexts).map(|at| format!("context-{at}")).collect();
        let shop = Shop::with(&names.iter().map(String::as_str).collect::<Vec<_>>());
        for name in &names {
            let claim = format!("{name}-has-an-owner");
            shop.invariant(&claim, &["--context", name]);
            shop.narrates(&format!("the-story-of-{name}"), &[&claim]);
        }
        for pair in names.windows(2) {
            shop.relates(
                &format!("{}-reads-{}", pair[1], pair[0]),
                &conforms(&pair[0], &pair[1]),
                &[],
            );
        }
        // The next version of a claim that a narrative includes.
        let base = shop.standing("context-0-has-an-owner");
        shop.amended(
            "invariant",
            &format!("context-0-has-an-owner@{base}"),
            "It has one owner.",
            &["--context", "context-0"],
        );
        // The first version of another.
        shop.invariant("context-0-has-a-door", &["--context", "context-0"]);
        let folded = folded(&shop.log());
        let accepts = [folded.len() - 3, folded.len() - 1];
        accepts
            .into_iter()
            .flat_map(|at| &folded[at])
            .filter(|(sql, _)| writes_the_map(sql))
            .map(|(_, rows)| rows)
            .sum()
    };
    let of_two = written(2);
    assert!(of_two > 0);
    assert_eq!(written(20), of_two);
}

#[test]
fn the_same_claims_in_another_order() {
    // The claims of the map, each its kind, its name and its flags, in an
    // order in which each names only claims before it.
    let conforming = conforms("catalog", "checkout");
    let sharing = kernel("checkout", "shipping");
    let claims: Vec<(&str, &str, Vec<&str>)> = vec![
        ("context", "catalog", vec!["--path", "shop:src/catalog/**"]),
        (
            "context",
            "checkout",
            vec!["--path", "shop:src/checkout/**", "--path", "till:src/**"],
        ),
        (
            "context",
            "shipping",
            vec!["--path", "shop:src/shipping/**"],
        ),
        ("term", "price", vec!["--repository", "shop"]),
        ("term", "order-placed", vec!["--repository", "till"]),
        (
            "invariant",
            "each-thing-has-a-name",
            vec!["--context", "catalog"],
        ),
        (
            "invariant",
            "each-order-has-a-price",
            vec!["--context", "checkout"],
        ),
        (
            "decision",
            "prices-in-cents",
            vec!["--repository", "books", "--repository", "shop"],
        ),
        (
            "relationship",
            CONFORMS,
            [
                &conforming[..],
                &["--source", "each-order-has-a-price"],
                &["--source", "each-thing-has-a-name"],
                &["--term", "price=catalog"],
                &["--term", "order-placed=checkout"],
            ]
            .concat(),
        ),
        ("relationship", "checkout-and-shipping", sharing),
        (
            "narrative",
            "the-shop",
            vec!["--includes", CONFORMS, "--includes", "shipping"],
        ),
        (
            "narrative",
            "the-names",
            vec!["--includes", "each-thing-has-a-name"],
        ),
    ];
    let proposed = |shop: &Shop, at: usize| -> String {
        let (kind, name, flags) = &claims[at];
        match *kind {
            "narrative" => shop.told(name, name, flags),
            kind => shop.proposed(kind, name, &format!("It says {name}."), flags),
        }
    };
    // One store accepts each claim right after its proposal.
    let one = Shop::new();
    for at in 0..claims.len() {
        let target = proposed(&one, at);
        one.accept(&[&target]);
    }
    // The other proposes each kind in the other order, and accepts the
    // claims before the contexts that they bind.
    let other = Shop::new();
    let mut targets = vec![String::new(); claims.len()];
    for kind in [
        "context",
        "decision",
        "invariant",
        "term",
        "relationship",
        "narrative",
    ] {
        for at in (0..claims.len()).rev() {
            if claims[at].0 == kind {
                targets[at] = proposed(&other, at);
            }
        }
    }
    for at in [6, 7, 5, 4, 3] {
        other.accept(&[&targets[at]]);
    }
    other.accept(&[&targets[9], &targets[2], &targets[1]]);
    for at in [0, 8, 11, 10] {
        other.accept(&[&targets[at]]);
    }
    for table in TABLES {
        let rows = one.rows(table);
        assert!(!rows.is_empty(), "{table}");
        assert_eq!(rows, other.rows(table), "{table}");
    }
}
