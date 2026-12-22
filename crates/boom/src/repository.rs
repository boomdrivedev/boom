//! The repository of a session, named or declared: the one
//! `--repository` names, else the one `BOOM_REPOSITORY` names, which a
//! launcher such as flume sets, else the registered repository whose
//! remote matches a remote of the git repository that holds the working
//! folder. No file in a repository names it: `.config/boom.toml` is not
//! read.

use std::path::{Path, PathBuf};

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

/// The nearest folder holding `.git`, a file or a folder, from `cwd` up.
pub fn root(cwd: &Path) -> Option<PathBuf> {
    cwd.ancestors()
        .find(|folder| folder.join(".git").exists())
        .map(Path::to_owned)
}

/// The common git folder of the repository at `root`: `.git` itself, or
/// for a worktree the folder its `gitdir` names, followed to its
/// `commondir`.
fn common_git_dir(root: &Path) -> Option<PathBuf> {
    let dot_git = root.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let gitdir = text.trim().strip_prefix("gitdir:")?.trim();
    let gitdir = root.join(gitdir);
    match std::fs::read_to_string(gitdir.join("commondir")) {
        Ok(common) => Some(gitdir.join(common.trim())),
        Err(_) => Some(gitdir),
    }
}

/// The remotes of the git repository that holds `cwd`, each as its
/// configuration names it, read from that repository's `config` with no
/// process started.
pub fn remotes(cwd: &Path) -> Vec<String> {
    let Some(config) = root(cwd)
        .and_then(|root| common_git_dir(&root))
        .and_then(|dir| std::fs::read_to_string(dir.join("config")).ok())
    else {
        return Vec::new();
    };
    let mut in_remote = false;
    let mut found = Vec::new();
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_remote = line.starts_with("[remote ");
            continue;
        }
        if !in_remote {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == "url" {
                found.push(value.trim().trim_matches('"').to_owned());
            }
        }
    }
    found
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
    let forms: Vec<String> = remotes(cwd)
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

    fn git_repository(at: &Path, remotes: &[(&str, &str)]) {
        std::fs::create_dir_all(at.join(".git")).unwrap();
        let mut config = String::from("[core]\n\tbare = false\n");
        for (name, url) in remotes {
            config.push_str(&format!("[remote \"{name}\"]\n\turl = {url}\n\tfetch = +refs/heads/*:refs/remotes/{name}/*\n"));
        }
        std::fs::write(at.join(".git/config"), config).unwrap();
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
    fn a_worktree_reads_its_common_config() {
        let dir = tempfile::tempdir().unwrap();
        let bare = dir.path().join("sluice.git");
        std::fs::create_dir_all(bare.join("worktrees/main")).unwrap();
        std::fs::write(
            bare.join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/boomdrivedev/sluice\n",
        )
        .unwrap();
        std::fs::write(bare.join("worktrees/main/commondir"), "../..\n").unwrap();
        let worktree = dir.path().join("main");
        std::fs::create_dir_all(&worktree).unwrap();
        std::fs::write(
            worktree.join(".git"),
            format!("gitdir: {}\n", bare.join("worktrees/main").display()),
        )
        .unwrap();
        assert_eq!(
            remotes(&worktree),
            vec!["https://github.com/boomdrivedev/sluice".to_owned()]
        );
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
