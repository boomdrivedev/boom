//! What the binary says of itself: the revision it was built from and the
//! build that made it, and no version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`). `build.rs` gives
//! both to the crate.
//!
//! A running boom reads its version from the package that installed it,
//! the file `boom.version` beside its executable, and has none where the
//! package names none
//! (`a-tool-reads-its-version-from-the-package-that-installed-it`).

use std::fmt;
use std::path::Path;
use std::sync::OnceLock;

/// The revision this binary was built from: the one the build was given,
/// else the commit at HEAD of its checkout, else `unknown`.
pub const REVISION: &str = env!("BOOM_REVISION");

/// The build that made these bytes: the compiler and the target.
pub const BUILD: &str = env!("BOOM_BUILD");

/// What `boom --version` prints after the name: the revision and the
/// build, as timber's binary prints them for itself.
pub const LINE: &str = concat!(
    "revision ",
    env!("BOOM_REVISION"),
    ", built by ",
    env!("BOOM_BUILD")
);

/// The file beside boom's executable that names the version of the
/// package that installed it.
pub const FILE: &str = "boom.version";

/// A version of boom: three release numbers, ordered major first. `None`
/// in an `Option<Version>` is no version, older than every version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// The version that `text` names: three release numbers and nothing
    /// else, as `boom.version` and a `hello` give them.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.');
        let mut number = || -> Option<u64> {
            let part = parts.next()?;
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        };
        let version = Version {
            major: number()?,
            minor: number()?,
            patch: number()?,
        };
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The version that `boom.version` in the folder of `executable`, found
/// through every link, names: one line of three release numbers, a
/// newline after it allowed. None where the file is absent or holds
/// anything else.
pub fn beside(executable: &Path) -> Option<Version> {
    let real = std::fs::canonicalize(executable).ok()?;
    let text = std::fs::read_to_string(real.parent()?.join(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}

/// This process's own version, read once beside its executable.
pub fn own() -> Option<Version> {
    static OWN: OnceLock<Option<Version>> = OnceLock::new();
    *OWN.get_or_init(|| std::env::current_exe().ok().and_then(|exe| beside(&exe)))
}

/// This process's own version as text, the empty string where it has
/// none.
pub fn word() -> String {
    own().map(|v| v.to_string()).unwrap_or_default()
}

// The build script's own reading of the revision, so the tests hold the
// code that the build runs.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../build/revision.rs"]
mod revision;

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::{beside, revision, Version, FILE};

    #[test]
    fn the_build_names_the_compiler_and_the_target() {
        assert!(super::BUILD.starts_with("rustc "), "{}", super::BUILD);
        assert!(super::BUILD.contains(" for "), "{}", super::BUILD);
        assert_eq!(
            super::LINE,
            format!("revision {}, built by {}", super::REVISION, super::BUILD)
        );
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=boom", "-c", "user.email=boom@example.com"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    #[test]
    fn the_revision_given_to_the_build() {
        let checkout = tempfile::tempdir().unwrap();
        git(checkout.path(), &["init", "-q"]);
        git(
            checkout.path(),
            &["commit", "-q", "--allow-empty", "-m", "the first"],
        );
        let head = git(checkout.path(), &["rev-parse", "HEAD"]);
        let given = "0123456789abcdef0123456789abcdef01234567";

        assert_eq!(revision::chosen(Some(given), checkout.path()), given);
        assert_eq!(revision::chosen(Some(""), checkout.path()), head);
        assert_eq!(revision::chosen(None, checkout.path()), head);

        let no_git = tempfile::tempdir().unwrap();
        assert_eq!(revision::chosen(None, no_git.path()), "unknown");
    }

    /// A folder with an executable in it, and `boom.version` beside it
    /// holding `text` where it is given.
    fn package(text: Option<&str>) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let executable = dir.path().join("boom");
        std::fs::write(&executable, b"").unwrap();
        if let Some(text) = text {
            std::fs::write(dir.path().join(FILE), text).unwrap();
        }
        (dir, executable)
    }

    fn v(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn a_version_beside_the_executable() {
        let (_dir, executable) = package(Some("9.8.7\n"));
        assert_eq!(beside(&executable), Some(v(9, 8, 7)));
        let (_dir, executable) = package(Some("9.8.7"));
        assert_eq!(beside(&executable), Some(v(9, 8, 7)));
        assert_eq!(v(9, 8, 7).to_string(), "9.8.7");
    }

    #[test]
    fn no_version() {
        for text in [
            Some("9.8"),
            Some("9.8.7-pre.1"),
            Some("9.8.7\n\n"),
            Some(" 9.8.7"),
            Some("v9.8.7"),
            Some("9.8.7.6"),
            Some(""),
            None,
        ] {
            let (_dir, executable) = package(text);
            assert_eq!(beside(&executable), None, "{text:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn through_a_link() {
        let (_dir, executable) = package(Some("9.8.7\n"));
        let elsewhere = tempfile::tempdir().unwrap();
        let link = elsewhere.path().join("boom");
        std::os::unix::fs::symlink(&executable, &link).unwrap();
        assert_eq!(beside(&link), Some(v(9, 8, 7)));
    }

    #[test]
    fn the_order() {
        let older = Some(v(0, 43, 0));
        let newer = Some(v(0, 44, 0));
        assert!(older < newer);
        assert_eq!(older, Some(v(0, 43, 0)));
        assert!(None < Some(v(0, 1, 0)));
        assert_eq!(None::<Version>, None);
        assert!(Some(v(1, 0, 0)) > Some(v(0, 99, 99)));
        assert!(Some(v(0, 10, 0)) > Some(v(0, 9, 0)));
    }
}
