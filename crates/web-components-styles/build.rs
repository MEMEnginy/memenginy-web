use std::{
    env,
    error::Error,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut styles = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    styles.push("styles");
    println!("cargo::rerun-if-changed={}", styles.display());

    let mut out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    out.push("css_artifacts");

    let common_files = web_styles_common::export_styles(&out)?;

    let mut entries: Vec<_> = fs::read_dir(&styles)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    let mut main_scss = String::new();
    for name in common_files {
        writeln!(main_scss, "@use \"./{name}\";")?;
    }
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let target = out.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir(&path, &target)?;
        } else {
            fs::copy(&path, &target)?;
        }
        writeln!(main_scss, "@use \"./{}\";", name.to_string_lossy())?;
    }

    fs::write(out.join("main.scss"), main_scss)?;
    Ok(())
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
