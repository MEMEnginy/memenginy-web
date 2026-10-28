//! Genera les llistes d'imatges que el codi no pot recórrer en temps de
//! compilació.
//!
//! `asset!` només accepta literals, així que no es pot recórrer una carpeta
//! des del codi normal. Aquest script fa el recorregut i escriu a `$OUT_DIR`:
//!
//! * `sponsors.rs`: un `asset!` per cada logo trobat a
//!   `assets/2026/sponsors/<categoria>/*`. Cada subcarpeta és una categoria
//!   (`platinum`, `gold`, `silver`, `bronce`, o qualsevol altra que s'hi afegeixi).
//! * `gallery.rs`: un `(nom, asset!(..), amplada, alçada)` per cada imatge de
//!   les carpetes de `GALLERY_DIRS` (p. ex. `assets/lescola/*`), per al
//!   component `Gallery`, que les converteix en `AlbumPhoto`. La mida en
//!   píxels es llegeix de la capçalera del fitxer (vegeu `image_size`) perquè
//!   el collage sàpiga si cada foto és horitzontal, vertical o panoràmica
//!   sense haver-la de carregar.
//! * `news_assets.rs`: `NEWS_ASSETS`, una llista global d'`Asset` amb tots els
//!   fitxers (imatges, vídeos...) de `assets/news`, recorreguts de forma
//!   recursiva. Les novetats (`content/news/*.md`) no n'esmenten mai la ruta:
//!   el `front matter` hi fa referència amb l'índex dins d'aquesta llista.

use std::{
    cmp::Ordering,
    env,
    fmt::Write as _,
    fs,
    iter::Peekable,
    path::{Path, PathBuf},
    str::Chars,
};

/// Carpeta d'arrel (relativa al projecte i a la ruta dels `asset!`).
const SPONSORS_DIR: &str = "assets/2026/sponsors";
/// Carpetes (relatives al projecte i a la ruta dels `asset!`) que són una
/// galeria d'imatges. Es passa a `Gallery` la ruta sense el prefix `assets/`
/// (`lescola`).
const GALLERY_DIRS: &[&str] = &["assets/lescola"];
/// Carpeta (relativa al projecte i a la ruta dels `asset!`) amb els recursos
/// de les novetats. Es recorre de forma recursiva.
const NEWS_ASSETS_DIR: &str = "assets/news";
const IMAGE_EXTENSIONS: &[&str] = &["svg", "png", "jpg", "jpeg", "webp", "avif", "gif"];

