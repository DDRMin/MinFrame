use std::{env, fs, path::PathBuf, process::Command};

pub fn main() {
    // mpv uses Windows version helpers before configuring DXGI colour spaces.
    let bin = env!("CARGO_PKG_NAME");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../windows");
    println!("cargo:rerun-if-changed=../windows/minframe.manifest");
    println!("cargo:rustc-link-arg-bin={bin}=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bin={bin}=/MANIFESTINPUT:{}/minframe.manifest",
        dir.display()
    );
    assert_eq!(
        std::env::var("TARGET").as_deref(),
        Ok("x86_64-pc-windows-msvc"),
        "Windows components require x86_64-pc-windows-msvc"
    );
    for asset in ["minframe.rc", "minframe.ico", "playing.ico", "paused.ico"] {
        println!("cargo:rerun-if-changed=../windows/{asset}");
    }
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
    let version = env!("CARGO_PKG_VERSION");
    let numeric = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let status = Command::new(rc)
        .current_dir(dir)
        .arg(format!("/dVERSION_TEXT=\"{version}\""))
        .arg(format!("/dVERSION_NUM={numeric}"))
        .arg(format!("/dFILE_NAME=\"{bin}.exe\""))
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg("minframe.rc")
        .status()
        .expect("run Windows SDK resource compiler");
    assert!(status.success(), "failed to compile MinFrame icon");
    println!("cargo:rustc-link-arg-bin={bin}={}", resource.display());
}
