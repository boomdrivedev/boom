//! A narrative's images: read beside its body, kept as blobs of its
//! entry and named in its version (narratives; claim-versions;
//! ledger-events). Each test makes its images in code, in its scratch
//! folder.

use super::support;

use boom::claim::Proposal;
use boom::entry::{Blob, Event};
use serde_json::json;
use support::{Place, NARRATIVE};

/// claim-versions, "A version from before images": a narrative's version
/// as a boom before images wrote it, with no `images`, keeps its JSON and
/// its fingerprint once this boom builds its views again.
#[test]
fn a_version_from_before_images() {
    let place = Place::new();
    place.made();
    let body = boom::sha256_hex(NARRATIVE.as_bytes());
    // The content and the signed part as a boom before images wrote them.
    let content = format!(
        r#"{{"kind":"narrative","name":"boom-end-to-end","statement":"Boom, end to end","scenarios":[],"body":"{body}","base":null}}"#
    );
    let version = boom::sha256_hex(content.as_bytes())[..12].to_owned();
    let claim = format!(
        r#"{{"name":"boom-end-to-end","kind":"narrative","version":"{version}","base":null,"statement":"Boom, end to end","body":"{body}"}}"#
    );
    let signed = format!(
        r#"{{"format":"boom-entry/1","act":"proposed","at":1763424600,"rules":2,"actor":{{"agent":{{"provenance":"run-1"}}}},"claim":{claim}}}"#
    );
    place.commit_by_hand(&[Event::of(&signed, None, &[Blob::of(NARRATIVE.as_bytes())])]);
    // This boom reads the version and writes it back as it was written,
    // with the fingerprint that its entry names.
    let read: Proposal = serde_json::from_str(&claim).unwrap();
    assert!(read.images.is_empty());
    assert_eq!(serde_json::to_string(&read).unwrap(), claim);
    assert_eq!(read.fingerprint(None), version);
    place.tables_deleted();
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["signed"], json!(signed), "{entry}");
    assert_eq!(entry["counted"], true, "{entry}");
    let shown = place.show(&format!("boom-end-to-end@{version}"));
    assert_eq!(shown["version"], json!(version), "{shown}");
    assert_eq!(shown["images"], json!([]), "{shown}");
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}
