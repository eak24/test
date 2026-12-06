//! bpm-core: the pure-Rust heart of the build project manager. No I/O, no clock, no network:
//! it compiles to WASM for the browser and links into the server/CLI unchanged.
pub mod catalog;
pub mod model;
pub mod negotiate;
pub mod mesh;
pub mod ops;
pub mod plan;
pub mod query;
pub mod quotes;
pub mod schedule;
pub mod scope;
pub mod storage;
pub mod templates;
pub mod util;
