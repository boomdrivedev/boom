//! `boom hook` through the built binary: two hooks that race for one
//! session's record as two processes, and the plugin's hooks as Claude
//! Code runs them, by `sh -c`, with the boom the tree builds first on
//! PATH. The other tests of the hooks run in the crate boom, in
//! src/tests/hooks.rs. The plugin's own scripts,
//! plugins/claude-code/tests/, run its commands with a `boom` of their own
//! and build nothing, so an edit of a crate runs none of them.

use super::support;

use super::hooks_store;

use std::path::{Path, PathBuf};
use std::process::Output;

use hooks_store::{edit, head, reason, sluice, started, FORGE, ONE_READ, ONE_READ_BODY, RUNS};
use serde_json::{json, Value};
use support::{path_arg, Place};

#[test]
fn two_edits_in_parallel() {
    let _slot = super::slot();
    use std::io::Write;
    use std::process::{Command, Stdio};
    let place = Place::new();
    let (_, folder) = sluice(&place);
    // Each round is a new session, so its two hooks race for one new
    // context; the built boom runs as two processes at one time.
    for round in 0..8 {
        let session = format!("p-{round}");
        let children: Vec<_> = [FORGE, RUNS]
            .into_iter()
            .map(|file| {
                let mut child = Command::new(env!("CARGO_BIN_EXE_boom"))
                    .args(["hook", "pre-tool-use", "--store", &place.store_arg()])
                    .env("XDG_STATE_HOME", place.dir.path().join("state"))
                    .env("HOME", place.dir.path().join("home"))
                    .env_remove("BOOM_REPOSITORY")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap();
                let event = edit(&session, &folder, file, "x").to_string();
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(event.as_bytes())
                    .unwrap();
                child
            })
            .collect();
        let outputs: Vec<_> = children
            .into_iter()
            .map(|child| child.wait_with_output().unwrap())
            .collect();
        for output in &outputs {
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
        }
        let stops: Vec<Value> = outputs
            .iter()
            .filter(|output| !output.stdout.is_empty())
            .map(|output| serde_json::from_slice(&output.stdout).unwrap())
            .collect();
        assert_eq!(stops.len(), 1, "{outputs:?}");
        assert!(reason(&stops[0]).contains(ONE_READ));
    }
}

