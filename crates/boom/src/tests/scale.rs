//! The store's tables kept in step with the log: a command answers from
//! the tables and reads no event of the log, so it does not grow with the
//! log; and the tables always hold what a full replay of the log builds
//! (views-computed-from-the-ledger).

use super::support;

use boom::claim::{Kind, Proposal};
use boom::entry::{Act, Actor, Attach, Entry};
use boom::store::{self, Append, Store};
use support::{Numbers, Place};

const MONEY: &str = "Every amount names its currency.";

/// Appends `count` agents' proposals of first versions bound to the
/// repository `other`, through the library, in batches.
fn proposals_for_other(place: &Place, from: usize, count: usize) {
    let mut store = Store::open(&place.location()).unwrap();
    let mut made = from;
    while made < from + count {
        let batch = (from + count - made).min(1000);
        let signed: Vec<String> = (made..made + batch)
            .map(|at| {
                Entry {
                    at: 1_763_424_600,
                    rules: boom::judge::RULES,
                    read: None,
                    actor: Actor::Agent {
                        provenance: "a-large-log".to_owned(),
                    },
                    act: Act::Proposed {
                        claim: Box::new(Proposal::new(
                            Kind::Invariant,
                            &format!("other-claim-{at}"),
                            &format!("Other claim number {at} holds."),
                            Vec::new(),
                            None,
                            None,
                            None,
                        )),
                        imported: None,
                        attach: Some(Attach {
                            repositories: vec!["other".to_owned()],
                            contexts: Vec::new(),
                        }),
                        correlation: None,
                    },
                }
                .signed_part()
            })
            .collect();
        let appends: Vec<Append<'_>> = signed
            .iter()
            .map(|signed| Append {
                signed,
                signature: None,
                blobs: &[],
            })
            .collect();
        store.append_all(&appends).unwrap();
        made += batch;
    }
}

/// A store with ada, two claims standing for `shop`, and `other` more
/// entries proposing claims for `other`; gives ada's key.
fn store_of(other: usize) -> (Place, String) {
    let place = Place::new();
    let ada = place.made();
    for (name, statement) in [
        ("money-has-currency", MONEY),
        ("refunds-name-their-order", "Every refund names its order."),
    ] {
        let answer = place.json(&[
            "propose",
            "invariant",
            name,
            statement,
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ]);
        let version = answer["version"].as_str().unwrap().to_owned();
        place.accepted(name, &version, &ada);
    }
    proposals_for_other(&place, 0, other);
    // One command brings the views to the log's last entry.
    place.json(&["query", "--repository", "shop"]);
    (place, ada)
}

/// The events of the log one command reads, and its outcome.
fn reads(place: &Place, args: &[&str]) -> (u64, boom::cli::Outcome) {
    let before = store::entries_read();
    let outcome = place.run(args);
    (store::entries_read() - before, outcome)
}

/// Commits three entries to the store as another program does: an
/// agent's proposal of `by-hand-<from>` for `shop`, ada's accept of it
/// with no signature, which counts for nothing, and ada's signed accept
/// of it, which counts. Gives its version.
fn three_by_hand(place: &Place, from: usize, ada: &str) -> String {
    let name = format!("by-hand-{from}");
    let claim = Proposal::new(
        Kind::Invariant,
        &name,
        "A claim another program proposed.",
        Vec::new(),
        None,
        None,
        None,
    );
    let version = claim.version.clone();
    let proposal = Entry {
        at: 1_763_424_700,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: Some(Attach {
                repositories: vec!["shop".to_owned()],
                contexts: Vec::new(),
            }),
            correlation: None,
        },
    };
    place.append_by_hand(&proposal, None);
    let accept = support::accept_entry("ada", &name, &version);
    place.append_by_hand(&accept, None);
    place.append_by_hand(&accept, Some(std::path::Path::new(ada)));
    version
}

