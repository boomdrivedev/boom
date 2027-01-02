//! `boom policy check`. Each folder of `policy_check/` is one case
//! (wrong-input-is-one-table-of-cases-for-each-input): its policies,
//! `args.txt`, one argument on each line, and `said.txt`, the exit code and
//! both streams as boom gives them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use boom::cli::{Env, Outcome};
use boom::mcp::NoKeys;

/// The folder of the cases.
fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/policy_check")
}

/// `boom policy check` with `args`, run in the folder `cwd`.
fn check(cwd: &Path, args: &[&str]) -> Outcome {
    let env = Env {
        cwd: Some(cwd.to_owned()),
        ..Env::default()
    };
    let args = ["policy", "check"].into_iter().chain(args.iter().copied());
    boom::cli::run(args, &NoKeys, &env)
}

/// The whole answer, as a case's `said.txt` holds it.
fn said(outcome: &Outcome) -> String {
    format!(
        "exit {}\n--- standard output\n{}--- standard error\n{}",
        outcome.code, outcome.stdout, outcome.stderr
    )
}

/// Each case gives what its `said.txt` holds, and a case without one fails.
#[test]
fn each_case() {
    let folders: BTreeSet<PathBuf> = std::fs::read_dir(cases())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    assert!(!folders.is_empty(), "no case is there");
    let mut differ = Vec::new();
    for folder in folders {
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        let args = std::fs::read_to_string(folder.join("args.txt"))
            .unwrap_or_else(|error| panic!("{name}/args.txt: {error}"));
        let answer = said(&check(&folder, &args.lines().collect::<Vec<_>>()));
        match std::fs::read_to_string(folder.join("said.txt")) {
            Ok(held) if held == answer => {}
            Ok(held) => differ.push(format!(
                "{name}: boom answers\n{answer}\nand said.txt holds\n{held}"
            )),
            Err(error) => differ.push(format!(
                "{name}/said.txt: {error}, and boom answers\n{answer}"
            )),
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

/// A run in an empty folder, which is its home and holds each folder that
/// boom could keep something in, leaves it empty.
#[test]
fn it_makes_nothing() {
    let empty = tempfile::tempdir().unwrap();
    let under = |name: &str| Some(empty.path().join(name));
    let env = Env {
        cwd: Some(empty.path().to_owned()),
        home: Some(empty.path().to_owned()),
        xdg_data_home: under("data"),
        xdg_config_home: under("config"),
        xdg_state_home: under("state"),
        ..Env::default()
    };
    let preset = cases().join("a-policy-that-holds/preset.toml");
    let args = ["policy", "check", preset.to_str().unwrap()];
    let outcome = boom::cli::run(args, &NoKeys, &env);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(std::fs::read_dir(empty.path()).unwrap().count(), 0);
}

/// No eight letters of a token stand in an answer, in words or as JSON,
/// where a policy holds the token as a value, as a key or as the name of a
/// table. The answer still names the line and the table.
#[test]
fn no_answer_repeats_a_secret() {
    // Made up, and joined here so that no file of the tree holds a secret's
    // form.
    let token = ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].concat();
    let cases = [
        (
            format!("format = 4\n\n[tier.low.main]\npolicy = \"{token}\"\n"),
            "line 4: tier.low.main.policy takes auto or manual",
        ),
        (
            format!("format = 4\n\n[tier.low.main]\n{token} = \"auto\"\n"),
            "line 4: tier.low.main has a key that the format does not define",
        ),
        (
            format!("format = 4\n\n[tier.{token}.main]\npolicy = \"sometimes\"\n"),
            "line 3: tier has a key that the format does not define",
        ),
    ];
    let folder = tempfile::tempdir().unwrap();
    for (text, names) in cases {
        std::fs::write(folder.path().join("policy.toml"), text).unwrap();
        for args in [&["policy.toml"][..], &["policy.toml", "--json"]] {
            let outcome = check(folder.path(), args);
            assert_eq!(outcome.code, 2, "{names}");
            assert!(outcome.stderr.contains(names), "{names}");
            let answer = said(&outcome);
            let repeated = token
                .as_bytes()
                .windows(8)
                .any(|part| answer.contains(std::str::from_utf8(part).unwrap()));
            assert!(!repeated, "{names}: the answer repeats the token");
        }
    }
}
