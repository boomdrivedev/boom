# boom's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which boom and boom-judge-wasm fetch it by. The
# flake takes each one from the revision Cargo.lock names, and a revision
# moves with its hash, in one commit
# (a-tools-flake-takes-each-git-dependency-from-its-lock). nix:typecheck
# fails where a git package has no entry, an entry is of no git package,
# an entry's revision is not Cargo.lock's, or its hash is not the hash of
# the tree the devenv shell fetched at that revision, by sluice's check
# (BOOM_GIT_CRATES_CHECK), and the failure says how to take the hash:
# `nix hash path <tree>`.
{
  "livestore-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-core-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "weir-attach-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-bounded-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-branch-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-cadence-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-capture-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-delivery-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-duration-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-instance-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-policy-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-resident-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-schema-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-sign-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-tree-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
}
