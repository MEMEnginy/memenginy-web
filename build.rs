//! Genera la llista de logos de patrocinadors.
//!
//! `asset!` només accepta literals, així que no es pot recórrer una carpeta
//! en temps de compilació des del codi normal. Aquest script fa el recorregut
//! i escriu a `$OUT_DIR/sponsors.rs` un `asset!` per cada logo trobat a
//! `assets/2026/sponsors/<categoria>/*`. Cada subcarpeta és una categoria
//! (`platinum`, `gold`, `silver`, `bronce`, o qualsevol altra que s'hi afegeixi).

use std::{
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

/// Carpeta d'arrel (relativa al projecte i a la ruta dels `asset!`).
const SPONSORS_DIR: &str = "assets/2026/sponsors";
const IMAGE_EXTENSIONS: &[&str] = &["svg", "png", "jpg", "jpeg", "webp", "avif", "gif"];

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let root = manifest_dir.join(SPONSORS_DIR);

    // Cargo mira tot l'arbre d'un directori: afegir, treure o canviar un logo
    // (o una categoria) torna a executar aquest script.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", root.display());

    let mut out = String::from("// @generated per build.rs; no editar.\n\n");
    out.push_str("pub const SPONSOR_CATEGORIES: &[SponsorCategory] = &[\n");

    for category in sorted_entries(&root).into_iter().filter(|p| p.is_dir()) {
        let Some(category_name) = category.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if category_name.starts_with('.') {
            continue;
        }

        writeln!(out, "    SponsorCategory {{\n        name: {category_name:?},\n        logos: &[").unwrap();
        for file in sorted_entries(&category).into_iter().filter(|p| is_image(p)) {
            let (Some(file_name), Some(stem)) = (
                file.file_name().and_then(|n| n.to_str()),
                file.file_stem().and_then(|n| n.to_str()),
            ) else {
                println!("cargo:warning=nom de fitxer no UTF-8 ignorat: {}", file.display());
                continue;
            };
            let asset_path = format!("/{SPONSORS_DIR}/{category_name}/{file_name}");
            let name = display_name(stem);
            writeln!(
                out,
                "            Sponsor {{ name: {name:?}, src: asset!({asset_path:?}) }},"
            )
            .unwrap();
        }
        out.push_str("        ],\n    },\n");
    }

    out.push_str("];\n");
    fs::write(out_dir.join("sponsors.rs"), out).expect("write sponsors.rs");
}

/// Entrades d'un directori ordenades per nom (buit si no existeix). Per
/// controlar l'ordre dels logos n'hi ha prou amb prefixar els fitxers:
/// `01-acme.svg`, `02-globex.svg`...
fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    entries
}

fn is_image(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| IMAGE_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// Text alternatiu a partir del nom del fitxer: treu el prefix d'ordre
/// (`01-`) i canvia `-` i `_` per espais. `01-ntt-data.svg` → `ntt data`.
fn display_name(stem: &str) -> String {
    let digits = stem.chars().take_while(|c| c.is_ascii_digit()).count();
    let rest = &stem[digits..];
    let unprefixed = match rest.chars().next() {
        Some('-' | '_' | ' ') if digits > 0 => rest.trim_start_matches(['-', '_', ' ']),
        _ => stem,
    };
    let name = unprefixed.replace(['-', '_'], " ");
    if name.trim().is_empty() { stem.to_string() } else { name }
}
