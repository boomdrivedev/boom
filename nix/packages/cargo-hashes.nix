# Each git package of Cargo.lock, by `<name>-<version>`, to the hash of
# fetchgit's tree at the revision Cargo.lock names: LiveStore's crates at
# livestore-contrib's fc59ceea, and weir's at 7660469. A revision moves
# with its hashes, in one commit, and boom and boom-judge-wasm both build
# from them. A hash is the one `nix hash path` gives of `git archive
# <rev>`'s tree, which is the tree fetchgit fetches.
{
  "livestore-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-core-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-macros-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-schema-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-sqlite-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-sync-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "livestore-sync-cf-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  "weir-attach-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  "weir-bounded-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  "weir-instance-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  "weir-resident-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  "weir-schema-0.0.0" = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
}
