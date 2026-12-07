//! Boom's judge: the reading of each entry of a drive's boom store, each
//! event held to boom's store schema, the signature check, the store's
//! tables and the materializer, which gives the statements that change
//! the tables for each event, reading the tables before it through its
//! host (booms-judge-is-one-crate-that-the-page-runs-as-webassembly).
//!
//! The crate holds no SQLite, no runtime and no network, so it builds
//! for the machine, where boom runs it, and as a WebAssembly module for
//! a JavaScript host, from the same source.
