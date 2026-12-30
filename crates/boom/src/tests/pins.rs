//! The pin of the published schemas: one commit, which every build reads,
//! and one branch that its updates come from, which
//! `.config/headwater.toml` alone names and no gate holds the pin to.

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

/// `.config/headwater.toml` binds `boomdrivedev/schemas` in one entry, to
/// one branch. Which one stands in that file alone, so no test names it.
#[test]
fn headwater_names_one_branch_for_updates() {
    let bound: toml::Value = toml::from_str(&of_the_tree(".config/headwater.toml")).unwrap();
    let [entry] = &bound["git"].as_array().unwrap()[..] else {
        panic!("one entry binds a branch: {bound}");
    };
    assert_eq!(
        entry["identities"],
        toml::Value::Array(vec!["pkg:github/boomdrivedev/schemas".into()])
    );
    assert!(!entry["branch"].as_str().unwrap().is_empty());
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
