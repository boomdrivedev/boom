//! `boom mcp` through the binary: it answers each request while its
//! input stays open
//! (boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign).
//! The other tests of the server run in the crate, in src/tests/mcp.rs.

use super::support;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use serde_json::{json, Value};
use support::{initialize, request, Place};

/// `boom mcp` answers each request while its input stays open: the test
/// waits on each answer, and on no clock
/// (a-gate-test-asserts-no-real-time-bound).
#[test]
fn one_answer_before_the_next_request() {
    let _slot = super::slot();
    let place = Place::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_boom"))
        .args(["mcp", "--store", &place.store_arg()])
        .env("XDG_DATA_HOME", place.dir.path().join("data"))
        .env("HOME", place.dir.path().join("home"))
        .current_dir(place.dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary runs");
    // The child ends when the test ends, passed or failed.
    struct Ends(Child);
    impl Drop for Ends {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut child = Ends(child);
    let mut answer = |line: String| -> Value {
        writeln!(stdin, "{line}").unwrap();
        stdin.flush().unwrap();
        let read = lines
            .next()
            .expect("boom mcp answers before its input closes")
            .unwrap();
        serde_json::from_str(&read).unwrap()
    };
    let first = answer(initialize(1).to_string());
    assert_eq!(first["id"], 1, "{first}");
    assert_eq!(first["result"]["serverInfo"]["name"], "boom", "{first}");
    let second = answer(request(2, "tools/list", json!({})).to_string());
    assert_eq!(second["id"], 2, "{second}");
    assert!(second["result"]["tools"].is_array(), "{second}");
    drop(stdin);
    assert!(lines.next().is_none(), "boom mcp writes nothing else");
    assert_eq!(child.0.wait().unwrap().code(), Some(0));
}

/// `boom mcp --drive <id>` serves each tool on the store of that drive.
#[test]
fn boom_mcp_serves_the_drive_it_names() {
    let _slot = super::slot();
    let place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
    assert_eq!(init.code, 0, "{init:?}");
    let mut child = Command::new(env!("CARGO_BIN_EXE_boom"))
        .args(["mcp", "--store", &place.store_arg(), "--drive", "d-1"])
        .env("XDG_DATA_HOME", place.dir.path().join("data"))
        .env("XDG_CONFIG_HOME", place.dir.path().join("config"))
        .env("HOME", place.dir.path().join("home"))
        .env_remove("BOOM_DRIVE")
        .current_dir(place.dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary runs");
    struct Ends(Child);
    impl Drop for Ends {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut child = Ends(child);
    let mut answer = |line: String| -> Value {
        writeln!(stdin, "{line}").unwrap();
        stdin.flush().unwrap();
        serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap()
    };
    answer(initialize(1).to_string());
    let logged =
        answer(request(2, "tools/call", json!({"name": "log", "arguments": {}})).to_string());
    assert_ne!(logged["result"]["isError"], true, "{logged}");
    let log = support::text(&logged["result"]);
    assert_eq!(log["entries"][0]["act"], "registered", "{log}");
    assert_eq!(log["entries"].as_array().unwrap().len(), 1, "{log}");
    drop(stdin);
    assert_eq!(child.0.wait().unwrap().code(), Some(0));
}

/// The version that `boom mcp` of the binary at `boom` gives in its
/// answer to `initialize`.
fn served_version(place: &Place, boom: &Path) -> Value {
    let mut child = Command::new(boom)
        .args(["mcp", "--store", &place.store_arg()])
        .env("XDG_DATA_HOME", place.dir.path().join("data"))
        .env("HOME", place.dir.path().join("home"))
        .current_dir(place.dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary runs");
    struct Ends(Child);
    impl Drop for Ends {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut child = Ends(child);
    writeln!(stdin, "{}", initialize(1)).unwrap();
    stdin.flush().unwrap();
    let first: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
    drop(stdin);
    assert_eq!(child.0.wait().unwrap().code(), Some(0));
    assert_eq!(first["result"]["serverInfo"]["name"], "boom", "{first}");
    first["result"]["serverInfo"]["version"].clone()
}

/// A copy of the built binary reads its version from `boom.version`
/// beside it, a release or a prerelease, through a link too, and has none
/// where the file is absent
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[test]
fn a_boom_reads_its_version_beside_its_executable() {
    let _slot = super::slot();
    let place = Place::new();
    let package = place.dir.path().join("package");
    std::fs::create_dir(&package).unwrap();
    let copy = package.join("boom");
    std::fs::copy(env!("CARGO_BIN_EXE_boom"), &copy).unwrap();

    assert_eq!(served_version(&place, &copy), "");

    std::fs::write(package.join("boom.version"), "9.8.7\n").unwrap();
    assert_eq!(served_version(&place, &copy), "9.8.7");

    let bin = place.dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let link = bin.join("boom");
    std::os::unix::fs::symlink(&copy, &link).unwrap();
    assert_eq!(served_version(&place, &link), "9.8.7");

    // A bolt's install gives a prerelease, which a running boom reads.
    std::fs::write(package.join("boom.version"), "0.45.3-pre.2\n").unwrap();
    assert_eq!(served_version(&place, &copy), "0.45.3-pre.2");
    assert_eq!(served_version(&place, &link), "0.45.3-pre.2");
}
