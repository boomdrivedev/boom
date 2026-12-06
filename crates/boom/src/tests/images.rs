//! A narrative's images: read beside its body, kept as blobs of its
//! entry and named in its version (narratives; claim-versions;
//! ledger-events). Each test makes its images in code, in its scratch
//! folder.

use super::support;

use std::path::{Path, PathBuf};

use boom::claim::Proposal;
use boom::entry::{Blob, Event};
use serde_json::{json, Value};
use support::{path_arg, Place, NARRATIVE};

/// The bytes of a PNG of `size` bytes, its signature and then `fill`.
pub fn png(size: usize, fill: u8) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.resize(size, fill);
    bytes
}

/// The bytes of an SVG that draws `words`.
pub fn svg(words: &str) -> Vec<u8> {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg"><text>{words}</text></svg>"#).into_bytes()
}

/// The SHA-256 of `bytes`, as a version names an image.
fn sha(bytes: &[u8]) -> String {
    boom::sha256_hex(bytes)
}

/// The folder `narrative/` of the place, holding `files`, each a path in
/// it and its bytes, giving its path.
fn folder(place: &Place, files: &[(&str, &[u8])]) -> PathBuf {
    let folder = place.dir.path().join("narrative");
    for (name, bytes) in files {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    folder
}

/// The arguments of an agent's proposal of the narrative
/// `boom-end-to-end` with the body in `body`, and `extra`.
fn propose_args<'a>(body: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "propose",
        "narrative",
        "boom-end-to-end",
        "Boom, end to end",
        "--body",
        body,
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    args
}

/// An agent's proposal of the narrative `boom-end-to-end` whose body is
/// `text`, in `narrative.md` of `folder`, with `extra`, giving its answer.
fn proposed(place: &Place, folder: &Path, text: &str, extra: &[&str]) -> Value {
    let body = folder.join("narrative.md");
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(&body, text).unwrap();
    let body = path_arg(&body);
    place.json(&propose_args(&body, extra))
}

/// The kept body of `boom-end-to-end@<version>`.
fn kept_body(place: &Place, version: &Value) -> String {
    let shown = place.show(&format!("boom-end-to-end@{}", version.as_str().unwrap()));
    shown["body"].as_str().unwrap().to_owned()
}

/// The fingerprints of the blobs that the event of the entry numbered
/// `seq` carries.
fn carried(place: &Place, seq: u64) -> Vec<String> {
    let args: String = place
        .eventlog()
        .query_row(
            "SELECT argsJson FROM eventlog WHERE seqNumGlobal = ?1",
            [seq],
            |row| row.get(0),
        )
        .unwrap();
    let args: Value = serde_json::from_str(&args).unwrap();
    args["blobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|blob| blob["fingerprint"].as_str().unwrap().to_owned())
        .collect()
}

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

/// narratives, "An image beside the body".
#[test]
fn an_image_beside_the_body() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let folder = folder(&place, &[("parts.svg", &parts)]);
    let text = "# The parts\n\n![The parts](parts.svg)\n";
    let answer = proposed(&place, &folder, text, &[]);
    assert_eq!(
        kept_body(&place, &answer["version"]),
        format!("# The parts\n\n![The parts](blob:sha256-{})\n", sha(&parts))
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("narrative.md")).unwrap(),
        text
    );
}

/// narratives, "An image in a folder under the body's".
#[test]
fn an_image_in_a_folder_under_the_bodys() {
    let place = Place::new();
    place.made();
    let flow = png(2_000, 7);
    let folder = folder(&place, &[("images/flow.png", &flow)]);
    let answer = proposed(&place, &folder, "![The flow](images/flow.png)\n", &[]);
    assert_eq!(
        kept_body(&place, &answer["version"]),
        format!("![The flow](blob:sha256-{})\n", sha(&flow))
    );
}

/// narratives, "One image named two times".
#[test]
fn one_image_named_two_times() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let folder = folder(&place, &[("parts.svg", &parts)]);
    let answer = proposed(
        &place,
        &folder,
        "![The parts](parts.svg)\n\nAgain, ![the parts](parts.svg).\n",
        &[],
    );
    let blob = format!("blob:sha256-{}", sha(&parts));
    assert_eq!(
        kept_body(&place, &answer["version"]),
        format!("![The parts]({blob})\n\nAgain, ![the parts]({blob}).\n")
    );
    assert_eq!(answer["images"], json!([sha(&parts)]));
}

