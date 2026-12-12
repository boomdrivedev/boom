## REMOVED Requirements

### Requirement: main's tree names no release

**Reason**: No file of the tree carries a version, not even `0.0.0`
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
**Migration**: `versioning`'s "No manifest names boom's version".
`root:versions` and `check-versions.sh` are removed, and no task checks
the manifests in their place
(`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).

### Requirement: One writer writes a release's version, all or none

**Reason**: No script writes a version into the tree, and no commit
writes one (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
timber writes the version into each package that it packs.
**Migration**: None. `set-version.sh` is removed.

### Requirement: A landing with a new version is released

**Reason**: git-cliff names each version in timber's publish, and
timber tags it
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
boom's own workflow reckons no version.
**Migration**: `versioning`'s "The tree makes no version and no tag".
The run of timber's publish on each landing of main is a later change of
boom's.

### Requirement: A release's tag names a release commit off main

**Reason**: A version's tag names a commit that main landed, and no
commit writes a version
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`). A
release commit holds only git-cliff's outputs, and boom takes none
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).
**Migration**: `versioning`'s "boom takes no release commit". The tags
up to `v0.43.0` stay, and so do their GitHub releases.

### Requirement: A release's binaries run with no Nix

**Reason**: boom's workflow builds no binaries of its own: a version's
bytes are the ones that main's gate tested, which timber packs
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
**Migration**: The archives that main's gate builds for timber to pack
are the later change that runs timber's publish for boom. They stay
cargo's, and run where no Nix is
(`boom-release-binaries-need-no-nix@90e8e9e8b05f`).
