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

/// narratives, "An image of another type", "An image larger than 1 MiB",
/// "A file that is not there", "A path that leaves the folder of the
/// body", "An image of another host" and "A kept image that the store
/// does not hold": one case for each kind of refusal, each answer's words
/// as its case holds them, and the log as it was.
#[test]
fn each_wrong_image_is_refused() {
    let place = Place::new();
    place.made();
    let folder = folder(
        &place,
        &[
            ("flow.gif", b"GIF89a\x01\x00\x01\x00\x00\x00\x00;"),
            ("shot.png", &png(1_048_577, 0)),
        ],
    );
    // A file outside the folder of the body, which `../parts.svg` names.
    std::fs::write(place.dir.path().join("parts.svg"), svg("the parts")).unwrap();
    let outside = path_arg(&place.dir.path().join("parts.svg"));
    let unheld = format!("blob:sha256-{}", sha(b"no image the store holds"));
    let cases: Vec<(&str, String, String)> = vec![
        (
            "a GIF",
            "flow.gif".to_owned(),
            "the image flow.gif is not SVG, PNG, JPEG or WebP: an image is SVG, PNG, JPEG or WebP, by its bytes".to_owned(),
        ),
        (
            "a PNG of 1 048 577 bytes",
            "shot.png".to_owned(),
            "the image shot.png is 1 048 577 bytes: an image is 1 MiB or less".to_owned(),
        ),
        (
            "a file that is not there",
            "parts.svg".to_owned(),
            "the image parts.svg is not there: the folder of the body holds no such file".to_owned(),
        ),
        (
            "a path that leaves the folder of the body",
            "../parts.svg".to_owned(),
            "the image ../parts.svg leaves the folder of the body: an image is a file beside the body, in its folder or a folder under it".to_owned(),
        ),
        (
            "an absolute path",
            outside.clone(),
            format!("the image {outside} is an absolute path: an image is a file beside the body"),
        ),
        (
            "an address of another host",
            "https://example.com/parts.svg".to_owned(),
            "the image https://example.com/parts.svg is an address of another host: an image is a file beside the body".to_owned(),
        ),
        (
            "a kept image that the store does not hold",
            unheld.clone(),
            format!("the image {unheld} is no blob that the store holds"),
        ),
    ];
    let body = folder.join("narrative.md");
    let body_arg = path_arg(&body);
    for (case, address, words) in cases {
        std::fs::write(&body, format!("# The parts\n\n![The parts]({address})\n")).unwrap();
        let before = place.log();
        let outcome = place.run(&propose_args(&body_arg, &[]));
        assert_eq!(outcome.code, 2, "{case}: {outcome:?}");
        assert_eq!(
            outcome.stderr,
            format!("boom: refused: {words}\n"),
            "{case}"
        );
        assert_eq!(place.log(), before, "{case}: appended");
    }
}

/// A generator of numbers from a seed, xorshift, so a body that fails is
/// made again from its seed.
struct Seeded(u64);

