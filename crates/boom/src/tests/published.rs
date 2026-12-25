//! The published schema of boom's store: `stores/boom/` of the commit of
//! `boomdrivedev/schemas` that `devenv.yaml` pins, which the devenv shell
//! names in `BOOM_PUBLISHED_SCHEMAS`
//! (a-tool-builds-each-schema-only-from-its-pinned-set). The end-to-end
//! tests take this file by its path.

#![allow(dead_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use boom::entry::{Act, Entry};

/// The variable in which the devenv shell names the pinned set's folder.
const VARIABLE: &str = "BOOM_PUBLISHED_SCHEMAS";

/// `stores/boom/` of the folder that `value`, the variable's value, names,
/// or, where it is unset or empty, what the tests lack.
fn store_in(value: Option<OsString>) -> Result<PathBuf, String> {
    match value {
        Some(folder) if !folder.is_empty() => Ok(Path::new(&folder).join("stores/boom")),
        _ => Err(format!(
            "{VARIABLE} names no folder: the devenv shell sets it to the published schemas that \
             devenv.yaml pins, so run this test in the devenv shell"
        )),
    }
}

/// `stores/boom/` of the pinned set.
pub fn store() -> PathBuf {
    store_in(std::env::var_os(VARIABLE)).unwrap_or_else(|lacks| panic!("{lacks}"))
}

/// The file `<name>.schema.json` of the folder `version`, `v<N>`, of the
/// pinned set, read as JSON.
pub fn file(version: &str, name: &str) -> serde_json::Value {
    let path = store().join(format!("{version}/{name}.schema.json"));
    let text =
        std::fs::read(&path).unwrap_or_else(|error| panic!("reading {}: {error}", path.display()));
    serde_json::from_slice(&text)
        .unwrap_or_else(|error| panic!("{} is no JSON: {error}", path.display()))
}

/// A given value names the set's folder, and `stores/boom/` is in it.
#[test]
fn the_folder_of_a_given_set() {
    assert_eq!(
        store_in(Some("/nix/store/schemas".into())),
        Ok(PathBuf::from("/nix/store/schemas/stores/boom"))
    );
}

/// With the variable unset, the read names it and the devenv shell.
#[test]
fn an_unset_variable_is_named() {
    assert_names_the_variable_and_the_shell(None);
}

/// With the variable empty, the read names it and the devenv shell.
#[test]
fn an_empty_variable_is_named() {
    assert_names_the_variable_and_the_shell(Some(OsString::new()));
}

#[track_caller]
fn assert_names_the_variable_and_the_shell(value: Option<OsString>) {
    let lacks = store_in(value).unwrap_err();
    for named in ["BOOM_PUBLISHED_SCHEMAS", "devenv shell"] {
        assert!(lacks.contains(named), "{lacks}");
    }
}

/// The fingerprint of the content of the set's example of a
/// `v6.IntentProposed`: the JSON of its name, its base, its subject and
/// its body. The example's own version is the set's illustration, not
/// the fingerprint of its content.
#[test]
fn the_fingerprint_of_the_published_examples_content() {
    let file = file("v6", "IntentProposed");
    let signed = file["examples"][0]["signed"].as_str().unwrap();
    let Act::IntentProposed { intent } = Entry::parse(signed).unwrap().act else {
        panic!("the example is an intent's proposal");
    };
    assert_eq!(intent.name, "checkout-in-under-a-minute");
    assert_eq!(boom_judge::intent::fingerprint(&intent), "0cd62aa89429");
    let version = boom_judge::intent::version(
        &intent.name,
        intent.base.clone(),
        &intent.subject,
        intent.body.clone(),
        None,
    );
    assert_eq!(version.version, "0cd62aa89429");
}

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