/// narratives, "A kept image named again".
#[test]
fn a_kept_image_named_again() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let first = folder(&place, &[("parts.svg", &parts)]);
    let v1 = proposed(&place, &first, "![The parts](parts.svg)\n", &[]);
    let again = place.dir.path().join("again");
    let v1_version = v1["version"].as_str().unwrap().to_owned();
    let v2 = proposed(
        &place,
        &again,
        &format!("# Again\n\n![The parts](blob:sha256-{})\n", sha(&parts)),
        &["--amends", &v1_version],
    );
    assert_eq!(v2["images"], json!([sha(&parts)]));
    assert_eq!(
        place.show(&format!(
            "boom-end-to-end@{}",
            v2["version"].as_str().unwrap()
        ))["images"],
        json!([sha(&parts)])
    );
}

/// narratives, "The images of a version".
#[test]
fn the_images_of_a_version() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let flow = png(2_000, 7);
    let folder = folder(&place, &[("parts.svg", &parts), ("flow.png", &flow)]);
    let answer = proposed(
        &place,
        &folder,
        "![The parts](parts.svg)\n\n![The flow][flow]\n\n[flow]: flow.png\n",
        &[],
    );
    let shown = place.json(&[
        "show",
        &format!("boom-end-to-end@{}", answer["version"].as_str().unwrap()),
    ]);
    assert_eq!(shown["images"], json!([sha(&parts), sha(&flow)]));
}

/// narratives, "Each image carried by its event".
#[test]
fn each_image_carried_by_its_event() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let folder = folder(&place, &[("parts.svg", &parts)]);
    let answer = proposed(&place, &folder, "![The parts](parts.svg)\n", &[]);
    let body = kept_body(&place, &answer["version"]);
    assert_eq!(
        carried(&place, answer["entry"].as_u64().unwrap()),
        vec![sha(body.as_bytes()), sha(&parts)]
    );
}

/// narratives, "An image that two versions name".
#[test]
fn an_image_that_two_versions_name() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let folder = folder(&place, &[("parts.svg", &parts)]);
    let v1 = proposed(&place, &folder, "![The parts](parts.svg)\n", &[]);
    let v1_version = v1["version"].as_str().unwrap().to_owned();
    let v2 = proposed(
        &place,
        &folder,
        "# The parts\n\n![The parts](parts.svg)\n",
        &["--amends", &v1_version],
    );
    let body = kept_body(&place, &v2["version"]);
    assert_eq!(
        carried(&place, v2["entry"].as_u64().unwrap()),
        vec![sha(body.as_bytes())]
    );
    assert_eq!(v2["images"], json!([sha(&parts)]));
}

/// narratives, "A decision's body with an image".
#[test]
fn a_decisions_body_with_an_image() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let folder = folder(&place, &[("parts.svg", &parts)]);
    let text = format!("{}\n![The parts](parts.svg)\n", support::DECISION);
    let body = folder.join("decision.md");
    std::fs::write(&body, &text).unwrap();
    let answer = place.json(&[
        "propose",
        "decision",
        "parts-are-drawn",
        "The parts are drawn.",
        "--body",
        &path_arg(&body),
        "--provenance",
        "run-1",
    ]);
    assert_eq!(answer["images"], json!([]));
    let shown = place.show(&format!(
        "parts-are-drawn@{}",
        answer["version"].as_str().unwrap()
    ));
    assert_eq!(shown["body"], json!(text));
    assert_eq!(
        carried(&place, answer["entry"].as_u64().unwrap()),
        vec![sha(text.as_bytes())]
    );
}

/// claim-versions, "Another image".
#[test]
fn another_image() {
    let place = Place::new();
    place.made();
    let parts = svg("the parts");
    let flow = svg("the flow");
    let folder = folder(&place, &[("parts.svg", &parts), ("flow.svg", &flow)]);
    let v1 = proposed(&place, &folder, "![The parts](parts.svg)\n", &[]);
    let v1_version = v1["version"].as_str().unwrap().to_owned();
    let v2 = proposed(
        &place,
        &folder,
        "![The parts](flow.svg)\n",
        &["--amends", &v1_version],
    );
    assert_ne!(v1["version"], v2["version"]);
    assert_eq!(v2["images"], json!([sha(&flow)]));
}
