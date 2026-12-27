//! The published schema of boom's store: `stores/boom/` of the commit of
//! `boomdrivedev/schemas` that `devenv.yaml` pins, which the devenv shell
//! names in `BOOM_PUBLISHED_SCHEMAS`
//! (a-tool-builds-each-schema-only-from-its-pinned-set). The end-to-end
//! tests take this file by its path.

#![allow(dead_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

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
