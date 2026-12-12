//! What the binary says of itself: the revision it was built from and the
//! build that made it, and no version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`). `build.rs` gives
//! both to the crate.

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

    use super::revision;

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
}
