## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). boom's tree
holds the MIT license alone, under a copyright line that names
agentplot, which is not a legal person
(`each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`). A
contribution comes in with a Developer Certificate of Origin sign-off
(`a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`), and no
page of boom's says so. And no gate reads the licenses of the crates
that boom's build takes, so a crate under GPL-3.0, or a crate with no
license, could bind boom's license unseen
(`a-tools-dependencies-leave-its-license-free@76620f367e51`).

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, with the line `Copyright (c) 2026
  MadSwan LLC`, 2026 the year of the tree's first commit, and
  `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache
  Software Foundation gives it.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which both crates take; the `meta.license` of each package
  of the flake, `boom`, `boom-judge-wasm` and `boom-claude-plugin`, with
  `mit` and `asl20`; the site's `package.json`; and the plugin's
  `plugin.json`.
- The README's license section names the two licenses and MadSwan LLC,
  and `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1
  and `git commit -s`.
- cargo-deny, which the gates may use
  (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`), reads
  the license of each crate that boom's build resolves, for every
  target and every feature, against the list that `deny.toml` holds.
  `boom:lint` reads boom's crates, and `judge:lint` the judge's, so the
  gate fails a crate whose license is not on the list, or which has
  none. devenv.nix pins cargo-deny, and `root:toolchain` holds it to its
  pin (`tools-at-their-pinned-versions@274efe1244ff`).
- LiveStore's crates, from afterthought/livestore-contrib, name no
  license in their manifests. Their repository's `LICENSE` is
  Apache-2.0, and `deny.toml` clarifies each by that file.

## Capabilities

### New Capabilities

- `dependency-licenses`: the gate fails a crate of boom's build whose
  license would bind boom's.

### Modified Capabilities

None.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`.
- `Cargo.toml`, `crates/boom/Cargo.toml`, `crates/judge/Cargo.toml`,
  `nix/packages/boom.nix`, `nix/packages/boom-judge-wasm.nix`,
  `nix/packages/claude-plugin.nix`, `site/package.json`,
  `plugins/claude-code/.claude-plugin/plugin.json`.
- `deny.toml`, `crates/boom/moon.yml`, `crates/judge/moon.yml`,
  `devenv.nix`, `check-toolchain.sh`, `moon.yml`, `treefmt.nix`.
- No change to boom, its judge or its plugin's behavior.
- The check reads the crates alone. The site's packages build its pages
  and are not part of boom's binary, its module or its plugin; Mermaid's
  script, which boom's binary holds, keeps its MIT license beside it.
