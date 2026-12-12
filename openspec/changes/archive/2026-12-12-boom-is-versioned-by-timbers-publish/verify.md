# Verify: boom-is-versioned-by-timbers-publish

The verify stage read `change/boom-is-versioned-by-timbers-publish` at
`ab4f946f`, cut from `bolt/boom-is-released-by-timbers-publish`, on
2026-12-12. The work holds: the checks pass, every task is done, the
change validates strictly, and each requirement and scenario of its
specs is met.

## The checks

`sluice exec bolt/boom-is-released-by-timbers-publish`, with no command,
ran the `check-static` tasks of the projects that the head touches, and
exited 0: 16 tasks passed, and sluice recorded them under their keys for
`ab4f946`.

| project | tasks |
|---|---|
| `boom` | format, lint, typecheck |
| `judge` | format, lint, typecheck |
| `claude-code` | format, lint, typecheck (`plugins/validate.sh` on the plugin) |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck |
| `models` | typecheck |
| `root` | format |

cargo-deny's `no-license-field` warnings for weir's `livestore-*` crates
are warnings of the bolt as it stands, and `licenses ok` ends each read.

## OpenSpec

- `openspec instructions apply --change boom-is-versioned-by-timbers-publish --json`:
  state `all_done`, 17 of 17 tasks done.
- `openspec validate boom-is-versioned-by-timbers-publish --strict`:
  `Change 'boom-is-versioned-by-timbers-publish' is valid`.

## The tasks' own checks

Each of these prints what its task says:

- `git ls-files .github/workflows` prints `.github/workflows/pages.yml`
  alone.
- `git grep -nE 'git-cliff|git tag|refs/tags/|gh release|set-version|check-versions|check-release' -- .github moon.yml '*.sh'`
  prints nothing.
- `git grep -nE '^\[bump\]|tag_pattern|^output' -- cliff.toml` and
  `git ls-files CHANGELOG.md` print nothing.
- `git grep -nE '^version' -- Cargo.toml crates/boom/Cargo.toml crates/judge/Cargo.toml`
  prints nothing, `Cargo.lock` is as the bolt holds it, and gives `boom`
  and `boom-judge` `0.0.0`.
- `git grep -n workspace.package -- flake.nix nix` prints nothing.
- The README's, CLAUDE.md's and the site's greps print nothing.
- `jq -e 'has("version") | not'` on the plugin's manifest and
  `jq -e '[.plugins[] | has("version")] | any | not'` on the
  marketplace print `true`.

## The specs against the work

### versioning (new)

- **No manifest names boom's version.** `Cargo.toml`'s
  `[workspace.package]` holds `edition` and `license`; neither crate
  names `version`; `plugin.json` names none; `Cargo.lock` keeps cargo's
  `0.0.0`. Met.
- **The binary names its revision and its build.** `crates/boom/build.rs`
  and `build/revision.rs` give `BOOM_REVISION` by `chosen` (given, else
  HEAD, else `unknown`) and `BOOM_BUILD` as `<rustc -V> for <TARGET>`;
  `version::LINE` is clap's `version`. `tests::command_line::the_version`
  holds `--version` and `-V`; `version::tests::the_revision_given_to_the_build`
  holds the three revisions. Met.
- **A running boom reads its version beside its executable.**
  `version::beside` canonicalizes the executable and reads `boom.version`
  as three release numbers with one optional newline. Unit tests hold
  `9.8.7`, `9.8`, `9.8.7-pre.1`, no file and a link; the end-to-end
  `mcp::a_boom_reads_its_version_beside_its_executable` holds a copy of
  the built binary with the file, without it, and through a link. No
  variable or argument reads a version. Met.
- **Versions are ordered, and no version is the oldest.** `Version`
  derives `Ord` over major, minor, patch; `Option<Version>` orders `None`
  first. `version::tests::the_order` holds the four comparisons. Met.
- **The tree makes no version and no tag.** `release.yml`,
  `set-version.sh`, `check-versions.sh` and `check-release.sh` are gone;
  `moon.yml` has no `versions` or `release` task. Met.
- **cliff.toml is the template of boom's notes** and **boom takes no
  release commit.** `[changelog]` and `[git]` hold the six groups in
  order, conventional commits alone, `chore` skipped, `Co-Authored-By`
  taken out and each commit's link to boom's repository; no `[bump]`, no
  `tag_pattern`, no `output`, no `CHANGELOG.md`. Met.

### boom-host

- **A command asks boom host where it answers.** `Identity::hello` names
  `version`, `revision` and `build` in the ask and in `hello_or_read`'s
  answer. `Client::greet` gives `Answers` for the same version and
  revision, `Older` where the answer's version is older, `Another`
  otherwise; `Client::connect` asks `end` on `Older` alone, on
  `host.sock`. `tests::host::the_hello`,
  `a_boom_host_of_another_version_ends`, `a_newer_boom_host_runs_on` and
  `a_command_of_no_version_ends_no_boom_host` hold the five scenarios
  against stand-ins. Met.
- **A command opens the store alone where no boom host answers** and **A
  command that holds the store alone answers its reads.** A read on
  `reads.sock` goes through the holder on `Answers` alone and sets
  `ask_holder` false on `Older` or `Another`;
  `tests::store::a_read_waits_for_a_holder_of_another_version` and
  `a_read_waits_for_a_holder_of_another_revision` hold both scenarios.
  Met.
- **A command holds no connection to boom host while a person's key
  signs.** `ended_by_a_newer_version` sends a `hello` of `99.0.0`, and
  `an_accept_commits_where_a_command_of_another_version_ends_boom_host_while_the_key_signs`
  uses it. Met.
- `boom host`'s first line is `host::first_line`, `of no version` where
  there is none; the end-to-end `store` test holds it for the built
  binary.

### command-line

`boom --version` prints `boom revision <revision>, built by <compiler>
for <target>` and no version. Met.

### claude-code-plugin

`plugins/validate.sh` copies the plugin, or the marketplace with each
`./` plugin folder, into a scratch folder under `SLUICE_TMP` or `TMPDIR`,
writes `"version": "0.1.0"` into each copied manifest that names none,
and runs `plugins/claude.sh plugin validate --strict` on the copy.
`claude-code:typecheck` runs it and passed in the checks above;
`root:marketplace` runs it on the root. The tree's manifest and the
marketplace's entry name no version. Met.

### agent-tools

`boom mcp` answers `initialize` with `serverInfo.version` as
`version::word()`, the empty string for no version; `tests::mcp` and the
end-to-end test hold it. Met.

### release-version (removed)

The five removed requirements match the parts that this change takes
away: main's `0.0.0`, the writer, the release of a landing, the release
commit and the workflow's binaries. The requirements of the flake stay
with the sibling change.

## The claims

The design's decision,
`boom-names-no-version-in-its-tree-and-reads-its-version-beside-its-executable@3f4ef425d8b1`,
and the ruling it follows,
`a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`,
are proposed in Boom and wait for a person's accept, as design.md says.
The work does not depart from either.
