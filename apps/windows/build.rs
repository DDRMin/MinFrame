fn main() {
    assert_eq!(
        std::env::var("TARGET").as_deref(),
        Ok("x86_64-pc-windows-msvc"),
        "Windows components require x86_64-pc-windows-msvc"
    );
}
