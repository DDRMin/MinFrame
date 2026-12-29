use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    // mpv uses Windows version helpers before configuring DXGI colour spaces.
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("Cargo manifest directory");
    println!("cargo:rerun-if-changed=minframe.manifest");
    println!("cargo:rustc-link-arg-bin=minframe=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bin=minframe=/MANIFESTINPUT:{dir}/minframe.manifest");
    assert_eq!(
        std::env::var("TARGET").as_deref(),
        Ok("x86_64-pc-windows-msvc"),
        "Windows components require x86_64-pc-windows-msvc"
    );
    println!("cargo:rerun-if-changed=minframe.rc");
    println!("cargo:rerun-if-changed=minframe.ico");
    println!("cargo:rerun-if-changed=playing.ico");
    println!("cargo:rerun-if-changed=paused.ico");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    let sdk = env::var_os("WindowsSdkDir")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("ProgramFiles(x86)").expect("Windows Program Files"))
                .join(r"Windows Kits\10")
        });
    let rc = fs::read_dir(sdk.join("bin"))
        .expect("Install the Windows SDK or set WindowsSdkDir")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("10.0."))
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .expect("Windows SDK x64 resource compiler not found");
    let resource =
        PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory")).join("minframe.res");
    let status = Command::new(rc)
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg("minframe.rc")
        .status()
        .expect("run Windows SDK resource compiler");
    assert!(status.success(), "failed to compile MinFrame icon");
    println!("cargo:rustc-link-arg-bin=minframe={}", resource.display());
}