#[test]
fn a_command_does_not_grow_with_the_log() {
    let (small, small_ada) = store_of(10);
    // Above the 1,000 entries of one append. The test holds counts and no
    // time, so a command that reads one row more for each entry fails it.
    let (large, large_ada) = store_of(2_000);
    let log_size = |place: &Place| -> i64 {
        place
            .eventlog()
            .query_row("SELECT count(*) FROM eventlog", [], |row| row.get(0))
            .unwrap()
    };
    assert!(log_size(&large) > 2_000);

    let query = ["query", "--repository", "shop", "--json"];
    let (small_reads, small_answer) = reads(&small, &query);
    let (large_reads, large_answer) = reads(&large, &query);
    assert_eq!(large_answer.code, 0, "{large_answer:?}");
    assert_eq!(large_reads, 0, "a query reads no event of the log");
    assert_eq!(large_reads, small_reads);
    let claims = |outcome: &boom::cli::Outcome| {
        serde_json::from_str::<serde_json::Value>(&outcome.stdout).unwrap()["claims"].clone()
    };
    assert_eq!(claims(&large_answer), claims(&small_answer));

    let search = ["search", "refund", "--repository", "shop", "--json"];
    let (large_reads, outcome) = reads(&large, &search);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(large_reads, 0, "a search reads no event of the log");

    // Three entries that another program commits: the query counts them
    // as the log's checks judge them, and reads no event of the log.
    three_by_hand(&small, 0, &small_ada);
    let version = three_by_hand(&large, 0, &large_ada);
    let (small_reads, small_answer) = reads(&small, &query);
    let (large_reads, outcome) = reads(&large, &query);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(large_reads, small_reads);
    assert_eq!(large_reads, 0, "read {large_reads} events");
    let given = |outcome: &boom::cli::Outcome| -> Vec<(String, String)> {
        claims(outcome)
            .as_array()
            .unwrap()
            .iter()
            .map(|claim| {
                (
                    claim["name"].as_str().unwrap().to_owned(),
                    claim["version"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    };
    assert_eq!(given(&outcome), given(&small_answer));
    assert_eq!(given(&outcome).len(), 3, "{outcome:?}");
    let by_hand = claims(&outcome)
        .as_array()
        .unwrap()
        .iter()
        .find(|claim| claim["name"] == "by-hand-0")
        .cloned()
        .unwrap();
    assert_eq!(by_hand["version"], version.as_str());
    // The signed accept, the last entry, and not the unsigned one.
    let last = large.head()["number"].as_u64().unwrap();
    assert_eq!(by_hand["accepted"]["entry"], last, "{by_hand}");

    // A write reads no event of the log before it commits, and as many
    // rows, versions among them, as on a log of ten entries.
    let propose = [
        "propose",
        "invariant",
        "orders-are-paid-once",
        "An order is paid once.",
        "--repository",
        "shop",
        "--provenance",
        "run-2",
    ];
    let before = (store::versions_read(), store::rows_read());
    let (small_reads, _) = reads(&small, &propose);
    let small_versions = store::versions_read() - before.0;
    let small_rows = store::rows_read() - before.1;
    let before = (store::versions_read(), store::rows_read());
    let (large_reads, outcome) = reads(&large, &propose);
    let large_versions = store::versions_read() - before.0;
    let large_rows = store::rows_read() - before.1;
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(large_reads, small_reads);
    assert_eq!(large_reads, 0, "read {large_reads} events");
    assert_eq!(large_versions, small_versions);
    assert!(small_rows > 0);
    assert_eq!(large_rows, small_rows, "the rows a write reads");

    // The tables give what a full replay gives.
    let kept = large.run(&query);
    large.tables_deleted();
    let replayed = large.run(&query);
    assert_eq!(replayed.code, 0, "{replayed:?}");
    assert_eq!(kept.stdout.as_bytes(), replayed.stdout.as_bytes());

    // The acts on an origin: no event, and no row more on a large log.
    let origin = ["acts", "--origin", "elaboration:shop/refunds", "--json"];
    let mut rows = Vec::new();
    for (place, ada) in [(&small, &small_ada), (&large, &large_ada)] {
        let version = place.json(&[
            "propose",
            "invariant",
            "refunds-are-paid-once",
            "A refund is paid once.",
            "--origin",
            "elaboration:shop/refunds",
            "--provenance",
            "run-1",
        ])["version"]
            .as_str()
            .unwrap()
            .to_owned();
        place.accepted("refunds-are-paid-once", &version, ada);
        let before = store::rows_read();
        let (events, outcome) = reads(place, &origin);
        rows.push(store::rows_read() - before);
        assert_eq!(events, 0, "boom acts reads no event of the log");
        let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
        assert_eq!(answer["acts"][0]["act"], "accepted", "{answer}");
    }
    assert!(rows[0] > 0);
    assert_eq!(rows[0], rows[1], "the rows that boom acts reads");
}

/// The state the tables hold beside the state a replay of the whole log
/// builds, each as words, for one store.
fn views_and_replay(place: &Place) -> (String, String) {
    let events = place.opened().events().unwrap();
    let replayed = store::load_state(&boom::ledger::replay(&events).unwrap()).unwrap();
    let held = store::load_state(&place.sqlite()).unwrap();
    let words = |state: &boom::judge::State| {
        format!(
            "{:?}\n{:?}\n{:?}",
            state.first_owner, state.persons, state.claims
        )
    };
    (words(&held), words(&replayed))
}

#[test]
fn the_views_and_a_full_replay_agree() {
    let place = Place::new();
    let ada = place.made();
    let bea = place.registered(&ada, "bea", 2);
    let mut numbers = Numbers(20_261_120);
    // Each claim: its name, its standing version, its waiting ones.
    let mut claims: Vec<(String, Option<String>, Vec<String>)> = Vec::new();
    let repositories = ["shop", "ledger"];
    let query = |repository: &str| {
        let outcome = place.run(&["query", "--repository", repository, "--json"]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        outcome.stdout
    };
    for act in 0..200 {
        let key = if numbers.below(2) == 0 { &ada } else { &bea };
        match numbers.below(4) {
            // A first version, bound to one repository or the system.
            0 => {
                let name = format!("claim-{act}");
                let mut args = vec![
                    "propose",
                    "invariant",
                    &name,
                    "A claim the mix proposed.",
                    "--provenance",
                    "the-mix",
                ];
                let bound = numbers.below(3);
                if bound < 2 {
                    args.extend(["--repository", repositories[bound]]);
                } else {
                    args.push("--system");
                }
                let version = place.json(&args)["version"].as_str().unwrap().to_owned();
                claims.push((name, None, vec![version]));
            }
            // An amendment of a standing version.
            1 => {
                let standing: Vec<usize> = (0..claims.len())
                    .filter(|at| claims[*at].1.is_some())
                    .collect();
                if standing.is_empty() {
                    continue;
                }
                let at = standing[numbers.below(standing.len())];
                let (name, base, waiting) = &mut claims[at];
                let statement = format!("A claim the mix amended at {act}.");
                let version = place.amended(name, &statement, base.as_deref().unwrap());
                waiting.push(version);
            }
            // An accept, or a reject, of a waiting version.
            choice => {
                let waiting: Vec<usize> = (0..claims.len())
                    .filter(|at| !claims[*at].2.is_empty())
                    .collect();
                if waiting.is_empty() {
                    continue;
                }
                let at = waiting[numbers.below(waiting.len())];
                let (name, standing, versions) = &mut claims[at];
                let version = versions.remove(numbers.below(versions.len()));
                let target = format!("{name}@{version}");
                if choice == 2 {
                    let outcome = place.run(&["accept", &target, "--key", key]);
                    if outcome.code == 0 {
                        *standing = Some(version);
                    } else {
                        // Its base no longer stands: refused, as built.
                        assert_eq!(outcome.code, 2, "{outcome:?}");
                    }
                } else {
                    let outcome =
                        place.run(&["reject", &target, "--reason", "the mix", "--key", key]);
                    assert_eq!(outcome.code, 0, "{outcome:?}");
                }
            }
        }
        if act % 20 == 19 {
            let (held, replayed) = views_and_replay(&place);
            assert_eq!(held, replayed, "after act {act}");
            let kept: Vec<String> = repositories.iter().map(|name| query(name)).collect();
            place.tables_deleted();
            let rebuilt: Vec<String> = repositories.iter().map(|name| query(name)).collect();
            assert_eq!(kept, rebuilt, "after act {act}");
        }
    }
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], serde_json::json!([]));
}

/// A claim with `versions` versions, each amending the one before and
/// accepted by `key`, bound to `repository`.
fn amended_times(place: &Place, key: &str, name: &str, repository: &str, versions: usize) {
    let first = place.json(&[
        "propose",
        "invariant",
        name,
        "Version 0 of the claim.",
        "--repository",
        repository,
        "--provenance",
        "run-1",
    ]);
    let mut accepted = first["version"].as_str().unwrap().to_owned();
    place.accepted(name, &accepted, key);
    for at in 1..versions {
        let statement = format!("Version {at} of the claim.");
        accepted = place.amended(name, &statement, &accepted);
        place.accepted(name, &accepted, key);
    }
}

/// The versions of the views one command reads, and its outcome.
fn versions_read(place: &Place, args: &[&str]) -> (u64, boom::cli::Outcome) {
    let before = store::versions_read();
    let outcome = place.run(args);
    (store::versions_read() - before, outcome)
}

#[test]
fn a_command_reads_only_the_versions_it_needs() {
    let place = Place::new();
    let ada = place.made();
    amended_times(&place, &ada, "money-has-currency", "shop", 20);
    amended_times(&place, &ada, "refunds-name-their-order", "ledger", 20);
    // A query reads the accepted version of each claim, and no other.
    let (read, outcome) = versions_read(&place, &["query", "--repository", "shop", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(read, 2, "one accepted version of each of the two claims");
    let (read, outcome) = versions_read(&place, &["search", "claim", "--all", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(read, 2);
    // A write reads the versions of the claim it names, and none of the
    // other claim's, four times: to judge before it signs, in the write,
    // and in the materializer of the store's session and of its leader.
    let accepted = place.show("money-has-currency")["accepted"]
        .as_str()
        .unwrap()
        .to_owned();
    let (read, outcome) = versions_read(
        &place,
        &[
            "propose",
            "invariant",
            "money-has-currency",
            "Version 20 of the claim.",
            "--amends",
            &accepted,
            "--provenance",
            "run-2",
        ],
    );
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        read, 80,
        "the 20 versions of the claim it names, read four times"
    );
}