impl Seeded {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

/// The bytes of an image of the type `extension` that holds `name`, so
/// that two files of a body are never the same bytes.
fn image_of(extension: &str, name: &str) -> Vec<u8> {
    let mut bytes = match extension {
        "png" => b"\x89PNG\r\n\x1a\n".to_vec(),
        "jpg" => vec![0xFF, 0xD8, 0xFF, 0xE0],
        "webp" => b"RIFF\x20\0\0\0WEBPVP8 ".to_vec(),
        _ => return svg(name),
    };
    bytes.extend_from_slice(name.as_bytes());
    bytes
}

/// A body made from `seed`, with the files that it names: images of each
/// type, inline and by a reference definition, alone, in a sentence, in
/// a list and in a block quote.
fn body_of(seed: u64) -> (String, Vec<(String, Vec<u8>)>) {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut text = String::from("# The parts\n\n");
    let mut definitions = String::new();
    for at in 0..1 + seeded.below(5) {
        // A file named again, or a new one, in the folder or under it.
        let path = if !files.is_empty() && seeded.below(4) == 0 {
            files[seeded.below(files.len())].0.clone()
        } else {
            let extension = seeded.pick(&["png", "jpg", "webp", "svg"]);
            let folder = seeded.pick(&["", "images/", "images/deep/"]);
            let path = format!("{folder}part-{at}.{extension}");
            files.push((path.clone(), image_of(extension, &path)));
            path
        };
        let words = seeded.pick(&["The parts", "the *flow*", "a `step`", ""]);
        let image = match seeded.below(6) {
            0 => format!("![{words}]({path})"),
            1 => format!("![{words}]({path} \"The title\")"),
            2 => format!("![{words}](<{path}>)"),
            3 => {
                definitions.push_str(&format!("[ref-{at}]: {path}\n"));
                format!("![{words}][ref-{at}]")
            }
            4 => {
                definitions.push_str(&format!("[ref-{at}]: <{path}> \"The title\"\n"));
                format!("![ref-{at}][]")
            }
            _ => {
                definitions.push_str(&format!("[ref-{at}]:\n  {path}\n"));
                format!("![ref-{at}]")
            }
        };
        match seeded.below(4) {
            0 => text.push_str(&format!("{image}\n\n")),
            1 => text.push_str(&format!("See {image} here, and more.\n\n")),
            2 => text.push_str(&format!("- An item.\n- {image}\n  - {image} nested\n\n")),
            _ => text.push_str(&format!("> A quote.\n> {image}\n\n")),
        }
    }
    if !definitions.is_empty() {
        text.push_str(&definitions);
    }
    (text, files)
}

/// narratives, "A narrative's image is read beside its body": for each
/// body made from a seed, the kept body with each `blob:sha256-<hex>`
/// put back as its path is the file, byte for byte.
#[test]
fn the_kept_body_is_the_file_with_each_image_named() {
    let place = Place::new();
    place.made();
    for seed in 0..48u64 {
        let (text, files) = body_of(seed);
        let folder = place.dir.path().join(format!("body-{seed}"));
        for (path, bytes) in &files {
            let path = folder.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        let body = folder.join("narrative.md");
        std::fs::write(&body, &text).unwrap();
        let name = format!("body-{seed}");
        let answer = place.json(&[
            "propose",
            "narrative",
            &name,
            "Boom, end to end",
            "--body",
            &path_arg(&body),
            "--provenance",
            "run-1",
        ]);
        let shown = place.show(&format!("{name}@{}", answer["version"].as_str().unwrap()));
        let mut put_back = shown["body"].as_str().unwrap().to_owned();
        for (path, bytes) in &files {
            put_back = put_back.replace(&format!("blob:sha256-{}", sha(bytes)), path);
        }
        assert_eq!(put_back, text, "seed {seed}");
        assert!(!put_back.contains("blob:"), "seed {seed}");
        let named: Vec<String> = files.iter().map(|(_, bytes)| sha(bytes)).collect();
        let mut images: Vec<String> = serde_json::from_value(shown["images"].clone()).unwrap();
        images.sort();
        let mut expected = named.clone();
        expected.sort();
        assert_eq!(images, expected, "seed {seed}: {text}");
    }
}

/// Proposes `boom-end-to-end` with a body that names each PNG of `sizes`
/// beside it, `extra` given, asserting that boom refuses it, naming the
/// event's size and the limit, and each image with its size, and appends
/// nothing; giving its words.
fn too_large(place: &Place, sizes: &[usize], extra: &[&str]) -> String {
    let files: Vec<(String, Vec<u8>)> = sizes
        .iter()
        .enumerate()
        .map(|(at, size)| (format!("shot-{at}.png"), png(*size, at as u8 + 1)))
        .collect();
    let named: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let folder = folder(place, &named);
    let text: String = files
        .iter()
        .map(|(name, _)| format!("![A shot]({name})\n\n"))
        .collect();
    let body = folder.join("narrative.md");
    std::fs::write(&body, text).unwrap();
    let before = place.log();
    let body = path_arg(&body);
    // A person's proposal is signed, and names no provenance.
    let mut args = propose_args(&body, extra);
    if extra.contains(&"--key") {
        args.retain(|arg| *arg != "--provenance" && *arg != "run-1");
    }
    let outcome = place.run(&args);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .starts_with("boom: refused: the event of this entry is "),
        "{outcome:?}"
    );
    assert!(
        outcome
            .stderr
            .contains(" bytes, and one push of the sync takes 883 616 at most: its image"),
        "{outcome:?}"
    );
    for (name, bytes) in &files {
        let size = bytes.len().to_string();
        let size = format!("{} {}", &size[..size.len() - 3], &size[size.len() - 3..]);
        assert!(
            outcome.stderr.contains(&format!("{name} ({size} bytes)")),
            "{name}: {outcome:?}"
        );
    }
    assert_eq!(place.log(), before, "appended");
    outcome.stderr
}

/// ledger-events, "Three images that do not fit one event".
#[test]
fn three_images_that_do_not_fit_one_event() {
    let place = Place::new();
    place.made();
    let words = too_large(&place, &[400_000, 400_000, 400_000], &[]);
    assert!(
        words.contains(
            "its images are shot-0.png (400 000 bytes), shot-1.png (400 000 bytes) and shot-2.png (400 000 bytes)"
        ),
        "{words}"
    );
}

/// ledger-events, "An image of less than 1 MiB that does not fit".
#[test]
fn an_image_of_less_than_1_mib_that_does_not_fit() {
    let place = Place::new();
    place.made();
    let words = too_large(&place, &[700_000], &[]);
    assert!(
        words.ends_with("its image is shot-0.png (700 000 bytes)\n"),
        "{words}"
    );
}

/// ledger-events, "An image that fits".
#[test]
fn an_image_that_fits() {
    let place = Place::new();
    place.made();
    let shot = png(600_000, 1);
    let folder = folder(&place, &[("shot.png", &shot)]);
    let answer = proposed(&place, &folder, "![A shot](shot.png)\n", &[]);
    let carried = carried(&place, answer["entry"].as_u64().unwrap());
    assert!(carried.contains(&sha(&shot)), "{carried:?}");
}

/// ledger-events, "An event fits one push of the sync": a person's
/// proposal too large for the limit is refused before the key signs.
#[test]
fn a_persons_proposal_too_large_asks_the_key_for_nothing() {
    let place = Place::new();
    let ada = place.made();
    let signatures = place.keys.signatures();
    let told = place.keys.told();
    too_large(&place, &[700_000], &["--key", &ada]);
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.keys.told(), told);
}
