//! Windows adapter for the pinned libmpv C API.
mod ffi;
mod loader;
mod seek;

pub use ffi::{Output, Player};
