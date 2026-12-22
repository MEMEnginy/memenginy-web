use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let styles = manifest_dir.join("styles");
    println!("cargo::rerun-if-changed={}", styles.display());

    // `dioxus::prelude::asset!` requires the asset path to reside inside
    // `CARGO_MANIFEST_DIR`, so assemble the SCSS tree in `.generated/`.
    let out = manifest_dir.join(".generated");
    fs::create_dir_all(&out)?;

    web_styles_common::export_styles(&out)?;
    web_components_styles::export_styles(&out)?;

    let mut entries: Vec<_> = fs::read_dir(&styles)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    let mut main_scss = String::new();
    for entry in entries {
        let path = entry.path();
        if path.is_file() {
            let file_name = entry.file_name();
            let dst = out.join(&file_name);
            let contents = fs::read(&path)?;
            if fs::read(&dst).ok().as_deref() != Some(contents.as_slice()) {
                fs::write(&dst, contents)?;
            }
            main_scss.push_str(&format!("@use \"./{}\";\n", file_name.to_string_lossy()));
        }
    }

    let main_scss_path = out.join("main.scss");
    if fs::read(&main_scss_path).ok().as_deref() != Some(main_scss.as_bytes()) {
        fs::write(&main_scss_path, main_scss)?;
    }

    Ok(())
}
