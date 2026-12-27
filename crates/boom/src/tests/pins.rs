//! Which gates hold the pinned set to its branch: main's requires
//! `root:pins`, and no bolt's does
//! (each-pin-on-main-is-on-its-dependency-channel).

use std::path::Path;

/// The file `path` of this repository, as text.
fn of_the_tree(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
}

/// The task that holds main's pins to their branches.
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

/// main's gate requires `root:pins` on a host with the network, and holds
/// `boomdrivedev/schemas` to the branch `stable`
/// (each-pin-on-main-is-on-its-dependency-channel).
#[test]
#[ignore = "boomdrivedev/schemas has no stable branch yet"]
fn main_pins_a_set_of_the_stable_branch_alone() {
    let policy: toml::Value = toml::from_str(&of_the_tree(".config/sluice.toml")).unwrap();
    assert!(required(&policy, "main").contains(&PINS.to_owned()));
    assert_eq!(
        policy["place"][PINS],
        toml::Value::Array(vec!["hosts".into()])
    );
    assert_eq!(policy["executor"]["network"], toml::Value::Boolean(true));
    let bound: toml::Value = toml::from_str(&of_the_tree(".config/headwater.toml")).unwrap();
    let [entry] = &bound["git"].as_array().unwrap()[..] else {
        panic!("one entry binds a branch: {bound}");
    };
    assert_eq!(
        entry["identities"],
        toml::Value::Array(vec!["pkg:github/boomdrivedev/schemas".into()])
    );
    assert_eq!(entry["branch"].as_str(), Some("stable"));
}

/// No bolt's gate requires `root:pins`, by its name or by a tag that it
/// has, so a bolt may pin a set of the branch `beta`.
#[test]
fn a_bolt_may_pin_a_beta_set() {
    let policy: toml::Value = toml::from_str(&of_the_tree(".config/sluice.toml")).unwrap();
    let tags = tags_of_pins(&of_the_tree("moon.yml"));
    assert_eq!(
        asks_for_pins(&policy, "bolt/*", &tags),
        Vec::<String>::new()
    );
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
