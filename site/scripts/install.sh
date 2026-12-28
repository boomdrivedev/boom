#!/bin/sh
# site:install
# (the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix):
# the packages bun.lock locks, installed with no network from bun's cache as
# flume's site/packages.nix builds it, which the devenv shell fetches
# outside the gate's sandbox and gives as BOOM_SITE_PACKAGES
# (flumes-site-installs-its-packages-with-no-network). The store keeps it
# read-only, and bun copies a folder's mode with it, so a package that holds
# a nested node_modules could not take one: bun reads a writable copy, in a
# scratch folder removed after. It runs no package's lifecycle script, as
# packages.nix builds the cache with none: workerd's, which wrangler brings
# for timber's cloudflare_workers, runs `node install.js`, and the gate's
# sandbox holds no node and lets bun write none of its own under /tmp.
# esbuild and workerd each find their platform's binary package without
# theirs.
set -eu

if [ -z "${BOOM_SITE_PACKAGES:-}" ]; then
  echo "site: install: BOOM_SITE_PACKAGES is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/site-install.XXXXXX")
trap 'chmod -R u+w "$scratch" && rm -rf "$scratch"' EXIT
cp -R "$BOOM_SITE_PACKAGES" "$scratch/cache"
chmod -R u+w "$scratch/cache"
bun install --frozen-lockfile --offline --ignore-scripts --cache-dir "$scratch/cache"
