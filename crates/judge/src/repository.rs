//! A repository's name, the words for the repositories that a claim
//! binds, and a git remote in its one form.

/// A repository's name is kebab case, by the rule for a claim's name.
pub fn check_name(name: &str) -> Result<(), String> {
    crate::claim::check_name(name).map_err(|_| {
        format!(
            "a repository's name is kebab case, lowercase letters and digits in words joined by single hyphens: {name:?} is not"
        )
    })
}

/// What `repositories` binds, in words: the repositories by name, or the
/// whole system where there are none.
pub fn words(repositories: &[String]) -> String {
    match repositories {
        [] => "the whole system".to_owned(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A remote in its one form: the host in lowercase, then the path, with
/// no scheme, no user, no port and no `.git` at its end. `https://`,
/// `ssh://` and `git@<host>:` forms are read; anything else gives none.
pub fn remote_form(remote: &str) -> Option<String> {
    let remote = remote.trim();
    let (host, path) = if let Some(rest) = remote
        .strip_prefix("https://")
        .or_else(|| remote.strip_prefix("http://"))
        .or_else(|| remote.strip_prefix("ssh://"))
        .or_else(|| remote.strip_prefix("git://"))
    {
        rest.split_once('/')?
    } else if let Some((user_host, path)) = remote.split_once(':') {
        if user_host.contains('/') || path.starts_with("//") {
            return None;
        }
        (user_host, path)
    } else {
        return None;
    };
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = host.split_once(':').map_or(host, |(host, _)| host);
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    if host.is_empty() || path.is_empty() || path.split('/').any(str::is_empty) {
        return None;
    }
    Some(format!("{}/{path}", host.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_forms_give_one_remote() {
        for remote in [
            "git@github.com:boomdrivedev/sluice.git",
            "https://github.com/boomdrivedev/sluice",
            "ssh://git@GitHub.com/boomdrivedev/sluice.git",
            "https://github.com/boomdrivedev/sluice.git/",
        ] {
            assert_eq!(
                remote_form(remote).as_deref(),
                Some("github.com/boomdrivedev/sluice"),
                "{remote}"
            );
        }
        assert_eq!(remote_form("not a remote"), None);
        assert_eq!(remote_form("/srv/git/sluice.git"), None);
    }
}
