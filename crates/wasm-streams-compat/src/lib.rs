//! TODO: remove this crate, and its `[patch.crates-io]` entry in the root
//! `Cargo.toml`, when Dioxus 0.8 launches: it uses `wasm-streams` 0.5 itself.
//!
//! Dioxus 0.7 depends on `wasm-streams` 0.4, and `reqwest` 0.13 (via `hub-api`)
//! on 0.5. Linking both makes `wasm-bindgen` fail, since each one exports
//! `IntoUnderlyingByteSource`. The public API is the same in 0.4.2 and 0.5.0,
//! so this stands in for 0.4 and re-exports 0.5.

pub use upstream::*;
