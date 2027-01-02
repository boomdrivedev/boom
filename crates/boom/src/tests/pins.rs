//! The pins of our other repositories: the published schemas at one commit,
//! which every build reads, and the branch or the channel that each pin comes
//! from, which `.config/headwater.toml` alone names and no gate holds a pin
//! to.

use std::collections::BTreeSet;
use std::path::Path;

/// The file `path` of this repository, as text.
fn of_the_tree(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
}

/// The task that asks whether each pin's branch held it.
const PINS: &str = "root:pins";

/// Each tag of the task `pins` in `moon`, the text of the root's
/// `moon.yml`, as a branch requires it, `#<tag>`.
fn tags_of_pins(moon: &str) -> Vec<String> {
    let read = yaml_rust2::YamlLoader::load_from_str(moon).unwrap();
    let pins = &read[0]["tasks"]["pins"];
    assert_eq!(pins["command"].as_str(), Some("headwater check"));
    pins["tags"]
        .as_vec()
        .into_iter()
        .flatten()
        .map(|tag| format!("#{}", tag.as_str().unwrap()))
        .collect()
}

/// What `policy`, sluice's settings, requires of `branch`.
fn required(policy: &toml::Value, branch: &str) -> Vec<String> {
    policy["branches"][branch]["require"]
        .as_array()
        .unwrap()
        .iter()
        .map(|check| check.as_str().unwrap().to_owned())
        .collect()
}

/// Each check of `branch` in `policy` that runs `root:pins`: its name, or
/// one of its `tags`.
fn asks_for_pins(policy: &toml::Value, branch: &str, tags: &[String]) -> Vec<String> {
    required(policy, branch)
        .into_iter()
        .filter(|check| check == PINS || tags.contains(check))
        .collect()
}

/// `devenv.yaml` and `devenv.lock` name the same whole commit of
/// `boomdrivedev/schemas`, and neither names a branch
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
#[test]
fn the_pin_is_one_commit_and_no_branch() {
    let inputs = yaml_rust2::YamlLoader::load_from_str(&of_the_tree("devenv.yaml")).unwrap();
    let url = inputs[0]["inputs"]["schemas"]["url"].as_str().unwrap();
    let commit = url
        .strip_prefix("github:boomdrivedev/schemas/")
        .unwrap_or_else(|| panic!("the input schemas names no commit: {url}"));
    assert!(
        commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "the input schemas names no whole commit: {url}"
    );
    let lock: serde_json::Value = serde_json::from_str(&of_the_tree("devenv.lock")).unwrap();
    let node = &lock["nodes"]["schemas"];
    for part in ["locked", "original"] {
        assert_eq!(node[part]["rev"].as_str(), Some(commit), "{part}");
        assert!(node[part].get("ref").is_none(), "{part} names a branch");
    }
}

/// The owner of each repository of ours that boom pins: the family's, and
/// that of the fork of LiveStore's Rust crates.
const OWNERS: [&str; 2] = ["boomdrivedev", "afterthought"];

/// The identity of the repository that `path`, what follows the host in a
/// pin's address, names, where one of [`OWNERS`] owns it.
fn ours(path: &str) -> Option<String> {
    let (owner, rest) = path.split_once('/')?;
    let repository = rest.split(['/', '?', '#']).next()?;
    OWNERS
        .contains(&owner)
        .then(|| format!("pkg:github/{owner}/{}", repository.trim_end_matches(".git")))
}

/// Each identity that an entry of `bound`, headwater's settings, names, one
/// time for each naming, sorted. Each entry names a branch or a channel.
fn named(bound: &toml::Value) -> Vec<String> {
    let mut named = Vec::new();
    for (kind, key) in [("git", "branch"), ("timber", "channel")] {
        for entry in bound[kind].as_array().unwrap() {
            assert!(
                !entry[key].as_str().unwrap().is_empty(),
                "an entry of {kind} names no {key}: {entry}"
            );
            for identity in entry["identities"].as_array().unwrap() {
                named.push(identity.as_str().unwrap().to_owned());
            }
        }
    }
    named.sort();
    named
}

