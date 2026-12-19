pub mod peer;

pub fn scripts() -> std::path::PathBuf {
    let installed = std::env::current_exe()
        .expect("Lokasi host")
        .with_file_name("scripts");
    if installed.is_dir() {
        installed
    } else {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts")
    }
}
