//! The binary's main path: with no terminal, it acts, writes its answer
//! on standard output and exits with its code. The other tests of the
//! command line run in the crate, in src/tests/command_line.rs.

use super::support;

use std::process::Command;

use support::Place;

/// The binary's main path: with no terminal, it acts and writes its
/// answer and its exit code.
#[test]
fn no_terminal() {
    let _slot = super::slot();
    let place = Place::new();
    place.made();
    let store = place.store_arg();
    let mut args = PROPOSAL.to_vec();
    args.extend(["--store", &store, "--json"]);
    let output = Command::new(env!("CARGO_BIN_EXE_boom"))
        .args(&args)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["status"], "proposed", "{answer}");
    assert_eq!(place.acts(), ["registered", "proposed"]);
}

/// `boom --version` of a copy of the built binary: the version that
/// `boom.version` beside it holds, then the tree and the build, and those
/// two alone where the file is absent or holds no version
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[test]
fn the_version_that_its_installer_wrote() {
    let _slot = super::slot();
    let package = tempfile::tempdir().unwrap();
    let copy = package.path().join("boom");
    std::fs::copy(env!("CARGO_BIN_EXE_boom"), &copy).unwrap();
    let built = format!(
        "tree {}, built by {}\n",
        env!("BOOM_TREE"),
        env!("BOOM_BUILD")
    );
    let says = |line: String| {
        let output = Command::new(&copy).arg("--version").output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), line);
    };
    says(format!("boom {built}"));
    let file = package.path().join(boom::version::FILE);
    std::fs::write(&file, "0.48.1\n").unwrap();
    says(format!("boom 0.48.1, {built}"));
    std::fs::write(&file, "dev\n").unwrap();
    says(format!("boom {built}"));
}

const PROPOSAL: [&str; 6] = [
    "propose",
    "invariant",
    "money-has-currency",
    "Every amount names its currency.",
    "--provenance",
    "run-1",
];
