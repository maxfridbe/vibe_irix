//! Native Rust adaptation of Nic Barker's Clay v0.14 layout algorithm.
//! Altered implementation; not the upstream C library. See LICENSE.md.
//! Coordinates are logical units: DPI, input and painting belong to the host.
#![forbid(unsafe_code)]
mod engine;
mod types;
pub use engine::Layout;
pub use types::*;
mod scroll;
mod text;
pub use scroll::ScrollState;
pub use text::{TextCache, TextMetrics};
