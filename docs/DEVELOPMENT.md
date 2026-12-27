# Development and file map

Use a current PowerShell session with registered Rust, MSVC x64 and SDK tools. If the terminal predates tool installation, reopen it or refresh only the current process PATH. Run from the workspace root. Do not run cargo clean over the original audit directory.

```powershell
.\scripts\environment.ps1
.\scripts\build.ps1
.\scripts\stage.ps1 -Mode debug
cargo run --locked -p minframe -- ".\target\audit\video.mp4"
.\scripts\smoke.ps1 -ProfileName balanced
```

See [dependency setup](DEPENDENCIES.md) for non-default DLL locations. The build script explicitly targets x86_64-pc-windows-msvc and runs the locked equivalents of these checks using the workspace defaults.

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo build --release
```

Use the stock target directory for the scripts. Run smoke separately with a physical display. The optional -VideoOnly switch omits silent AAC. GitHub Actions runs the same compiler probe and build gate on Windows x64 without staging or distributing libmpv. No remote deployment is configured.

## Source inventory

Phase 2 adds apps/windows/minframe.manifest and src/desktop/display.rs, extends the CLI, dispatcher, native bindings and command model, and keeps validation tools under scripts. See [benchmark commands](BENCHMARKING.md#reproduce) for media.py, validate.py, keys.py, benchmark.ps1, summarize.py, cycles.ps1 and sample-player.ps1. The reproducible outputs live in benchmarks/2026-12-27. Read [RENDERING.md](RENDERING.md) and [ADR 003](decisions/003-monitor-and-recovery.md) before changing target colour or session lifetime.

| Location | Files and purpose |
| --- | --- |
| Root | Cargo.toml, Cargo.lock, rust-toolchain.toml, .gitignore, AGENTS.md, README.md |
| .cargo and .github/workflows | config.toml for default target and baseline, windows-x64.yml for CI |
| apps/windows | Cargo.toml, build.rs, src/main.rs, src/desktop.rs, src/desktop/window.rs for CLI, target guard, lifecycle, message handling and composition |
| crates/player-core | Cargo.toml, src/lib.rs, src/config.rs and src/playback.rs for portable contracts and tests |
| crates/mpv-backend | Cargo.toml, build.rs, src/lib.rs, src/loader.rs and src/ffi.rs for target guard, native preflight, client ownership, diagnostics and tests |
| profiles | balanced.toml, performance.toml and battery-saver.toml embedded at compile time |
| scripts | environment.ps1, build.ps1, check-x64.ps1, stage.ps1 and smoke.ps1 |
| docs | ARCHITECTURE, REQUIREMENTS, ROADMAP, ENVIRONMENT, BENCHMARKING, DEPENDENCIES, DEVELOPMENT and STATUS Markdown files plus decisions/001-native-loading.md and decisions/002-composition.md |

Unit tests live next to the code. Reserve separate asset, benchmark, packaging and platform crates for concrete consumers. Read [status](STATUS.md) before new work. Record material design changes in an ADR with alternatives and evidence.
