//! The policy format that Boom reads, written into Boom's judge from the
//! set of `boomdrivedev/schemas` that `devenv.yaml` pins: the number of its
//! newest version, and the text of that version's schema, byte for byte.
//!
//! sluice exec <branch> -- moon run boom:policy-format
//!
//! writes `crates/judge/src/policy/format.rs` again. This file's test holds
//! it to the set and writes nothing
//! (a-tool-builds-each-schema-only-from-its-pinned-set). No build of Boom
//! reads the set
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The variable in which the devenv shell names the pinned set's folder.
const VARIABLE: &str = "BOOM_PUBLISHED_SCHEMAS";

/// The file that this writes, from the root of the repository.
const WRITTEN: &str = "crates/judge/src/policy/format.rs";

/// A version of the format, as the set's `marks.json` lists it.
#[derive(Deserialize)]
struct Marked {
    version: u64,
}

/// The pinned set's folder.
fn published() -> Result<PathBuf, String> {
    std::env::var_os(VARIABLE)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            format!("{VARIABLE} names no folder: run this in the devenv shell, which sets it")
        })
}

/// The path of the file that this writes.
fn written() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(WRITTEN)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))
}

/// The Rust of the newest version of the policy format in the set `set`.
fn rust_of(set: &Path) -> Result<String, String> {
    let folder = set.join("formats/policy");
    let marks = folder.join("marks.json");
    let versions: Vec<Marked> = serde_json::from_str(&read(&marks)?)
        .map_err(|error| format!("{} lists no versions: {error}", marks.display()))?;
    let newest = versions
        .iter()
        .map(|marked| marked.version)
        .max()
        .ok_or_else(|| format!("{} lists no version", marks.display()))?;
    let schema = read(&folder.join(format!("v{newest}/policy.schema.json")))?;
    let hashes = hashes(&schema);
    Ok(format!(
        "// Written by `moon run boom:policy-format` from the pinned set: change no line by hand.\n\
         \n\
         /// The format of a policy that Boom reads.\n\
         pub const FORMAT: u64 = {newest};\n\
         \n\
         /// The published schema of that format, byte for byte.\n\
         pub const SCHEMA: &str = r{hashes}\"{schema}\"{hashes};\n"
    ))
}

/// As many `#` as a raw string of `text` needs: one more than follow any
/// quote in it.
fn hashes(text: &str) -> String {
    let most = text
        .split('"')
        .skip(1)
        .map(|after| after.bytes().take_while(|byte| *byte == b'#').count())
        .max()
        .unwrap_or(0);
    "#".repeat(most + 1)
}

fn main() -> Result<(), String> {
    let rust = rust_of(&published()?)?;
    let path = written();
    if std::fs::read_to_string(&path).is_ok_and(|held| held == rust) {
        println!("{WRITTEN} holds the newest format already");
        return Ok(());
    }
    std::fs::write(&path, rust).map_err(|error| format!("writing {WRITTEN}: {error}"))?;
    println!("wrote {WRITTEN}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `held`, Boom's source, is what the set `set` gives: the first
    /// line that differs, and the command that writes it again.
    fn holds(held: &str, set: &Path) -> Result<(), String> {
        let given = rust_of(set)?;
        if held == given {
            return Ok(());
        }
        let same = held
            .lines()
            .zip(given.lines())
            .take_while(|(held, given)| held == given)
            .count();
        Err(format!(
            "{WRITTEN} is not what the pinned set gives, from line {}: `sluice exec <branch> -- moon run boom:policy-format` writes it again",
            same + 1
        ))
    }

    /// A made-up set that holds each of `versions` of the format, with the
    /// text of its schema.
    fn set(versions: &[(u64, &str)]) -> tempfile::TempDir {
        let set = tempfile::tempdir().unwrap();
        let folder = set.path().join("formats/policy");
        for (version, schema) in versions {
            let folder = folder.join(format!("v{version}"));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("policy.schema.json"), schema).unwrap();
        }
        let marks: Vec<String> = versions
            .iter()
            .map(|(version, _)| format!(r#"{{"version": {version}, "mark": "beta"}}"#))
            .collect();
        std::fs::write(folder.join("marks.json"), format!("[{}]", marks.join(", "))).unwrap();
        set
    }

    /// Boom's source holds the newest version of the pinned set and its
    /// schema.
    #[test]
    fn the_source_is_what_the_set_gives() {
        let held = read(&written()).unwrap();
        holds(&held, &published().unwrap()).unwrap_or_else(|differs| panic!("{differs}"));
    }

    /// One other letter in the schema is found, and the command is named.
    #[test]
    fn another_schema_is_found() {
        let set = set(&[(4, "{\n  \"title\": \"Policy\"\n}\n")]);
        let held = rust_of(set.path()).unwrap();
        assert_eq!(holds(&held, set.path()), Ok(()));
        let differs = holds(&held.replace("Policy", "Folicy"), set.path()).unwrap_err();
        assert!(differs.contains("moon run boom:policy-format"), "{differs}");
        assert!(differs.contains("from line 8"), "{differs}");
    }

    /// Of two versions the newer is written, in whatever order the set lists
    /// them, with its schema byte for byte.
    #[test]
    fn a_newer_format_is_written() {
        let newer = "{\"$ref\": \"#/a\", \"b\": \"##\"}\n";
        for versions in [[(4, "{}\n"), (5, newer)], [(5, newer), (4, "{}\n")]] {
            let rust = rust_of(set(&versions).path()).unwrap();
            assert!(rust.contains("pub const FORMAT: u64 = 5;\n"), "{rust}");
            assert!(
                rust.ends_with(&format!("= r###\"{newer}\"###;\n")),
                "{rust}"
            );
        }
    }
}
