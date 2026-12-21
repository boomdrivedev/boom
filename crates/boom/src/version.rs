//! What the binary says of itself: the revision it was built from and the
//! build that made it, and no version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`). `build.rs` gives
//! both to the crate.
//!
//! A running boom reads its version from the package that installed it,
//! the file `boom.version` beside its executable, and has none where the
//! package names none
//! (`a-tool-reads-its-version-from-the-package-that-installed-it`). The
//! version is weir-resident's: a SemVer version with no build metadata, a
//! prerelease among them, ordered by SemVer precedence, and no version
//! older than every version, so boom keeps no reading and no order of its
//! own (`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`).

use std::path::Path;
use std::sync::OnceLock;

pub use weir_resident::version::Version;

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

/// The version that `boom.version` in the folder of `executable`, found
/// through every link, names: one line of a SemVer version with no build
/// metadata, a newline after it allowed, as weir-resident reads it. None
/// where the file is absent or holds anything else.
pub fn beside(executable: &Path) -> Option<Version> {
    let real = std::fs::canonicalize(executable).ok()?;
    let text = std::fs::read_to_string(real.parent()?.join(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}

/// This process's own version, read once beside its executable.
pub fn own() -> Option<Version> {
    static OWN: OnceLock<Option<Version>> = OnceLock::new();
    OWN.get_or_init(|| std::env::current_exe().ok().and_then(|exe| beside(&exe)))
        .clone()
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

    /// The version that `text` writes.
    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    /// A Version beside the binary, and a prerelease beside it: one line,
    /// a newline after it allowed, which reads back as it was written.
    #[test]
    fn a_version_beside_the_executable() {
        let (_dir, executable) = package(Some("9.8.7\n"));
        assert_eq!(beside(&executable), Some(Version::new(9, 8, 7)));
        let (_dir, executable) = package(Some("9.8.7"));
        assert_eq!(beside(&executable), Some(Version::new(9, 8, 7)));
        assert_eq!(Version::new(9, 8, 7).to_string(), "9.8.7");
        let (_dir, executable) = package(Some("0.45.3-pre.2\n"));
        let read = beside(&executable).unwrap();
        assert_eq!(read, v("0.45.3-pre.2"));
        assert_eq!(read.to_string(), "0.45.3-pre.2");
    }

    /// No version: the file is absent, or holds what is no SemVer version
    /// with no build metadata on one line.
    #[test]
    fn no_version() {
        for text in [
            Some("9.8"),
            Some("v9.8.7"),
            Some("9.8.7+build.1"),
            Some("09.8.7"),
            Some("9.8.7\n\n"),
            Some(" 9.8.7"),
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
        assert_eq!(beside(&link), Some(Version::new(9, 8, 7)));
    }

    /// The order: release numbers major first, and no version older than
    /// every version and of one age with no version.
    #[test]
    fn the_order() {
        let older = Some(v("0.43.0"));
        let newer = Some(v("0.44.0"));
        assert!(older < newer);
        assert_eq!(older, Some(v("0.43.0")));
        assert!(None < Some(v("0.1.0")));
        assert_eq!(None::<Version>, None);
        assert!(Some(v("1.0.0")) > Some(v("0.99.99")));
        assert!(Some(v("0.10.0")) > Some(v("0.9.0")));
    }

    /// A prerelease lies below its release and above the release before
    /// it, and its numbers order as numbers: a bolt's prerelease lies
    /// between main's last release and the coming one
    /// (a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
    #[test]
    fn a_prerelease() {
        let pre = v("0.45.3-pre.2");
        assert!(pre > v("0.45.2"));
        assert!(pre < v("0.45.3"));
        assert!(pre < v("0.45.3-pre.10"));
        let bolt = v("0.31.0-bolt.flume-reads-its-store.2");
        assert!(bolt > v("0.30.2"));
        assert!(bolt < v("0.31.0"));
    }

    /// The table of cases that the flake's withVersion is held to,
    /// `nix/tests/versions.toml`: each case's text and whether it is a
    /// version.
    #[derive(serde::Deserialize)]
    struct Cases {
        cases: Vec<Case>,
    }

    #[derive(serde::Deserialize)]
    struct Case {
        text: String,
        version: bool,
    }

    /// boom reads as a version exactly the texts that the flake's table
    /// marks a version, in `boom.version` beside its executable, so the
    /// flake's withVersion takes what a running boom reads
    /// (a-tool-reads-its-version-from-the-package-that-installed-it).
    #[test]
    fn the_flakes_cases_are_what_boom_reads() {
        let table = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/versions.toml");
        let cases: Cases = toml::from_str(&std::fs::read_to_string(&table).unwrap()).unwrap();
        assert!(cases.cases.iter().any(|case| case.version));
        assert!(cases.cases.iter().any(|case| !case.version));
        for case in &cases.cases {
            assert_eq!(
                Version::parse(&case.text).is_some(),
                case.version,
                "{:?}",
                case.text
            );
            let (_dir, executable) = package(Some(&format!("{}\n", case.text)));
            assert_eq!(
                beside(&executable).is_some(),
                case.version,
                "{:?}",
                case.text
            );
        }
    }
}
