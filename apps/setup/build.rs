#[path = "../windows/build.rs"]
mod resources;

fn main() {
    resources::main();
    println!("cargo:rerun-if-env-changed=MINFRAME_BUNDLE");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("output directory"));
    let bundle = if let Some(path) = std::env::var_os("MINFRAME_BUNDLE") {
        let dir = std::path::PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", dir.display());
        std::fs::read_to_string(dir.join("bundle.rs")).expect("package manifest")
    } else {
        "const REMOVE:bool=false; const ENGINE:&[u8]=&[]; const HASHES:&[(&str,&str)]=&[];".into()
    };
    std::fs::write(output.join("bundle.rs"), bundle).expect("write bundle configuration");
}
