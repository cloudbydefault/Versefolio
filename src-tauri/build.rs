fn main() {
    println!("cargo:rerun-if-changed=gen/build_provenance.json");
    println!("cargo:rerun-if-changed=../dist/index.html");
    if let Ok(dir) = std::fs::read_dir("../dist/assets") {
        for entry in dir.flatten() {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }
    tauri_build::build()
}
