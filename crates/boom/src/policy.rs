//! `boom policy check`: each policy file held to its format, and each of its
//! tiers to the tier below it
//! (boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set).
//!
//! This reads the files and gives the answer. What a policy holds, and what
//! is wrong with one, the judge decides on their texts
//! ([`boom_judge::policy`]). It opens no store, reads no settings and writes
//! nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use boom_judge::policy::format::FORMAT;
use boom_judge::policy::{judge, Fault, Policy, Reference};
use serde_json::{json, Value};

use crate::cli::Outcome;

/// A fault, with the file that holds it, as it was typed: none for a fault
/// of the command's own arguments.
#[derive(PartialEq, Eq)]
struct Found {
    file: Option<String>,
    fault: Fault,
}

impl Found {
    /// One line for a person.
    fn words(&self) -> String {
        let words = &self.fault.words;
        match (&self.file, self.fault.line) {
            (None, _) => format!("{words}\n"),
            (Some(file), None) => format!("{file}: {words}\n"),
            (Some(file), Some(line)) => format!("{file}, line {line}: {words}\n"),
        }
    }

    /// As `refused.faults` gives it.
    fn json(&self) -> Value {
        let mut object = json!({
            "file": self.file,
            "line": self.fault.line,
            "place": self.fault.place,
            "words": self.fault.words,
        });
        if let Some(less) = &self.fault.less {
            object["tier"] = json!(less.tier);
            object["below"] = json!(less.below);
            object["gate"] = json!(less.gate);
            object["missing"] = json!(less.missing);
        }
        object
    }
}

/// The faults found so far, each one time, though a file be given twice.
#[derive(Default)]
struct Faults(Vec<Found>);

impl Faults {
    fn add(&mut self, file: Option<&str>, faults: Vec<Fault>) {
        for fault in faults {
            let found = Found {
                file: file.map(str::to_owned),
                fault,
            };
            if !self.0.contains(&found) {
                self.0.push(found);
            }
        }
    }
}

/// A fault with no line and no place.
fn whole(words: String) -> Fault {
    Fault {
        line: None,
        place: None,
        words,
        less: None,
    }
}

/// The policy in `file`, whose name is read from the folder `cwd` where it is
/// relative.
fn read(file: &Path, cwd: Option<&Path>) -> Result<Policy, Vec<Fault>> {
    let path = cwd.map_or_else(|| file.to_owned(), |cwd| cwd.join(file));
    let text = std::fs::read_to_string(path)
        .map_err(|error| vec![whole(format!("the file cannot be read: {error}"))])?;
    Policy::read(&text)
}

/// The policies that `--with` gives.
#[derive(Default)]
struct Given {
    /// Each that holds to its format, by its name.
    policies: BTreeMap<Reference, Policy>,
    /// The name of each whose file has a fault of its own.
    faulty: BTreeSet<Reference>,
}

impl Given {
    /// Reads each of `with`, one `<name>@<version>=<file>`.
    fn read(with: &[String], cwd: Option<&Path>, faults: &mut Faults) -> Given {
        let mut given = Given::default();
        for argument in with {
            let parts = argument
                .split_once('=')
                .filter(|(_, file)| !file.is_empty());
            let Some((name, file)) =
                parts.and_then(|(name, file)| Some((Reference::read(name)?, file)))
            else {
                let words = format!(
                    "--with {argument} is not <name>@<version>=<file>, as boomdrive/production@0.1.0=production.toml"
                );
                faults.add(None, vec![whole(words)]);
                continue;
            };
            if given.policies.contains_key(&name) || given.faulty.contains(&name) {
                let words = format!("two --with give {}: give one file for it", name.as_str());
                faults.add(None, vec![whole(words)]);
                continue;
            }
            match read(Path::new(file), cwd) {
                Ok(policy) => {
                    given.policies.insert(name, policy);
                }
                Err(found) => {
                    faults.add(Some(file), found);
                    given.faulty.insert(name);
                }
            }
        }
        given
    }

    /// Whether `policy` names, itself or through another, a policy whose file
    /// has a fault of its own, which stands under that file's name.
    fn leaves_unjudged(&self, policy: &Policy) -> bool {
        let reached = policy.reaches(&self.policies);
        reached.iter().any(|name| self.faulty.contains(*name))
    }
}

/// Checks each of `files` as a policy, with the policies that `with` gives.
/// It refuses, exit 2, with every fault of every file, where one does not
/// hold or could not be judged
/// (a-gate-check-fails-what-it-cannot-read).
pub(crate) fn check(json: bool, files: &[PathBuf], with: &[String], cwd: Option<&Path>) -> Outcome {
    let mut faults = Faults::default();
    let given = Given::read(with, cwd, &mut faults);
    let mut refused = 0;
    for file in files {
        let judged = read(file, cwd).and_then(|policy| {
            if given.leaves_unjudged(&policy) {
                return Err(Vec::new());
            }
            judge(&policy, &given.policies)
        });
        if let Err(found) = judged {
            refused += 1;
            faults.add(Some(&file.display().to_string()), found);
        }
    }
    if refused == 0 && faults.0.is_empty() {
        return holds(json, files);
    }
    let reason = if refused == 0 {
        "what --with gives does not hold".to_owned()
    } else {
        format!(
            "{refused} of {} {} not hold",
            policies(files.len()),
            if refused == 1 { "does" } else { "do" }
        )
    };
    let object = json!({
        "format": "boom-refused/1",
        "refused": {
            "reason": reason,
            "faults": faults.0.iter().map(Found::json).collect::<Vec<_>>(),
        },
    });
    let words: String = faults.0.iter().map(Found::words).collect();
    Outcome {
        bytes: None,
        code: 2,
        stdout: if json {
            format!("{object}\n")
        } else {
            String::new()
        },
        stderr: format!("boom: refused: {reason}\n{words}"),
    }
}

/// The answer where each of `files` holds.
fn holds(json: bool, files: &[PathBuf]) -> Outcome {
    let words = format!(
        "{} {} to format {FORMAT}, and each tier asks at least what the tier below it asks.\n",
        policies(files.len()),
        if files.len() == 1 { "holds" } else { "hold" }
    );
    let named: Vec<Value> = files
        .iter()
        .map(|file| json!({"file": file.display().to_string(), "format": FORMAT}))
        .collect();
    let answer = json!({"format": "boom-policy-check/1", "policies": named});
    let (stdout, stderr) = if json {
        (format!("{answer}\n"), words)
    } else {
        (words, String::new())
    };
    Outcome {
        bytes: None,
        code: 0,
        stdout,
        stderr,
    }
}

/// `count` policies, in words.
fn policies(count: usize) -> String {
    format!("{count} polic{}", if count == 1 { "y" } else { "ies" })
}
