use std::{
    fs, io,
    path::Path,
};

pub const STYLES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/styles");

/// Copies all common SCSS files into `out_dir` and registers them with Cargo's
/// rerun-if-changed tracking.
pub fn export_styles(out_dir: &Path) -> io::Result<Vec<String>> {
    println!("cargo::rerun-if-changed={STYLES_DIR}");
    fs::create_dir_all(out_dir)?;

    let mut entries: Vec<_> = fs::read_dir(STYLES_DIR)?.collect::<io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());

    let mut names = Vec::with_capacity(entries.len());
    for entry in entries {
        let path = entry.path();
        if path.is_file() {
            let file_name = entry.file_name();
            fs::copy(&path, out_dir.join(&file_name))?;
            names.push(file_name.to_string_lossy().into_owned());
        }
    }
    Ok(names)
}
