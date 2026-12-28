//! Platform-independent playback contract and configuration.
#![forbid(unsafe_code)]

#[cfg(not(any(
    all(
        target_arch = "x86_64",
        target_os = "windows",
        target_env = "msvc",
        target_abi = ""
    ),
    all(
        target_arch = "x86_64",
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64"
    )
)))]
compile_error!("MinFrame supports only Windows x64 MSVC and future Linux x86_64 GNU");

#[cfg(any(
    target_feature = "avx",
    target_feature = "avx2",
    target_feature = "avx512f"
))]
compile_error!("Keep the x64 baseline. Gate optional SIMD kernels at runtime.");

mod config;
mod playback;
pub use config::*;
pub use playback::*;
pub mod ui;

/// Display facts, populated once on a new media restart.
#[derive(Default, Clone, Debug)]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub transfer: String,
    pub codec: String,
    pub depth: Option<u8>,
    pub fps: Option<f64>,
}
