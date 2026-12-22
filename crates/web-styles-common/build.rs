use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let mut styles = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    styles.push("styles");
    println!("cargo::rerun-if-changed={}", styles.display());

    let mut out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    out.push("css_artifacts");
    fs::create_dir_all(&out)?;

    let mut entries: Vec<_> = fs::read_dir(styles)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        if path.is_file() {
            fs::copy(&path, out.join(entry.file_name()))?;
        }
    }
    Ok(())
}
