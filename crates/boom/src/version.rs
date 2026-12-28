//! What the program says of itself: the version that its installer wrote
//! beside it, then the tree id of the files that it was built from and the
//! build that made it, which name no version and no commit
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The program, the crate `boom-program`, gives the tree and the build as
//! it starts.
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

/// The name of a build whose program gave none, such as a test's.
const UNKNOWN: &str = "unknown";

/// What the program was built from and by.
struct Program {
    tree: String,
    build: String,
}

impl Program {
    fn of(tree: &str, build: &str) -> Program {
        Program {
            tree: tree.to_owned(),
            build: build.to_owned(),
        }
    }

    /// The words of `boom --version` after the name, for the program
    /// installed as `version` where that is known.
    fn line(&self, version: Option<&Version>) -> String {
        let Program { tree, build } = self;
        match version {
            Some(version) => format!("{version}, tree {tree}, built by {build}"),
            None => format!("tree {tree}, built by {build}"),
        }
    }
}

static PROGRAM: OnceLock<Program> = OnceLock::new();

/// Names the program that this process runs, by the tree id of its files
/// and by its build. The program calls it one time, as it starts, so its
/// own crate alone holds the id, and a commit compiles this one no more. A
/// later call changes nothing.
pub fn of_program(tree: &str, build: &str) {
    let _ = PROGRAM.set(Program::of(tree, build));
}

fn program() -> &'static Program {
    static UNNAMED: OnceLock<Program> = OnceLock::new();
    PROGRAM
        .get()
        .unwrap_or_else(|| UNNAMED.get_or_init(|| Program::of(UNKNOWN, UNKNOWN)))
}

/// The tree id of the files that the program was built from, `unknown`
/// where its build had none to name.
pub fn tree() -> &'static str {
    &program().tree
}

/// The build that made the program: the compiler and the target.
pub fn build() -> &'static str {
    &program().build
}

/// What `boom --version` prints after the name: this process's own version
/// where it has one, then the tree and the build, as timber's program
/// prints them for itself.
pub fn line() -> &'static str {
    static LINE: OnceLock<String> = OnceLock::new();
    LINE.get_or_init(|| program().line(own().as_ref()))
}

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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{beside, Program, Version, FILE};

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

    /// The words of `boom --version` for a package whose `boom.version`
    /// holds a version, a prerelease among them, is absent, or holds none.
    #[test]
    fn the_line() {
        let program = Program::of("4b825dc6", "rustc 1.99.1 for aarch64-apple-darwin");
        let unversioned = "tree 4b825dc6, built by rustc 1.99.1 for aarch64-apple-darwin";
        for (text, line) in [
            (Some("0.48.1\n"), format!("0.48.1, {unversioned}")),
            (
                Some("0.45.3-pre.2\n"),
                format!("0.45.3-pre.2, {unversioned}"),
            ),
            (None, unversioned.to_owned()),
            (Some("dev\n"), unversioned.to_owned()),
        ] {
            let (_dir, executable) = package(text);
            assert_eq!(program.line(beside(&executable).as_ref()), line, "{text:?}");
        }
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
