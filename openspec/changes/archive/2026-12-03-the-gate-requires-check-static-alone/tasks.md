# Tasks

## 1. The gate requires check-static alone

- [x] 1.1 Tag `boom:format`, `boom:lint`, `boom:typecheck`, `claude-code:format`, `claude-code:lint`, `claude-code:typecheck`, `nix:lint`, `nix:typecheck`, `site:format`, `site:lint`, `site:typecheck`, `models:typecheck` and `root:format` `check-static` beside `check-fast`. Check: `moon query tasks --tags check-static` lists those thirteen tasks and no other, and `devenv shell -- moon run :#check-static` passes.
- [x] 1.2 `.config/sluice.toml` requires `"#check-static"` alone of `bolt/*` and `main`, nothing else moving, with a comment that quotes the user's word. Check: `root:format` passes.
- [x] 1.3 `.moon/workspace.yml`'s comment, CLAUDE.md's table of layers, the README, `check-terms.sh`'s header and `openspec/config.yaml` say that the gate requires `check-static` alone and that the layer is run by hand. Check: `root:format` and `root:terms` pass.

## 2. The terms task

- [x] 2.1 The requirement that a gate task runs `boom terms check` on the files that a change touches says the terms task, `root:terms`, instead. Check: `root:specs` and `root:changes` pass, and `boom:test` proves the requirement's scenarios in `crates/boom/tests/end_to_end/terms.rs`.
