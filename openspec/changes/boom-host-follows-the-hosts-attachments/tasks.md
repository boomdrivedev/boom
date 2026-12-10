No task adds a part of the repository or a file type: the work is in
the crate `boom`. The delta spec's scenario is one test, named by its
scenario, which fails before the fix and passes after it.

## 1. boom host follows the host's attachments

- [x] 1.1 `crates/boom/src/tests/cloud.rs`: the stand-in records the `authorization` of each upgrade of `/sync`, which it answers 404. `crates/boom/src/tests/attachments_followed.rs` proves boom-host's "A host attached again to another cloud" with two stand-ins, and fails while boom host holds each store as it opened. `devenv shell -- sluice exec main -- moon run boom:test` passes
- [x] 1.2 `crates/boom/src/host.rs`: `Accounts::attaching` gives the first `host.toml` that reads and names a drive and the backend it gives, or the words of a file that does not read; `Host::follow_attachments`, at each look of `serve_while`, shuts and opens again each store whose `host.toml` or backend changed, keeps each that does not open again for the next look, and says each move in the log. `devenv shell -- sluice exec main -- moon run boom:typecheck` and `devenv shell -- sluice exec main -- moon run boom:lint` pass

## 2. The pages

- [x] 2.1 `README.md` and `CLAUDE.md` say that boom host follows the host's attachments. `devenv shell -- sluice exec main -- moon run root:terms` passes

## 3. The checks of the change

- [x] 3.1 The checks of the projects that the change touches pass: `devenv shell -- sluice exec main -- moon run boom:format`, `devenv shell -- sluice exec main -- moon run boom:lint`, `devenv shell -- sluice exec main -- moon run boom:typecheck`, `devenv shell -- sluice exec main -- moon run boom:test`, `devenv shell -- sluice exec main -- moon run root:changes` and `devenv shell -- sluice exec main -- moon run root:specs`
