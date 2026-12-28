//! The repository of a session, named or declared: the one
//! `--repository` names, else the one `BOOM_REPOSITORY` names, which a
//! launcher such as flume sets, else the registered repository whose
//! remote matches a remote of the git repository that holds the working
//! folder, which git itself finds, so a bare clone and a worktree of one
//! answer as any other clone. No file in a repository names it:
//! `.config/boom.toml` is not read.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub use boom_judge::repository::{check_name, remote_form, words};

use crate::judge::Repository;
use crate::Failure;

/// The variable a launcher sets to name the repository of a session.
pub const LAUNCHER: &str = "BOOM_REPOSITORY";

/// Refuses a name from [`LAUNCHER`] that is not kebab case, before any
/// store is opened, so the person sees what to fix.
pub fn check_launcher(launched: Option<&str>) -> Result<(), Failure> {
    launched.map_or(Ok(()), |launched| {
        check_name(launched)
            .map_err(|why| Failure::refused(format!("{LAUNCHER} names {launched:?}: {why}")))
    })
}

/// The variables with which an environment names another repository than
/// the one that holds a folder, such as git's own to a hook that it runs.
const ANOTHER_REPOSITORYS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_CONFIG",
];

/// git's answer to `args` in `folder`, about the repository that holds the
/// folder alone, with its messages in English.
fn git(folder: &Path, args: &[&str]) -> Result<Output, Failure> {
    let mut command = Command::new("git");
    for name in ANOTHER_REPOSITORYS {
        command.env_remove(name);
    }
    command
        .env("LC_ALL", "C")
        .arg("-C")
        .arg(folder)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|why| Failure::NotRun(format!("git did not run: {why}")))
}

/// The failure of a call of git's, in git's words.
fn failed(folder: &Path, output: &Output) -> Failure {
    let words = String::from_utf8_lossy(&output.stderr);
    Failure::NotRun(format!(
        "git could not read the repository of {}: {}",
        folder.display(),
        match words.trim() {
            "" => output.status.to_string(),
            words => words.to_owned(),
        }
    ))
}

/// What `git rev-parse` prints for `args` in `folder`, or none where git
/// finds no repository there.
fn rev_parse(folder: &Path, args: &[&str]) -> Result<Option<Vec<u8>>, Failure> {
    let output = git(folder, &[&["rev-parse"][..], args].concat())?;
    if output.status.success() {
        return Ok(Some(output.stdout));
    }
    if String::from_utf8_lossy(&output.stderr).contains("not a git repository") {
        return Ok(None);
    }
    Err(failed(folder, &output))
}

/// The path of `folder` from the root of its worktree, empty at the root
/// itself. None where git finds no worktree there: outside a repository,
/// in a bare one, or in a git folder.
pub fn in_worktree(folder: &Path) -> Result<Option<String>, Failure> {
    let said = rev_parse(folder, &["--is-inside-work-tree", "--show-prefix"])?;
    Ok(said
        .and_then(|said| String::from_utf8(said).ok())
        .and_then(|said| {
            let prefix = said.strip_prefix("true\n")?;
            Some(
                prefix
                    .trim_end_matches('\n')
                    .trim_end_matches('/')
                    .to_owned(),
            )
        }))
}

/// The folder `<name>.git` that the folder `<name>` holds, where a host
/// keeps its one clone of a repository. git says whether it is one.
fn held_clone(folder: &Path) -> Option<PathBuf> {
    let mut name = folder.file_name()?.to_owned();
    name.push(".git");
    Some(folder.join(name)).filter(|clone| clone.is_dir())
}

/// The remotes of the git repository that holds `cwd`, each as its
/// configuration names it, as git finds that repository: a common clone, a
/// bare one, or a worktree of either. Where no repository holds it, the
/// host's one clone that it holds answers, `<name>/<name>.git`, since
/// flume host launches in the folder `<name>`
/// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository); else none.
/// Where `cwd` is gone, the nearest folder above it answers.
pub fn remotes(cwd: &Path) -> Result<Vec<String>, Failure> {
    let Some(folder) = cwd.ancestors().find(|folder| folder.is_dir()) else {
        return Ok(Vec::new());
    };
    let output = git(
        folder,
        &[
            "config",
            "--local",
            "--includes",
            "-z",
            "--get-regexp",
            r"^remote\..*\.url$",
        ],
    )?;
    match output.status.code() {
        // Each entry is its key, a newline, and its value.
        Some(0) => Ok(String::from_utf8_lossy(&output.stdout)
            .split('\0')
            .filter_map(|entry| entry.split_once('\n'))
            .map(|(_, url)| url.to_owned())
            .collect()),
        // The repository names no remote.
        Some(1) => Ok(Vec::new()),
        // git config says the same of a folder outside a repository and of
        // a repository that git refuses, which git rev-parse tells apart.
        _ => match rev_parse(folder, &["--git-dir"])? {
            None => match held_clone(folder) {
                Some(clone) => remotes(&clone),
                None => Ok(Vec::new()),
            },
            Some(_) => Err(failed(folder, &output)),
        },
    }
}

