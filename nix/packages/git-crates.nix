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
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-core-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "weir-attach-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-bounded-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-branch-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-cadence-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-capture-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-decide-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-delivery-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-duration-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-instance-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-policy-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-resident-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-schema-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-sign-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-tree-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
  "weir-words-0.0.0" = {
    rev = "70d0b89d4db2c2aec039d5c0e6114fc7338c1015";
    hash = "sha256-Njf0p09OWrJFxr8W1Rr6kuwm0Jash/VEyOg3To3BHUw=";
  };
}
