//! The hash tree that proves a store's log: the tree of Certificate
//! Transparency, RFC 9162, over the store's events in their order
//! (each-stores-log-is-proved-by-a-hash-tree).
//!
//! A leaf is the SHA-256 of the byte 0 and the leaf's data: the JSON
//! object, in the canonical form of RFC 8785, of `args`, the SHA-256 of
//! the event's arguments in that form, `client`, `name`, `number`,
//! `parent` and `session`
//! (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
//! The client id and the session id are the event's writer as LiveStore
//! records it, so each copy of a store, in Rust or in TypeScript,
//! computes the same leaf from the same event.
//! A node is the SHA-256 of the byte 1, its left and its right. The head
//! of a tree of no leaves is the SHA-256 of no bytes.
//!
//! The store keeps the tree's right edge: the root of each perfect
//! subtree that the leaves so far make, one for each level, so that each
//! new leaf takes one hash for each level and each head is read from the
//! edge alone.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// The head of a tree of no leaves: the SHA-256 of no bytes.
pub const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// An event as its leaf names it: its place, its name, its writer, the
/// client id and the session id, and its arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<'a> {
    /// Its number in the log, from 1.
    pub number: u64,
    /// The number of the event before it, 0 for the first.
    pub parent: u64,
    /// Its name, `v1.<Name>`.
    pub name: &'a str,
    /// The client id that LiveStore records with it.
    pub client: &'a str,
    /// The session id that LiveStore records with it.
    pub session: &'a str,
    /// Its arguments.
    pub args: &'a Value,
}

/// The JSON of `value` in the canonical form of RFC 8785.
fn canonical(value: &Value) -> Vec<u8> {
    serde_json_canonicalizer::to_vec(value).expect("JSON writes in its canonical form")
}

/// The leaf's data of `event`: the object of `args`, `client`, `name`,
/// `number`, `parent` and `session` in the canonical form of RFC 8785.
pub fn leaf_data(event: &Placed<'_>) -> Vec<u8> {
    canonical(&json!({
        "args": crate::sha256_hex(&canonical(event.args)),
        "client": event.client,
        "name": event.name,
        "number": event.number,
        "parent": event.parent,
        "session": event.session,
    }))
}

/// The leaf of `event`: the SHA-256 of the byte 0 and its leaf's data.
pub fn leaf(event: &Placed<'_>) -> String {
    let mut hash = Sha256::new();
    hash.update([0u8]);
    hash.update(leaf_data(event));
    crate::hex(&hash.finalize())
}

/// The node over `left` and `right`: the SHA-256 of the byte 1, the
/// bytes of `left` and those of `right`, each hash given in hexadecimal.
pub fn node(left: &str, right: &str) -> String {
    let mut hash = Sha256::new();
    hash.update([1u8]);
    hash.update(unhex(left));
    hash.update(unhex(right));
    crate::hex(&hash.finalize())
}

fn unhex(hash: &str) -> Vec<u8> {
    (0..hash.len() / 2)
        .filter_map(|at| u8::from_str_radix(hash.get(at * 2..at * 2 + 2)?, 16).ok())
        .collect()
}

/// A tree's right edge: the root of each perfect subtree of its leaves,
/// by its level, the subtree of `2^level` leaves.
pub type Edge = BTreeMap<u32, String>;

/// Adds `leaf` to the tree whose right edge is `edge`: each perfect
/// subtree of its level is joined with the one before it, as a binary
/// count carries. Gives the level of the subtree that the leaf ends, below
/// which the edge then holds none.
pub fn push(edge: &mut Edge, leaf: String) -> u32 {
    let mut carry = leaf;
    let mut level = 0;
    while let Some(left) = edge.remove(&level) {
        carry = node(&left, &carry);
        level += 1;
    }
    edge.insert(level, carry);
    level
}

/// The number of leaves of the tree whose right edge is `edge`.
pub fn leaves(edge: &Edge) -> u64 {
    edge.keys().map(|level| 1u64 << level).sum()
}

/// The head of the tree whose right edge is `edge`: each subtree from the
/// smallest, the rightmost, joined under the one on its left, as RFC
/// 9162 builds the tree of any number of leaves.
pub fn head(edge: &Edge) -> String {
    let mut roots = edge.values();
    let Some(first) = roots.next() else {
        return EMPTY.to_owned();
    };
    roots.fold(first.clone(), |right, left| node(left, &right))
}

/// The head of the tree over `leaves`, by RFC 9162's definition: the
/// tree over the first `k` leaves, `k` the largest power of 2 below their
/// number, and the tree over the rest.
pub fn root(leaves: &[String]) -> String {
    match leaves {
        [] => EMPTY.to_owned(),
        [one] => one.clone(),
        several => {
            let mut k = 1;
            while k * 2 < several.len() {
                k *= 2;
            }
            node(&root(&several[..k]), &root(&several[k..]))
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{leaf, leaf_data, Placed};

    /// The example of
    /// a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments:
    /// each copy of a store, the cloud's among them, computes this leaf
    /// from this event.
    #[test]
    fn the_claims_example_leaf() {
        let args = json!({"b": 2, "a": "x"});
        let event = Placed {
            number: 1,
            parent: 0,
            name: "v1.Example",
            client: "c1",
            session: "s1",
            args: &args,
        };
        assert_eq!(
            String::from_utf8(leaf_data(&event)).unwrap(),
            r#"{"args":"768ca668c0f84dd39bf269e25c9a3f0af4812e41026b6fead9a2666078ef16f6","client":"c1","name":"v1.Example","number":1,"parent":0,"session":"s1"}"#
        );
        assert_eq!(
            leaf(&event),
            "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
        );
    }
}
