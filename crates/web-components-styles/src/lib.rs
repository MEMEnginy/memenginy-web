use std::{
    fs, io,
    path::Path,
};

pub const STYLES_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/styles");

/// Copies component SCSS files into `out_dir/components` and registers them
/// with Cargo's rerun-if-changed tracking.
pub fn export_styles(out_dir: &Path) -> io::Result<()> {
    println!("cargo::rerun-if-changed={STYLES_DIR}");
    let src = Path::new(STYLES_DIR).join("components");
    let dst = out_dir.join("components");
    copy_dir(&src, &dst)
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
