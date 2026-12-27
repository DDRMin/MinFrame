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
}
