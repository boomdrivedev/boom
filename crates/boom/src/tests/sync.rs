//! boom numbers the entries in order: where the store syncs with the
//! drive's object, the object orders the entries, and the store's tables,
//! its tree among them, follow the object's order.

use std::time::Duration;

use livestore::{create_store, make_shutdown_deferred, InMemoryAdapter, StoreOptions};
use livestore_sync::testing::{
    ClientIdentity, EventFactory, MockSyncBackend, MockSyncBackendOptions,
};
use livestore_sync::{OnSyncError, SyncOptions};
use serde_json::Value;

use super::support::Place;

/// The events of `place`'s log, `(name, args)`, in order.
fn events_of(place: &Place) -> Vec<(String, Value)> {
    let conn = place.eventlog();
    let mut statement = conn
        .prepare("SELECT name, argsJson FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
        .map(|row| {
            let (name, args) = row.unwrap();
            (name, serde_json::from_str(&args).unwrap())
        })
        .collect()
}

/// The leaf of an event at its place
/// (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
fn leaf(number: i64, parent: i64, name: &str, writer: (&str, &str), args: &Value) -> String {
    boom::tree::leaf(&boom::tree::Placed {
        number: u64::try_from(number).unwrap(),
        parent: u64::try_from(parent).unwrap(),
        name,
        client: writer.0,
        session: writer.1,
        args,
    })
}

/// This host proposes a claim before it hears from the object, which
/// already holds another host's registration and proposal: the object
/// orders this host's proposal after them, and the store's tree and
/// judgments follow that order.
#[test]
fn the_object_orders_the_entries() {
    let other = Place::new();
    other.made();
    other.proposed("money-has-currency", "Every amount names its currency.");
    let held = events_of(&other);
    assert_eq!(held.len(), 2);
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(ordered_by_the_object(held));
}

async fn ordered_by_the_object(held: Vec<(String, Value)>) {
    let backend = MockSyncBackend::new(MockSyncBackendOptions::default());
    let adapter = InMemoryAdapter {
        client_id: "this-host".to_owned(),
        sync: Some(SyncOptions {
            backend: Some(backend.constructor()),
            on_sync_error: OnSyncError::Shutdown,
            ..SyncOptions::default()
        }),
        ..InMemoryAdapter::default()
    };
    let mut options =
        StoreOptions::new(boom::ledger::schema().build(), adapter.build(), "boom_d-1");
    options.shutdown_deferred = Some(make_shutdown_deferred());
    let store = create_store(options).await.unwrap();

    // This host's proposal, committed while the object is out of reach.
    let ours = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Invariant,
                "refund-within-payment",
                "A refund never exceeds the payment.",
                Vec::new(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let ours = boom::entry::Event::of(&ours.signed_part(), None, &[]);
    store
        .commit([ours.input(boom::checkers::own()).unwrap()])
        .unwrap();

    // The object holds the other host's events first.
    let mut factory = EventFactory::new(ClientIdentity::new("other-host"));
    let object: Vec<_> = held
        .iter()
        .map(|(name, args)| factory.next(name, args.clone()))
        .collect();
    backend.advance(object.clone()).await;
    backend.connect();
    let pushed = backend.take_pushed(1).await;
    assert_eq!(
        pushed[0].seq_num, 3,
        "the object orders this host's event third"
    );
    assert_eq!(pushed[0].client_id, "this-host");

    // The store's tables follow the object's order.
    let rows = |sql: &str| store.query_raw(sql, &[]).unwrap();
    let mut waited = Duration::ZERO;
    while rows("SELECT number FROM tree").len() < 3 {
        assert!(
            waited < Duration::from_secs(10),
            "the store did not take the object's order"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
        waited += Duration::from_millis(10);
    }
    let tree = rows("SELECT number, leaf FROM tree ORDER BY number");
    let leaves: Vec<String> = tree
        .iter()
        .map(|row| row["leaf"].as_str().unwrap().to_owned())
        .collect();
    let expected: Vec<String> = object
        .iter()
        .chain(&pushed)
        .map(|event| {
            leaf(
                event.seq_num,
                event.parent_seq_num,
                &event.name,
                (&event.client_id, &event.session_id),
                &event.args,
            )
        })
        .collect();
    assert_eq!(leaves, expected);
    // This host's proposal counts at its place after the registration.
    let judged = rows("SELECT seq, counted FROM judgments ORDER BY seq");
    let counted: Vec<(i64, bool)> = judged
        .iter()
        .map(|row| {
            (
                row["seq"].as_i64().unwrap(),
                row["counted"].as_i64().unwrap() == 1,
            )
        })
        .collect();
    assert_eq!(counted, [(1, true), (2, true), (3, true)]);
    store.shutdown(None).await;
}
