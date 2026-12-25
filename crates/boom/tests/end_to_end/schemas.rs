//! The schemas task, check-schemas.sh, on a git repository: it fails a
//! schema file of boom's own, whatever its folder, and a JSON file that
//! does not parse, naming each.

use std::path::Path;
use std::process::{Command, Output};

use super::published;

/// An event's file of the pinned set.
fn published_event() -> String {
    std::fs::read_to_string(published::store().join("v1/Proposed.schema.json")).unwrap()
}

/// What the check says of a git repository that tracks `files`.
fn checked(files: &[(&str, &str)]) -> Output {
    let _slot = super::slot();
    let folder = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = folder.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .args(args)
            .current_dir(folder.path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    Command::new("sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../check-schemas.sh"))
        .current_dir(folder.path())
        .output()
        .unwrap()
}

/// The check fails a tree that tracks `text` at `path` beside a JSON file
/// that is no schema, naming `path` and not the other.
#[track_caller]
fn assert_fails_naming(path: &str, text: &str) {
    let ran = checked(&[("package.json", "{}\n"), (path, text)]);
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(path), "{stderr}");
    assert!(!stderr.contains("package.json"), "{stderr}");
}

#[test]
fn a_tree_with_no_schema_file_of_its_own() {
    let ran = checked(&[
        ("package.json", "{}\n"),
        // The key names an event's file at its root alone.
        (
            "examples/nested.json",
            r#"{"event": {"x-permission": "a"}}"#,
        ),
        ("examples/list.json", "[]\n"),
    ]);
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
}

#[test]
fn a_schema_folder_of_booms_own() {
    assert_fails_naming("schema/v1/Proposed.schema.json", &published_event());
}

#[test]
fn a_schema_file_in_a_folder_of_another_name() {
    assert_fails_naming("docs/events/Proposed.json", &published_event());
}

#[test]
fn a_json_file_that_does_not_parse() {
    assert_fails_naming("examples/broken.json", "{\"events\": [\n");
}

#[test]
fn an_empty_json_file() {
    assert_fails_naming("examples/empty.json", "");
}
