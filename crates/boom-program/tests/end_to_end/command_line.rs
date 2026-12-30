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

/// A shell hands boom each correlation id of a command that boom gives as
/// the id is stored, and runs nothing else: the command of a batch, run
/// through `sh` with a function `boom` that gives back its arguments, holds
/// the id, and accepts the batch's two versions.
#[test]
fn a_shell_reads_the_command_of_a_correlation_id() {
    let _slot = super::slot();
    for id in [
        "Ada's refunds; round 2",
        "$(touch ran) `touch ran` \"x\" \\",
        "-starts-with-a-dash",
        "run-a",
    ] {
        let place = Place::new();
        let ada = place.made();
        // The settings name the key, so the command holds no `--key <key>`.
        place.settings_key(&ada);
        for (name, statement) in [
            ("money-has-currency", "Every amount names its currency."),
            ("prices-in-cents", "A price is kept in cents."),
        ] {
            place.json_under(
                id,
                &[
                    "propose",
                    "invariant",
                    name,
                    statement,
                    "--provenance",
                    "run-1",
                ],
            );
        }
        let answer = place.json(&["accept", "--waiting"]);
        let command = answer["command"].as_str().unwrap();
        let folder = place.empty_folder("shell");
        let script = format!("boom() {{ printf '%s\\0' \"$@\"; }}\n{command}");
        let output = Command::new("sh")
            .args(["-c", &script])
            .current_dir(&folder)
            .output()
            .expect("the shell runs");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0, "{command}");
        let given = String::from_utf8(output.stdout).unwrap();
        let args: Vec<&str> = given.trim_end_matches('\0').split('\0').collect();
        let accepted = place.json(&args);
        assert_eq!(
            accepted["accepted"].as_array().map(Vec::len),
            Some(2),
            "{command}: {accepted}"
        );
    }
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