/// The command of the plugin's one command hook of `event`, read from its
/// hooks.json.
fn plugin_command(event: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let hooks: Value = serde_json::from_slice(
        &std::fs::read(root.join("plugins/claude-code/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    let groups = hooks["hooks"][event].as_array().unwrap();
    assert_eq!(groups.len(), 1, "{hooks}");
    let commands = groups[0]["hooks"].as_array().unwrap();
    assert_eq!(commands.len(), 1, "{hooks}");
    assert_eq!(commands[0]["type"], "command");
    commands[0]["command"].as_str().unwrap().to_owned()
}

/// Runs the plugin's hook of `event` by `sh -c` in `folder`, with the
/// boom the tree builds first on PATH, the place's store at the default
/// path of its environment, and `given` on standard input.
fn plugin(place: &Place, event: &str, folder: &Path, given: &Value) -> Output {
    support::copy_folder(&place.store, &place.dir.path().join("data/boom"));
    plugin_in(place.dir.path(), event, folder, given, "")
}

/// Runs the plugin's hook of `event` as [`plugin`] does, with the homes of
/// its environment in `home`, whatever they hold, and `repository` as the
/// launcher's `BOOM_REPOSITORY`.
fn plugin_in(home: &Path, event: &str, folder: &Path, given: &Value, repository: &str) -> Output {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let bin = home.join("bin");
    if !bin.exists() {
        std::fs::create_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_boom"), bin.join("boom")).unwrap();
    }
    // boom asks git for the session's repository, and a host may keep git
    // outside the system's folders.
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .find(|folder| folder.join("git").is_file())
        .expect("git is on PATH");
    let path = format!("{}:/usr/bin:/bin:{}", bin.display(), git.display());
    let mut child = Command::new("sh")
        .args(["-c", &plugin_command(event)])
        .current_dir(folder)
        .env("PATH", path)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("HOME", home.join("home"))
        .env("BOOM_REPOSITORY", repository)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(given.to_string().as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// The folder `name` in `home`, whose `.config/boom.toml` names the
/// repository `shop`; and, where `remote` is given, a repository whose
/// origin is that remote.
fn folder_in(home: &Path, name: &str, remote: Option<&str>) -> PathBuf {
    let folder = home.join(name);
    std::fs::create_dir_all(folder.join(".config")).unwrap();
    std::fs::write(folder.join(".config/boom.toml"), "repository = \"shop\"\n").unwrap();
    if let Some(remote) = remote {
        support::git_folder(&folder.join(".git"));
        std::fs::write(
            folder.join(".git/config"),
            format!("[remote \"origin\"]\n\turl = {remote}\n"),
        )
        .unwrap();
    }
    folder
}

/// Holds a run of a hook to exit 0 with nothing said and, in `home`, no
/// store made.
fn silent(home: &Path, output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(!home.join("data").exists(), "a store was made");
}

const UNKNOWN: &str = "git@github.com:example/unknown.git";

/// The JSON that a run of the plugin's hook printed.
fn printed(output: &Output) -> Value {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn the_plugin_starts_a_session_in_a_registered_repository() {
    let _slot = super::slot();
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let entry = head(&place);
    let answer = printed(&plugin(
        &place,
        "SessionStart",
        &folder,
        &started("s-1", &folder, "startup"),
    ));
    let line = format!("Boom: 4 claims for sluice, at entry {entry}");
    assert_eq!(answer["systemMessage"], line);
    assert!(answer["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .starts_with("Where your instructions open the rules with"));
    // Delivery off.
    let off = place.run(&["repo", "set", "sluice", "--session", "off", "--key", &ada]);
    assert_eq!(off.code, 0, "{off:?}");
    let silent = plugin(
        &place,
        "SessionStart",
        &folder,
        &started("s-1", &folder, "startup"),
    );
    assert_eq!(silent.status.code(), Some(0), "{silent:?}");
    assert!(
        silent.stdout.is_empty() && silent.stderr.is_empty(),
        "{silent:?}"
    );
}

#[test]
fn the_plugin_stops_the_first_edit_in_a_context() {
    let _slot = super::slot();
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let first = printed(&plugin(
        &place,
        "PreToolUse",
        &folder,
        &edit("s-1", &folder, FORGE, "x"),
    ));
    assert_eq!(
        first["systemMessage"],
        "Boom: 1 rule and 1 decision for sluice-host"
    );
    assert!(reason(&first).contains(ONE_READ_BODY.lines().nth(2).unwrap()));
    // The edit made again.
    let again = plugin(
        &place,
        "PreToolUse",
        &folder,
        &edit("s-1", &folder, FORGE, "x"),
    );
    assert_eq!(again.status.code(), Some(0), "{again:?}");
    assert!(
        again.stdout.is_empty() && again.stderr.is_empty(),
        "{again:?}"
    );
    // An old word stops a write.
    let old = printed(&plugin(
        &place,
        "PreToolUse",
        &folder,
        &edit("s-1", &folder, FORGE, "the drive log"),
    ));
    assert!(reason(&old).contains("\"drive log\""), "{old}");
    assert!(reason(&old).contains("run log in sluice"), "{old}");
}

#[test]
fn the_plugin_starts_a_session_in_no_registered_repository() {
    let _slot = super::slot();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().canonicalize().unwrap();
    let start = |folder: &Path, repository: &str| {
        let given = started("s-1", folder, "startup");
        plugin_in(&home, "SessionStart", folder, &given, repository)
    };
    // A repository that no store registers.
    let undeclared = folder_in(&home, "undeclared", Some(UNKNOWN));
    silent(&home, &start(&undeclared, ""));
    // Outside a repository.
    let outside = folder_in(&home, "outside", None);
    let above = outside.ancestors().find(|at| at.join(".git").exists());
    assert_eq!(above, None, "{outside:?} is inside a repository");
    silent(&home, &start(&outside, ""));
    // A repository's name from the launcher that is not in kebab case.
    let named = start(&undeclared, "Shop");
    assert_eq!(named.status.code(), Some(2), "{named:?}");
    let said = String::from_utf8_lossy(&named.stderr);
    assert!(said.contains("Shop"), "{said}");
}

#[test]
fn the_plugin_lets_a_write_pass_in_no_registered_repository() {
    let _slot = super::slot();
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().canonicalize().unwrap();
    let folder = folder_in(&home, "undeclared", Some(UNKNOWN));
    let write = |given: &Value| plugin_in(&home, "PreToolUse", &folder, given, "");
    silent(
        &home,
        &write(&json!({
            "session_id": "s-1",
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": {
                "file_path": path_arg(&folder.join("README.md")),
                "content": "The drive log.\n",
            },
        })),
    );
    // A tool that writes no file's text.
    silent(
        &home,
        &write(&json!({
            "hook_event_name": "PreToolUse",
            "tool_name": "Bash",
            "tool_input": {"command": "echo the drive log"},
        })),
    );
}
