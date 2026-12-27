//! macroquad/audio liên kết với libasound.so, tên chỉ có trong gói -dev. Máy chỉ có bản chạy
//! (libasound.so.2) thì tạo liên kết trong OUT_DIR để khỏi phải cài thêm gói.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(target_os = "linux")]
    for dir in ["/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/usr/lib64", "/usr/lib"] {
        let lib = std::path::Path::new(dir).join("libasound.so.2");
        if lib.exists() && !lib.with_extension("").exists() {
            let out = std::env::var("OUT_DIR").unwrap();
            let _ = std::os::unix::fs::symlink(lib, format!("{out}/libasound.so"));
            println!("cargo:rustc-link-search=native={out}");
            return;
        }
    }
}