fn main() {
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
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

        writeln!(
            out,
            "    SponsorCategory {{\n        name: {category_name:?},\n        logos: &["
        )
        .unwrap();
        for file in sorted_entries(&category)
            .into_iter()
            .filter(|p| is_image(p))
        {
            let (Some(file_name), Some(stem)) = (
                file.file_name().and_then(|n| n.to_str()),
                file.file_stem().and_then(|n| n.to_str()),
            ) else {
                println!(
                    "cargo:warning=nom de fitxer no UTF-8 ignorat: {}",
                    file.display()
                );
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

    generate_galleries(&manifest_dir, &out_dir);
    generate_news_assets(&manifest_dir, &out_dir);
}

/// Escriu `$OUT_DIR/news_assets.rs`: `NEWS_ASSETS: &[Asset]`.
///
/// L'índex d'un recurs és la seva posició en aquest ordre: primer els fitxers
/// d'una carpeta (ordre natural, `2-x` abans de `10-x`) i després les seves
/// subcarpetes. Amb fitxers prefixats amb el seu número (`7-foo.webp`) l'índex
/// coincideix amb el prefix; els fitxers de subcarpetes (`videos/`) van després
/// de tots els de l'arrel. Un comentari a cada línia deixa constància de la
/// correspondència índex → fitxer.
fn generate_news_assets(manifest_dir: &Path, out_dir: &Path) {
    println!("cargo:rerun-if-changed={NEWS_ASSETS_DIR}");

    let mut files = Vec::new();
    collect_files(&manifest_dir.join(NEWS_ASSETS_DIR), &mut files);

    let mut out = String::from("// @generated per build.rs; no editar.\n\n");
    out.push_str("pub const NEWS_ASSETS: &[Asset] = &[\n");
    for (index, file) in files.iter().enumerate() {
        let relative = file
            .strip_prefix(manifest_dir)
            .expect("el fitxer és dins del projecte")
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        writeln!(
            out,
            "    // {index}\n    asset!({:?}),",
            format!("/{relative}")
        )
        .unwrap();
    }
    out.push_str("];\n");
    fs::write(out_dir.join("news_assets.rs"), out).expect("write news_assets.rs");
}

/// Fitxers de `dir` (ordre natural) i, després, els de cada subcarpeta.
/// Ignora els fitxers i carpetes ocults.
fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let mut entries = sorted_entries(dir);
    entries.retain(|p| !file_name_of(p).starts_with('.'));
    entries.sort_by(|a, b| natural_cmp(&file_name_of(a), &file_name_of(b)));

    files.extend(entries.iter().filter(|p| p.is_file()).cloned());
    for sub in entries.iter().filter(|p| p.is_dir()) {
        collect_files(sub, files);
    }
}

/// Escriu `$OUT_DIR/gallery.rs`: una `GalleryFolder` per carpeta de
/// `GALLERY_DIRS`, amb les imatges en ordre natural (`2.jpg` abans de
/// `10.jpg`). El nom de cada imatge és el del fitxer sense extensió, i és la
/// clau per posar-hi peus de foto des de la vista. Cada imatge porta també la
/// seva mida en píxels (`0, 0` si no s'ha pogut llegir: el collage la tracta
/// aleshores com una foto horitzontal normal).
fn generate_galleries(manifest_dir: &Path, out_dir: &Path) {
    let mut out = String::from("// @generated per build.rs; no editar.\n\n");
    out.push_str("pub const GALLERY_FOLDERS: &[GalleryFolder] = &[\n");

    for dir in GALLERY_DIRS {
        println!("cargo:rerun-if-changed={dir}");
        // Nom de la galeria: la ruta sense `assets/`, perquè dues carpetes amb
        // el mateix nom final en subcarpetes diferents no es confonguin.
        let folder_name = dir.strip_prefix("assets/").unwrap_or(dir);

        let mut files: Vec<PathBuf> = sorted_entries(&manifest_dir.join(dir))
            .into_iter()
            .filter(|p| is_image(p))
            .collect();
        files.sort_by(|a, b| natural_cmp(&file_name_of(a), &file_name_of(b)));

        writeln!(
            out,
            "    GalleryFolder {{\n        name: {folder_name:?},\n        images: &["
        )
        .unwrap();
        for file in files {
            let (Some(file_name), Some(stem)) = (
                file.file_name().and_then(|n| n.to_str()),
                file.file_stem().and_then(|n| n.to_str()),
            ) else {
                println!(
                    "cargo:warning=nom de fitxer no UTF-8 ignorat: {}",
                    file.display()
                );
                continue;
            };
            let asset_path = format!("/{dir}/{file_name}");
            let (width, height) = image_size(&file).unwrap_or_else(|| {
                println!(
                    "cargo:warning=no s'ha pogut llegir la mida de {}",
                    file.display()
                );
                (0, 0)
            });
            // Tupla `(nom, Asset, amplada, alçada)`: `asset!` és `const`, però
            // `AlbumPhoto` té `String` i no pot viure en un `const`.
            // `gallery_photos` (al component) fa la conversió en execució.
            writeln!(
                out,
                "            ({stem:?}, asset!({asset_path:?}), {width}, {height}),"
            )
            .unwrap();
        }
        out.push_str("        ],\n    },\n");
    }

    out.push_str("];\n");
    fs::write(out_dir.join("gallery.rs"), out).expect("write gallery.rs");
}

/// Mida en píxels `(amplada, alçada)` d'una imatge, llegida només de la
/// capçalera. Admet WebP (`VP8 `, `VP8L` i `VP8X`), PNG, JPEG i GIF; `None` per
/// a qualsevol altre format (SVG inclòs) o un fitxer malmès.
fn image_size(path: &Path) -> Option<(u32, u32)> {
    let b = fs::read(path).ok()?;
    let le16 =
        |i: usize| -> Option<u32> { Some(u32::from(*b.get(i)?) | u32::from(*b.get(i + 1)?) << 8) };
    let be16 =
        |i: usize| -> Option<u32> { Some(u32::from(*b.get(i)?) << 8 | u32::from(*b.get(i + 1)?)) };
    let be32 = |i: usize| -> Option<u32> { Some(be16(i)? << 16 | be16(i + 2)?) };
    let le24 = |i: usize| -> Option<u32> { Some(le16(i)? | u32::from(*b.get(i + 2)?) << 16) };

    let size = if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        match b.get(12..16)? {
            // Amb pèrdua: dues mides de 14 bits darrere del codi d'inici.
            b"VP8 " => (le16(26)? & 0x3fff, le16(28)? & 0x3fff),
            // Sense pèrdua: mides de 14 bits (menys 1) empaquetades en 28 bits.
            b"VP8L" => {
                let bits = le16(21)? | le16(23)? << 16;
                ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
            }
            // Format estès (animació, canal alfa...): mides de 24 bits (menys 1).
            b"VP8X" => (le24(24)? + 1, le24(27)? + 1),
            _ => return None,
        }
    } else if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        (be32(16)?, be32(20)?)
    } else if b.starts_with(b"GIF8") {
        (le16(6)?, le16(8)?)
    } else if b.starts_with(&[0xff, 0xd8]) {
        // JPEG: es salten els segments fins al primer «start of frame».
        let mut i = 2;
        loop {
            while *b.get(i)? == 0xff {
                i += 1;
            }
            let marker = *b.get(i)?;
            let is_frame = (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker);
            if is_frame {
                break (be16(i + 6)?, be16(i + 4)?);
            }
            i += 1 + be16(i + 1)? as usize;
        }
    } else {
        return None;
    };

    (size.0 > 0 && size.1 > 0).then_some(size)
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Ordre «natural»: les tirades de dígits es comparen com a nombres, així
/// `2.jpg` va abans de `10.jpg` (amb l'ordre de text seria al revés).
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                match take_number(&mut a).cmp(&take_number(&mut b)) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(&y);
                }
                a.next();
                b.next();
            }
        }
    }
}

fn take_number(chars: &mut Peekable<Chars>) -> u128 {
    let mut n: u128 = 0;
    while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
        n = n.saturating_mul(10).saturating_add(u128::from(d));
        chars.next();
    }
    n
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
    if name.trim().is_empty() {
        stem.to_string()
    } else {
        name
    }
}
