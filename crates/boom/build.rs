//! What the binary says of itself, in place of any version: the revision
//! it was built from and the build that made it
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`). The flake gives the
//! revision as BOOM_REVISION, since a nix build has no `.git`; a cargo
//! build in a checkout reads git's HEAD, and runs again whenever HEAD or
//! the branch it names moves, so no two builds of one commit stamp two
//! revisions. This is timber's build script, for boom.

use std::path::Path;
use std::process::Command;

#[path = "build/revision.rs"]
mod revision;

fn main() {
    let checkout = Path::new(".");
    let given = std::env::var("BOOM_REVISION").ok();
    let revision = revision::chosen(given.as_deref(), checkout);
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compiler = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-env=BOOM_REVISION={revision}");
    println!("cargo:rustc-env=BOOM_BUILD={compiler} for {target}");
    println!("cargo:rerun-if-env-changed=BOOM_REVISION");
    for path in revision::watched(checkout) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
