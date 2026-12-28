//! The name of the program's build: the tree id of its checkout, its
//! compiler and its target, as weir's crate gives them to each tool
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The paths are all that a build by cargo reads of the tree. The component
//! `boom` in `.config/timber.toml` holds more: the flake's files, the
//! plugin and the marketplace, which cargo does not read.

fn main() {
    weir_git_tree::stamp(
        "BOOM",
        &[
            ".prototools",
            "Cargo.lock",
            "Cargo.toml",
            "crates",
            "rust-toolchain.toml",
        ],
    );
}