/// The identity of each repository of ours that `devenv`, the text of
/// `devenv.yaml`, or `cargo`, the text of `Cargo.lock`, pins.
fn pinned(devenv: &str, cargo: &str) -> BTreeSet<String> {
    let read = yaml_rust2::YamlLoader::load_from_str(devenv).unwrap();
    let inputs = read[0]["inputs"].as_hash().unwrap();
    let urls = inputs.values().filter_map(|input| input["url"].as_str());
    let from_devenv = urls.filter_map(|url| url.strip_prefix("github:"));
    let lock: toml::Value = toml::from_str(cargo).unwrap();
    let packages = lock["package"].as_array().unwrap();
    let sources = packages
        .iter()
        .filter_map(|package| package.get("source")?.as_str());
    let from_cargo = sources.filter_map(|source| source.strip_prefix("git+https://github.com/"));
    from_devenv.chain(from_cargo).filter_map(ours).collect()
}

/// `.config/headwater.toml` names each repository of ours that boom pins one
/// time, with its branch or its channel, and no other. Which one stands in
/// that file alone, so no test names it
/// (dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate).
#[test]
fn headwater_names_where_each_pin_comes_from() {
    let bound = toml::from_str(&of_the_tree(".config/headwater.toml")).unwrap();
    let pinned = pinned(&of_the_tree("devenv.yaml"), &of_the_tree("Cargo.lock"));
    assert_eq!(named(&bound), Vec::from_iter(pinned));
}

/// A pin of an input at a tag, one at a commit and one of a crate are each
/// read, and a pin of another owner's is none of ours.
#[test]
fn a_pin_of_ours_is_read_from_each_lock() {
    let devenv = "inputs:
  tagged: {url: 'github:boomdrivedev/tagged/v0.1.0'}
  whole: {url: 'github:boomdrivedev/whole'}
  other: {url: 'github:elsewhere/other/v1'}
";
    let cargo = r#"
[[package]]
name = "crate"
source = "git+https://github.com/boomdrivedev/crates?rev=1#1"
[[package]]
name = "forked"
source = "git+https://github.com/afterthought/fork.git?rev=2#2"
[[package]]
name = "foreign"
source = "git+https://github.com/elsewhere/crates?rev=3#3"
[[package]]
name = "registry"
source = "registry+https://github.com/rust-lang/crates.io-index"
[[package]]
name = "local"
"#;
    let expected = [
        "pkg:github/afterthought/fork",
        "pkg:github/boomdrivedev/crates",
        "pkg:github/boomdrivedev/tagged",
        "pkg:github/boomdrivedev/whole",
    ];
    assert_eq!(
        pinned(devenv, cargo),
        BTreeSet::from(expected.map(str::to_owned))
    );
}

/// `root:pins` has headwater's settings and each lock and manifest that
/// headwater reads a pin from among its inputs, so a change of any runs it.
#[test]
fn a_change_of_any_pin_runs_the_check_of_the_pins() {
    let read = yaml_rust2::YamlLoader::load_from_str(&of_the_tree("moon.yml")).unwrap();
    let inputs = read[0]["tasks"]["pins"]["inputs"].as_vec().unwrap();
    let inputs: Vec<&str> = inputs.iter().filter_map(|input| input.as_str()).collect();
    for file in [
        "/.config/headwater.toml",
        "/devenv.yaml",
        "/devenv.lock",
        "/flake.nix",
        "/flake.lock",
        "/Cargo.toml",
        "/crates/*/Cargo.toml",
        "/Cargo.lock",
        "/site/package.json",
        "/site/bun.lock",
        "/.github/workflows/*.yml",
    ] {
        assert!(inputs.contains(&file), "root:pins does not read {file}");
    }
}

/// Neither main's gate nor a bolt's requires `root:pins`, by its name or by
/// a tag that it has
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
#[test]
fn no_gate_requires_the_pins() {
    let policy: toml::Value = toml::from_str(&of_the_tree(".config/sluice.toml")).unwrap();
    let tags = tags_of_pins(&of_the_tree("moon.yml"));
    for branch in ["main", "bolt/*"] {
        assert_eq!(
            asks_for_pins(&policy, branch, &tags),
            Vec::<String>::new(),
            "{branch}"
        );
    }
}

/// A policy whose bolts require the task by its name, and one whose bolts
/// require a tag that the task has, are each reported.
#[test]
fn a_bolt_that_requires_the_pins_is_reported() {
    let tags = tags_of_pins("tasks: {pins: {command: headwater check, tags: [check-fast]}}");
    for check in ["root:pins", "#check-fast"] {
        let policy = toml::from_str(&format!(
            "[branches.\"bolt/*\"]\nrequire = [\"site:archive\", \"{check}\"]\n"
        ))
        .unwrap();
        assert_eq!(asks_for_pins(&policy, "bolt/*", &tags), [check]);
    }
}
