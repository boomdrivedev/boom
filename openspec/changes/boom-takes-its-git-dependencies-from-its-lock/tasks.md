## 1. The git crates with their revisions

- [ ] 1.1 `nix/packages/cargo-hashes.nix` moves to `nix/packages/git-crates.nix`, each git crate of `Cargo.lock` by `<name>-<version>` to `{ rev; hash; }`, `rev` the revision that `Cargo.lock` names. `nix/packages/boom.nix` and `nix/packages/boom-judge-wasm.nix` take `outputHashes` from each entry's `hash`. `devenv shell -- moon run nix:typecheck` passes

## 2. sluice's check in the gate

- [ ] 2.1 `devenv.yaml` takes sluice's tree at `v0.122.0` as the input `sluice`, with `flake: false`, and `devenv.lock` locks it. `devenv.nix` gives `BOOM_GIT_TREES`, the JSON of sluice's `nix/git-trees.nix` on boom's `Cargo.lock`, and `BOOM_GIT_CRATES_CHECK`, the path of sluice's `nix/tests/git-crates.nix`. `nix/check.sh` fails with one line where either is not set. `devenv shell -- moon run nix:typecheck` passes
- [ ] 2.2 `nix/tests/typecheck.nix` has the case "Each git crate's hash is its tree's", which calls sluice's check on `Cargo.lock`, `nix/packages/git-crates.nix` and the trees. `devenv shell -- moon run nix:typecheck` passes, and fails on a copy of the tree where one entry's revision is not the lock's, and on one where one entry's hash is another's, each with a line that names the crate

## 3. The gate

- [ ] 3.1 Run `nix:lint`, `nix:typecheck`, `nix:test`, `root:format`, `root:specs` and `root:changes` through `sluice exec main`
