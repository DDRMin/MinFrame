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
