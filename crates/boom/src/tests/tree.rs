//! The hash tree that proves the store's log, whose leaf is the hash of
//! its event's place, name, writer and arguments
//! (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments):
//! each leaf computed here from the event with SHA-256 and RFC 8785
//! alone, and each head held to the tree of RFC 9162 built here by its
//! definition.

use super::support;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use support::Place;

/// Each event of the store's log, `(number, parent, name, arguments,
/// client id, session id)`, as its event log holds it.
fn events(place: &Place) -> Vec<(i64, i64, String, Value, String, String)> {
    let conn = place.eventlog();
    let mut statement = conn
        .prepare(
            "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
             FROM eventlog ORDER BY seqNumGlobal",
        )
        .unwrap();
    statement
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                serde_json::from_str::<Value>(&row.get::<_, String>(3)?).unwrap(),
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The leaf of an event, built from the leaf's definition alone: the
/// SHA-256 of the byte 0 and the JSON object, in the form of RFC 8785, of
/// `args`, the SHA-256 of the arguments in that form, `client`, `name`,
/// `number`, `parent` and `session`.
fn leaf(number: i64, parent: i64, name: &str, args: &Value, writer: (&str, &str)) -> String {
    let args = hex(&Sha256::digest(
        serde_json_canonicalizer::to_vec(args).unwrap(),
    ));
    let data = serde_json_canonicalizer::to_vec(&json!({
        "args": args,
        "client": writer.0,
        "name": name,
        "number": number,
        "parent": parent,
        "session": writer.1,
    }))
    .unwrap();
    let mut hash = Sha256::new();
    hash.update([0u8]);
    hash.update(data);
    hex(&hash.finalize())
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).unwrap())
        .collect()
}

/// The head of the tree over `leaves`, by RFC 9162's definition: the
/// SHA-256 of no bytes for no leaf, a leaf for one, and for more the
/// node of the byte 1 over the tree of the first `k` leaves, `k` the
/// largest power of 2 below their number, and the tree of the rest.
fn mth(leaves: &[String]) -> String {
    match leaves.len() {
        0 => hex(&Sha256::digest(b"")),
        1 => leaves[0].clone(),
        n => {
            let mut k = 1;
            while k * 2 < n {
                k *= 2;
            }
            let mut hash = Sha256::new();
            hash.update([1u8]);
            hash.update(unhex(&mth(&leaves[..k])));
            hash.update(unhex(&mth(&leaves[k..])));
            hex(&hash.finalize())
        }
    }
}

/// Each leaf is the one computed from its event, and a changed argument
/// changes the leaf.
#[test]
fn a_leaf_computed_from_its_event() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &ada);
    let log = place.log();
    let events = events(&place);
    assert_eq!(events.len(), log.len());
    for ((number, parent, name, args, client, session), entry) in events.iter().zip(&log) {
        let writer = (client.as_str(), session.as_str());
        assert_eq!(entry["number"], *number);
        assert_eq!(*parent, number - 1);
        let computed = leaf(*number, *parent, name, args, writer);
        assert_eq!(entry["leaf"], computed.as_str(), "{number}");
        // An argument changed, and nothing else: its leaf changes.
        let mut changed = args.clone();
        changed["signature"] = json!("another signature");
        assert_ne!(leaf(*number, *parent, name, &changed, writer), computed);
    }
}

/// The tree head that boom gives: the heads of logs of 1 to 64 events,
/// each held to the tree built here by RFC 9162's definition, as one
/// property of every length.
#[test]
fn each_head_is_the_tree_of_rfc_9162() {
    let place = Place::new();
    place.made();
    let proposals: Vec<boom::entry::Event> = (1..64)
        .map(|at| {
            let entry = boom::entry::Entry {
                at: 1_763_424_600,
                rules: boom::judge::RULES,
                read: None,
                actor: boom::entry::Actor::Agent {
                    provenance: "run-1".to_owned(),
                },
                act: boom::entry::Act::Proposed {
                    claim: Box::new(boom::claim::Proposal::new(
                        boom::claim::Kind::Invariant,
                        &format!("claim-{at}"),
                        &format!("Claim {at} holds."),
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
            boom::entry::Event::of(&entry.signed_part(), None, &[])
        })
        .collect();
    place.commit_by_hand(&proposals);
    let events = events(&place);
    assert_eq!(events.len(), 64);
    let leaves: Vec<String> = events
        .iter()
        .map(|(number, parent, name, args, client, session)| {
            leaf(*number, *parent, name, args, (client, session))
        })
        .collect();
    let heads: Vec<(i64, String, String)> = {
        let conn = place.sqlite();
        let mut statement = conn
            .prepare("SELECT number, leaf, head FROM tree ORDER BY number")
            .unwrap();
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(heads.len(), 64);
    for (at, (number, kept_leaf, head)) in heads.iter().enumerate() {
        assert_eq!(*number, at as i64 + 1);
        assert_eq!(kept_leaf, &leaves[at], "the leaf of {number}");
        assert_eq!(head, &mth(&leaves[..=at]), "the head at {number}");
    }
    let verified = place.json(&["verify"]);
    assert_eq!(verified["head"]["hash"], mth(&leaves).as_str());
}
