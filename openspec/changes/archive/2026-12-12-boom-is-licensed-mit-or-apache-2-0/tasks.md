## 1. The licenses and the manifests

- [x] 1.1 `LICENSE` moves to `LICENSE-MIT`, whose copyright line reads `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, byte for byte as the Apache Software Foundation gives it; `treefmt.nix` excludes both by name. `devenv shell -- moon run root:format` passes
- [x] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, and both crates take it with `license.workspace = true`; the `meta.license` of `boom`, `boom-judge-wasm` and `boom-claude-plugin` lists `lib.licenses.mit` and `lib.licenses.asl20`; `site/package.json` and the plugin's `plugin.json` state `MIT OR Apache-2.0`. `devenv shell -- moon run boom:typecheck judge:typecheck nix:lint nix:typecheck claude-code:typecheck root:marketplace root:versions` passes

## 2. The licenses of boom's crates

- [x] 2.1 devenv.nix puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build, and `check-toolchain.sh` holds it to that version. `devenv shell -- moon run root:toolchain` passes
- [x] 2.2 `deny.toml` lists the licenses that leave boom free, reads every target and every feature, and clarifies each of LiveStore's crates to Apache-2.0 by its repository's `LICENSE`; `boom:lint` and `judge:lint` run `cargo deny --offline --locked check licenses` from their crate, with `deny.toml` among their inputs. `devenv shell -- moon run boom:lint judge:lint` passes, and fails with a copy of `deny.toml` that lists no `ISC`

## 3. The gate

- [x] 3.1 Run `boom:lint`, `judge:lint`, `boom:typecheck`, `judge:typecheck`, `nix:lint`, `nix:typecheck`, `claude-code:typecheck`, `root:format`, `root:toolchain`, `root:marketplace`, `root:versions`, `root:specs` and `root:changes` through `sluice exec main`