/// The repository of a session: `named`, refused unless kebab case; else
/// `launcher`, refused unless the store registers it; else the one
/// registered repository whose remote matches a remote of the git
/// repository holding `cwd`, refused where two match; else none.
pub fn find(
    named: Option<&str>,
    launcher: Option<&str>,
    cwd: Option<&Path>,
    registered: &[Repository],
) -> Result<Option<String>, Failure> {
    if let Some(name) = named {
        check_name(name).map_err(Failure::Refused)?;
        return Ok(Some(name.to_owned()));
    }
    if let Some(name) = launcher {
        if !registered.iter().any(|repository| repository.name == name) {
            return Err(Failure::refused(format!(
                "{LAUNCHER} names {name}, a repository this store does not register: register it with boom repo add"
            )));
        }
        return Ok(Some(name.to_owned()));
    }
    let Some(cwd) = cwd else {
        return Ok(None);
    };
    let forms: Vec<String> = remotes(cwd)?
        .iter()
        .filter_map(|remote| remote_form(remote))
        .collect();
    let mut matched: Vec<&str> = registered
        .iter()
        .filter(|repository| forms.contains(&repository.remote))
        .map(|repository| repository.name.as_str())
        .collect();
    matched.dedup();
    match matched.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some((*one).to_owned())),
        several => Err(Failure::refused(format!(
            "this folder's remotes match {}: name one with --repository",
            words(
                &several
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect::<Vec<_>>()
            )
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered(name: &str, remote: &str) -> Repository {
        Repository {
            name: name.to_owned(),
            remote: remote.to_owned(),
            session: true,
            set_by: "ada".to_owned(),
            set_in: 2,
        }
    }

    /// Runs git in `folder` with none of the user's configuration.
    fn git_in(folder: &Path, args: &[&str]) {
        let mut command = Command::new("git");
        for name in ANOTHER_REPOSITORYS {
            command.env_remove(name);
        }
        let output = command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .args(["-c", "user.name=a", "-c", "user.email=a@a"])
            .args(args)
            .current_dir(folder)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    fn git_repository(at: &Path, remotes: &[(&str, &str)]) {
        std::fs::create_dir_all(at).unwrap();
        git_in(at, &["init", "-q"]);
        for (name, url) in remotes {
            git_in(at, &["remote", "add", name, url]);
        }
    }

    const SLUICE: &str = "git@github.com:boomdrivedev/sluice.git";

    /// A common clone in `dir`, `work`, with one commit and the remote
    /// [`SLUICE`]; a bare clone of it, whose folder's name says nothing of
    /// git; and a worktree of the bare clone, apart from it.
    fn clones(dir: &Path) -> [PathBuf; 3] {
        let [work, bare, worktree] = ["work", "kept", "place"].map(|name| dir.join(name));
        git_repository(&work, &[("origin", SLUICE)]);
        git_in(&work, &["commit", "-q", "--allow-empty", "-m", "first"]);
        git_in(dir, &["clone", "-q", "--bare", "work", "kept"]);
        git_in(&bare, &["remote", "set-url", "origin", SLUICE]);
        git_in(&bare, &["worktree", "add", "-q", "-b", "place", "../place"]);
        [work, bare, worktree]
    }

    #[test]
    fn a_remote_of_the_folder_names_its_repository() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("sluice");
        git_repository(
            &repo,
            &[("origin", "git@github.com:boomdrivedev/sluice.git")],
        );
        let deep = repo.join("crates/sluice");
        std::fs::create_dir_all(&deep).unwrap();
        let store = [registered("sluice", "github.com/boomdrivedev/sluice")];
        assert_eq!(
            find(None, None, Some(&deep), &store).unwrap().as_deref(),
            Some("sluice")
        );
        assert_eq!(find(None, None, Some(&deep), &[]).unwrap(), None);
    }

    #[test]
    fn a_common_clone_a_bare_clone_and_its_worktree_answer_alike() {
        let dir = tempfile::tempdir().unwrap();
        let store = [registered("sluice", "github.com/boomdrivedev/sluice")];
        for clone in clones(dir.path()) {
            assert_eq!(remotes(&clone).unwrap(), [SLUICE], "{clone:?}");
            let inside = clone.join("inside");
            std::fs::create_dir(&inside).unwrap();
            for folder in [&clone, &inside, &inside.join("gone")] {
                assert_eq!(
                    find(None, None, Some(folder), &store).unwrap().as_deref(),
                    Some("sluice"),
                    "{folder:?}"
                );
            }
        }
    }

    /// The folder that flume host launches in, with no `.git` in it: it
    /// answers by the bare clone that it holds, and by no folder that is
    /// only named as one
    /// (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository).
    #[test]
    fn the_folder_of_a_hosts_one_clone_answers_by_that_clone() {
        let dir = tempfile::tempdir().unwrap();
        let [_, bare, _] = clones(dir.path());
        let folder = dir.path().join("sluice");
        std::fs::create_dir(&folder).unwrap();
        std::fs::rename(&bare, folder.join("sluice.git")).unwrap();
        assert_eq!(remotes(&folder).unwrap(), [SLUICE]);

        let empty = dir.path().join("flume");
        std::fs::create_dir_all(empty.join("flume.git")).unwrap();
        assert!(remotes(&empty).unwrap().is_empty());
    }

    #[test]
    fn a_folder_outside_a_repository_has_no_remote() {
        let dir = tempfile::tempdir().unwrap();
        assert!(remotes(dir.path()).unwrap().is_empty());
        assert_eq!(in_worktree(dir.path()).unwrap(), None);
    }

    #[test]
    fn a_folder_has_a_path_in_a_worktree_and_none_in_a_bare_clone() {
        let dir = tempfile::tempdir().unwrap();
        let [work, bare, worktree] = clones(dir.path());
        for root in [&work, &worktree] {
            std::fs::create_dir_all(root.join("src/deep")).unwrap();
            assert_eq!(in_worktree(root).unwrap().as_deref(), Some(""));
            assert_eq!(
                in_worktree(&root.join("src/deep")).unwrap().as_deref(),
                Some("src/deep")
            );
        }
        assert_eq!(in_worktree(&bare).unwrap(), None);
    }

    /// A repository that git refuses is told in git's words, not taken for
    /// a folder with no repository.
    #[test]
    fn a_repository_that_git_cannot_read_is_told() {
        let dir = tempfile::tempdir().unwrap();
        git_repository(dir.path(), &[]);
        std::fs::write(dir.path().join(".git/config"), "[core\n").unwrap();
        assert!(matches!(
            remotes(dir.path()),
            Err(Failure::NotRun(why)) if why.contains("git could not read the repository")
        ));
    }

    #[test]
    fn the_order_named_then_launcher_then_remote() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("sluice");
        git_repository(
            &repo,
            &[("origin", "https://github.com/boomdrivedev/sluice")],
        );
        let store = [
            registered("sluice", "github.com/boomdrivedev/sluice"),
            registered("flume", "github.com/boomdrivedev/flume"),
        ];
        let found = |named, launcher| find(named, launcher, Some(&repo), &store).unwrap();
        assert_eq!(
            found(Some("ledger"), Some("flume")).as_deref(),
            Some("ledger")
        );
        assert_eq!(found(None, Some("flume")).as_deref(), Some("flume"));
        assert_eq!(found(None, None).as_deref(), Some("sluice"));
        assert!(matches!(
            find(None, Some("nowhere"), Some(&repo), &store),
            Err(Failure::Refused(why)) if why.contains("BOOM_REPOSITORY names nowhere")
        ));
    }

    #[test]
    fn two_matches_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("both");
        git_repository(
            &repo,
            &[
                ("origin", "https://github.com/boomdrivedev/sluice"),
                ("other", "https://github.com/boomdrivedev/flume"),
            ],
        );
        let store = [
            registered("sluice", "github.com/boomdrivedev/sluice"),
            registered("flume", "github.com/boomdrivedev/flume"),
        ];
        assert!(matches!(
            find(None, None, Some(&repo), &store),
            Err(Failure::Refused(why)) if why.contains("sluice") && why.contains("flume")
        ));
    }

    #[test]
    fn a_declaration_file_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("shop");
        git_repository(&repo, &[]);
        std::fs::create_dir_all(repo.join(".config")).unwrap();
        std::fs::write(repo.join(".config/boom.toml"), "repository = \"shop\"\n").unwrap();
        assert_eq!(find(None, None, Some(&repo), &[]).unwrap(), None);
    }
}
