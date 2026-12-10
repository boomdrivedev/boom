## ADDED Requirements

### Requirement: The flake takes each git crate from the lock's revision

boom's flake SHALL fetch each git crate at the revision that `Cargo.lock` names, by the hash that `nix/packages/git-crates.nix` holds beside that revision. The gate SHALL hold each entry to the lock and each hash to the crate's tree at that revision with sluice's check, fetching and building nothing, so a moved pin fails in the change that moves it.

#### Scenario: Each git crate's hash is its tree's

- **WHEN** `nix:typecheck` runs sluice's check on `Cargo.lock`, `nix/packages/git-crates.nix` and the trees that the devenv shell fetched
- **THEN** each git crate has an entry, each entry is of a git crate, each entry's revision is the lock's, and each hash is that of the crate's tree at that revision

#### Scenario: A moved pin and a hash left behind

- **WHEN** `Cargo.lock` names a revision of a git crate that is not the revision of its entry, or an entry's hash is not its tree's
- **THEN** `nix:typecheck` fails with a line that names the crate, and for a hash, the command that gives the tree's hash
