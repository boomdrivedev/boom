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
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-core-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-macros-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-schema-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "weir-attach-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-bounded-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-branch-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-instance-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-resident-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-schema-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-sign-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
}
