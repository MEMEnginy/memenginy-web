use std::sync::{Arc, OnceLock};

use dioxus::prelude::*;

use web_data::flickr::{get_album, AlbumPhoto, FlickrAlbum};

// Gestos del visor: lliscar a un costat canvia de foto, lliscar avall el tanca.
const GALLERY_SWIPE_JS: Asset = asset!("/assets/scripts/gallery-swipe.js");
// Fa aparèixer les miniatures amb el mateix fos en cascada que els logos dels
// patrocinadors, un cop la imatge s'ha carregat (`sponsor-reveal.js`).
use web_components::sponsor_grid::SPONSOR_REVEAL_JS as GALLERY_REVEAL_JS;

/// Columnes del collage a cada amplada del contenidor (de més estret a més
/// ample). Han de coincidir amb els punts de tall de `gallery.scss`
/// (`$collage-cols-*`).
const LAYOUT_COLS: [usize; 3] = [2, 4, 6];
/// El màxim de `LAYOUT_COLS`: cap fila de cel·les té més miniatures.
const MAX_COLS: usize = LAYOUT_COLS[2];
/// De cada tants fotos horitzontals, una és destacada (2×2).
const FEATURE_EVERY: usize = 7;

/// Columnes de la disposició «showcase» (vegeu [`GalleryView`]) a partir de
/// 600px d'amplada de la finestra i per sota. El component les passa al CSS
/// com a variables (`--gallery-columns*`), així que no cal tocar `gallery.scss`
/// per canviar-les.
const SHOWCASE_COLS: usize = 3;
const SHOWCASE_COLS_MOBILE: usize = 2;

/// Les imatges d'una carpeta de `GALLERY_DIRS` (vegeu `build.rs`).
pub struct GalleryFolder {
    /// Ruta de la carpeta dins `assets/` (`lescola`, `2026/gallery`...).
    pub name: &'static str,
    /// `(nom del fitxer sense extensió, recurs, amplada, alçada)`; la mida és
    /// en píxels i `0, 0` si `build.rs` no ha pogut llegir-la. Es manté
    /// `const` perquè `asset!` ho és; el pas a `AlbumPhoto` (que té `String`)
    /// es fa en execució a `gallery_photos`.
    pub images: &'static [(&'static str, Asset, u32, u32)],
}

static GALLERY_FOLDERS: OnceLock<&'static [GalleryFolder]> = OnceLock::new();

/// Registra les carpetes de galeria generades pel `build.rs` del paquet
/// principal.
pub fn register_gallery_folders(folders: &'static [GalleryFolder]) {
    let _ = GALLERY_FOLDERS.set(folders);
}

/// Les imatges d'una carpeta com a `AlbumPhoto`, en ordre natural pel nom de
/// fitxer (`2.webp` abans de `10.webp`). Buit si la carpeta no existeix o no
/// té imatges.
///
/// `title` és el peu de foto: el de `captions` (clau = nom del fitxer sense
/// extensió) o buit si no n'hi ha. `thumb` i `large` són la mateixa ruta de
/// l'`Asset`, ja formatada.
fn gallery_photos(folder: &str, captions: &[(&str, &str)]) -> Arc<[AlbumPhoto]> {
    GALLERY_FOLDERS
        .get()
        .copied()
        .unwrap_or(&[])
        .iter()
        .find(|f| f.name == folder)
        .map(|f| {
            f.images
                .iter()
                .map(|(name, src, width, height)| {
                    let src = src.to_string();
                    AlbumPhoto {
                        title: captions
                            .iter()
                            .find(|(key, _)| key == name)
                            .map(|(_, text)| (*text).to_string())
                            .unwrap_or_default(),
                        thumb: src.clone(),
                        large: src,
                        width: *width,
                        height: *height,
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into()
}

/// Peu de foto: el `title` de la foto o, si és buit, un text genèric amb el
/// número.
fn caption_of(photo: &AlbumPhoto, index: usize) -> String {
    if photo.title.trim().is_empty() {
        format!("Foto {}", index + 1)
    } else {
        photo.title.clone()
    }
}

/// Forma d'una miniatura al collage, en cel·les de la graella base (cada
/// cel·la és 3:2, com la majoria de fotos).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    /// 1×1: la foto horitzontal corrent.
    Single,
    /// 2×2, a l'esquerra del collage.
    Feature,
    /// 2×2, a la dreta del collage.
    FeatureEnd,
    /// 1×2: foto vertical.
    Tall,
    /// 2×1: foto panoràmica.
    Wide,
}

impl Tile {
    /// La forma que li toca a la foto `index` de `total`: la dicta la seva
    /// proporció (una vertical s'hi estira, una panoràmica s'hi allarga) i,
    /// per a les horitzontals, una de cada `FEATURE_EVERY` surt gran,
    /// alternant costat, llevat de les últimes d'una fila plena (`MAX_COLS`),
    /// perquè una foto gran al final deixaria forats a l'última fila.
    /// Sense mida coneguda es tracta com una horitzontal 3:2.
    fn of(index: usize, total: usize, photo: &AlbumPhoto) -> Self {
        let ratio = if photo.width > 0 && photo.height > 0 {
            photo.width as f32 / photo.height as f32
        } else {
            1.5
        };
        if ratio < 0.9 {
            Tile::Tall
        } else if ratio > 2.0 {
            Tile::Wide
        } else if index % FEATURE_EVERY != 0 || index + MAX_COLS >= total {
            Tile::Single
        } else if (index / FEATURE_EVERY) % 2 == 0 {
            Tile::Feature
        } else {
            Tile::FeatureEnd
        }
    }

    /// Cel·les que ocupa.
    fn cells(self) -> usize {
        match self {
            Tile::Single => 1,
            Tile::Tall | Tile::Wide => 2,
            Tile::Feature | Tile::FeatureEnd => 4,
        }
    }

    /// Classe CSS del `<li>`.
    fn class(self) -> &'static str {
        match self {
            Tile::Single => "gallery__item",
            Tile::Feature => "gallery__item gallery__item--feature",
            Tile::FeatureEnd => "gallery__item gallery__item--feature-end",
            Tile::Tall => "gallery__item gallery__item--tall",
            Tile::Wide => "gallery__item gallery__item--wide",
        }
    }
}

/// Classes CSS de la llista de miniatures i de les que es dibuixen (índex a
/// `photos` i classe del `<li>`). És el que canvia d'una disposició a l'altra;
/// la resta de `GalleryView` (miniatura, visor, estat) és comuna.
struct Layout {
    list_class: String,
    items: Vec<(usize, String)>,
}

/// Disposició en collage (la per defecte): graella densa amb cel·les de
/// diferent forma (vegeu [`Tile`]).
///
/// En mode previsualització només es dibuixen les miniatures que hi poden cabre
/// (com a molt una per cel·la de les `rows + 1` files, a l'amplada que en té
/// més), i la llista porta, per a cada nombre de columnes en què no hi caben
/// totes, una classe que n'esvaeix el final.
fn collage_layout(photos: &[AlbumPhoto], preview_rows: usize) -> Layout {
    let total = photos.len();
    let tiles: Vec<(usize, Tile)> = photos
        .iter()
        .enumerate()
        .map(|(i, photo)| (i, Tile::of(i, total, photo)))
        .collect();
    let shown = if preview_rows == 0 {
        total
    } else {
        ((preview_rows + 1) * MAX_COLS).min(total)
    };

    let mut list_class = String::from("gallery__list");
    if preview_rows > 0 {
        list_class.push_str(" gallery__list--preview");
        let cells: usize = tiles.iter().map(|(_, tile)| tile.cells()).sum();
        for cols in LAYOUT_COLS {
            if cells > (preview_rows + 1) * cols {
                list_class.push_str(&format!(" gallery__list--fade-{cols}"));
            }
        }
    }

    Layout {
        list_class,
        items: tiles
            .into_iter()
            .take(shown)
            .map(|(i, tile)| (i, tile.class().to_string()))
            .collect(),
    }
}

/// Disposició «showcase»: columnes `SHOWCASE_COLS` (`SHOWCASE_COLS_MOBILE` en
/// pantalles estretes) amb cada foto a la seva proporció natural.
///
/// En mode previsualització es dibuixen `rows + 1` files (l'última, esvaïda) i,
/// com que el nombre de columnes canvia amb l'amplada de la finestra, cada
/// miniatura porta classes que diuen en quina de les dues disposicions
/// s'amaga, i la llista en quines s'ha d'esvair per sota (només si hi ha més
/// imatges de les que es veuen sense esvaïment).
fn showcase_layout(total: usize, preview_rows: usize) -> Layout {
    let layouts = [("wide", SHOWCASE_COLS), ("narrow", SHOWCASE_COLS_MOBILE)];
    let shown = if preview_rows == 0 {
        total
    } else {
        ((preview_rows + 1) * SHOWCASE_COLS.max(SHOWCASE_COLS_MOBILE)).min(total)
    };

    let mut list_class = String::from("gallery__list");
    if preview_rows > 0 {
        for (layout, cols) in layouts {
            if total > preview_rows * cols {
                list_class.push_str(&format!(" gallery__list--fade-{layout}"));
            }
        }
    }

    let items = (0..shown)
        .map(|i| {
            let mut class = String::from("gallery__item");
            if preview_rows > 0 {
                for (layout, cols) in layouts {
                    if i >= (preview_rows + 1) * cols {
                        class.push_str(&format!(" gallery__item--hidden-{layout}"));
                    }
                }
            }
            (i, class)
        })
        .collect();

    Layout { list_class, items }
}

/// Galeria d'una carpeta d'`assets/` (`GALLERY_DIRS` a `build.rs`).
///
/// * `folder`: ruta de la carpeta dins `assets/` (`"lescola"`).
/// * `captions`: peus de foto `(nom del fitxer sense extensió, text)`; les
///   que no hi són surten com a «Foto N».
/// * `preview_rows`, `showcase`: vegeu [`GalleryView`].
///
/// Si la carpeta no té cap imatge no es dibuixa res.
#[component]
pub fn Gallery(
    #[props(into)] folder: String,
    #[props(default)] captions: &'static [(&'static str, &'static str)],
    #[props(default = 0)] preview_rows: u8,
    #[props(default)] showcase: bool,
) -> Element {
    // Les `String` de cada `AlbumPhoto` es calculen un sol cop per carpeta
    // (i només es recalculen si canvia `folder`), no a cada render.
    let photos = use_memo(use_reactive!(|folder| gallery_photos(&folder, captions)));

    rsx! {
        GalleryView {
            id: format!("gallery-{}", folder.replace('/', "-")),
            photos: photos(),
            preview_rows,
            showcase,
        }
    }
}

/// Galeria d'un àlbum de Flickr (`get_album`), amb el mateix collage i visor
/// que [`Gallery`].
///
/// * `album`: identificador del `photoset` de Flickr.
///
/// El peu de cada foto és el seu títol de Flickr.
/// * `preview_rows`, `showcase`: vegeu [`GalleryView`].
///
/// Es carrega al servidor (SSR) i es hidrata al client. Mentre es carrega o
/// si l'àlbum és buit no es dibuixa res; si falla, un missatge d'error.
///
/// Porta el seu propi `SuspenseBoundary`: sense, la càrrega suspendria tota
/// l'aplicació, i si mentrestant es resol un altre `SuspenseBoundary` de la
/// mateixa pàgina, Dioxus 0.7 modifica nodes que encara no són al DOM, peta i
/// la navegació deixa de funcionar fins que es recarrega la pàgina.
#[component]
pub fn FlickrGallery(
    #[props(into)] album: FlickrAlbum,
    #[props(default = 0)] preview_rows: u8,
    #[props(default)] showcase: bool,
) -> Element {
    rsx! {
        SuspenseBoundary { fallback: |_| rsx! {},
            FlickrGalleryLoader { album, preview_rows, showcase }
        }
    }
}

#[component]
fn FlickrGalleryLoader(album: FlickrAlbum, preview_rows: u8, showcase: bool) -> Element {
    let photos = use_server_future(use_reactive!(|album| get_album(album)))?;
    let id = format!("gallery-flickr-{album}");

    let read = &*photos.read();
    match read {
        Some(Ok(photos)) => rsx! {
            GalleryView {
                id,
                photos: photos.clone(),
                preview_rows,
                showcase,
            }
        },
        Some(Err(_)) => rsx! {
            p { class: "gallery__status", "No s'han pogut carregar les fotos." }
        },
        None => VNode::empty(),
    }
}

/// Galeria d'imatges (disposició compartida per [`Gallery`] i [`FlickrGallery`]): miniatures en collage que s'amplien en un visor a
/// pantalla completa (fletxes, teclat i tancament amb `Esc` o tocant el
/// fons). En pantalles tàctils (o amb el ratolí) també es pot lliscar a
/// l'esquerra o a la dreta per anar a la foto següent o l'anterior, i avall
/// per tancar-lo (`gallery-swipe.js`). Mostra totes les `photos` que rep,
/// vinguin d'una carpeta local o d'un àlbum de Flickr.
///
/// El collage és una graella densa (`grid-auto-flow: dense`) de cel·les 3:2
/// on cada foto ocupa una o diverses cel·les segons la seva forma (vegeu
/// [`Tile`]): les horitzontals, 1×1 i de tant en tant 2×2 (alternant
/// esquerra i dreta); les verticals, 1×2; les panoràmiques, 2×1. La forma
/// surt de `width` i `height` de cada foto, que ja són a les dades, així que
/// el collage no es mou mentre les imatges es carreguen. Les fotos omplen la
/// seva cel·la (`object-fit: cover`) i la graella no deixa forats entre
/// elles: les cel·les petites s'enfilen per sota de les grans, de manera que
/// l'ordre visual segueix l'ordre dels fitxers només de forma aproximada (el
/// DOM i el visor, exactament).
///
/// El nombre de columnes (2, 4 o 6) i l'alçada de les cel·les depenen de
/// l'amplada del contenidor (no de la finestra), així que el mateix collage
/// s'adapta tant a una columna de 820px com a una de 1200px (vegeu
/// `gallery.scss`). Les miniatures es carreguen en diferit i apareixen amb un
/// fos un cop carregades (`sponsor-reveal.js`).
///
/// * `id`: `id` del `<dialog>` del visor (únic a la pàgina).
/// * `photos`: les fotos; `thumb` es dibuixa al collage i `large` al visor.
///   El `title` de cada foto és el seu peu: fa de text alternatiu de la
///   miniatura i surt sota la foto al visor (si és buit, «Foto N»).
/// * `preview_rows`: si és més gran que 0, el collage es limita a
///   `preview_rows` files de cel·les més una d'addicional que s'esvaeix cap
///   avall per convidar a veure'n més. Com que les fotos grans en ocupen
///   diverses, el nombre de miniatures visibles varia amb l'amplada. Només es
///   dibuixen les miniatures que hi poden cabre; el visor continua sent ple:
///   s'hi poden recórrer totes les imatges. L'esvaïment només es posa a les
///   amplades en què hi ha més fotos de les que caben. `0` (per defecte)
///   mostra la galeria sencera.
///
/// * `showcase`: canvia el collage per una disposició d'aparador, pensada per
///   a galeries amb poques fotos que, en el collage, quedarien massa petites:
///   `SHOWCASE_COLS` columnes (`SHOWCASE_COLS_MOBILE` en pantalles estretes)
///   en què cada foto conserva la seva proporció natural i es reparteix en
///   estil «masonry», sense forats. La proporció la treu el navegador de la
///   pròpia imatge (`aspect-ratio: auto`), i mentre es descarrega s'hi reserva
///   un espai provisional (vegeu `gallery.scss`). Les imatges van omplint les
///   columnes de dalt a baix. Les columnes depenen de l'amplada de la finestra,
///   no de la del contenidor. `preview_rows` hi compta files de
///   `SHOWCASE_COLS` (o `SHOWCASE_COLS_MOBILE`) imatges i l'esvaïment
///   s'aplica a l'últim tram de tot el collage, no imatge per imatge, perquè
///   les alçades varien. El visor és el mateix. `false` (per defecte) és el
///   collage.
///
/// Si la carpeta no té cap imatge no es dibuixa res.
///
/// Va dins d'un element amb la classe `section`, que en fixa l'amplada.
#[component]
pub fn GalleryView(
    // Identificador del `<dialog>` del visor; ha de ser únic a la pàgina.
    id: String,
    photos: Arc<[AlbumPhoto]>,
    #[props(default = 0)] preview_rows: u8,
    #[props(default)] showcase: bool,
) -> Element {
    let images = photos;
    let total = images.len();

    // Índex de la imatge oberta al visor (`None` = tancat).
    let mut open = use_signal(|| None::<usize>);

    // El visor és un `<dialog>` natiu: `showModal()` s'encarrega de la
    // capa superior, de bloquejar la resta de la pàgina, de tancar amb `Esc`
    // i de tornar el focus a la miniatura en tancar-lo.
    let dialog_id = id;
    let effect_id = dialog_id.clone();
    use_effect(move || {
        let script = if open().is_some() {
            format!("const d = document.getElementById({effect_id:?}); if (d && !d.open) d.showModal();")
        } else {
            format!("const d = document.getElementById({effect_id:?}); if (d && d.open) d.close();")
        };
        let _ = document::eval(&script);
    });

    // Següent (+1) o anterior (-1), amb tornada al principi / final.
    let mut step = move |delta: isize| {
        if let Some(i) = open() {
            open.set(Some(
                (i as isize + delta).rem_euclid(total.max(1) as isize) as usize
            ));
        }
    };

    if images.is_empty() {
        return VNode::empty();
    }

    let preview_rows = usize::from(preview_rows);
    let layout = if showcase {
        showcase_layout(total, preview_rows)
    } else {
        collage_layout(&images, preview_rows)
    };
    let list_class = layout.list_class;
    let thumbs: Vec<(usize, AlbumPhoto, String, String)> = layout
        .items
        .into_iter()
        .map(|(i, class)| (i, images[i].clone(), caption_of(&images[i], i), class))
        .collect();

    let (gallery_class, style) = if showcase {
        (
            "gallery gallery--showcase",
            format!(
                "--gallery-columns: {SHOWCASE_COLS}; --gallery-columns-mobile: {SHOWCASE_COLS_MOBILE}; --gallery-preview-rows: {preview_rows};"
            ),
        )
    } else {
        (
            "gallery",
            format!("--gallery-preview-rows: {preview_rows};"),
        )
    };

    rsx! {
        document::Script { src: GALLERY_SWIPE_JS, defer: true }
        document::Script { src: GALLERY_REVEAL_JS, defer: true }
        div { class: gallery_class, style,
            // Contenidor de mida: el collage tria columnes i alçada de fila
            // segons la seva amplada.
            div { class: "gallery__collage",
                ul { class: list_class,
                    for (i, image, caption, class) in thumbs {
                        li { key: "{image.thumb}", class,
                            button {
                                class: "gallery__thumb",
                                r#type: "button",
                                "aria-haspopup": "dialog",
                                onclick: move |_| open.set(Some(i)),
                                img {
                                    class: "gallery__image",
                                    src: "{image.thumb}",
                                    alt: caption,
                                    loading: "lazy",
                                    decoding: "async",
                                    referrerpolicy: "no-referrer"
                                }
                            }
                        }
                    }
                }
            }
            dialog {
                id: dialog_id,
                class: "gallery__lightbox",
                "aria-label": "Galeria de fotos",
                // `Esc` tanca el `<dialog>` per si sol; aquí només se'n
                // sincronitza l'estat (`oncancel` i la tecla, per si el
                // navegador es salta l'esdeveniment).
                oncancel: move |_| open.set(None),
                onkeydown: move |e| match e.key() {
                    Key::Escape => open.set(None),
                    Key::ArrowLeft => step(-1),
                    Key::ArrowRight => step(1),
                    _ => {}
                },
                if let Some(i) = open() {
                    {
                        let i = i.min(total - 1);
                        let current = &images[i];
                        let caption = &caption_of(current, i);
                        rsx! {
                            // El fons tanca el visor; la foto i els botons hi van per sobre.
                            div { class: "gallery__backdrop", onclick: move |_| open.set(None) }
                            figure { class: "gallery__stage",
                                img {
                                    key: "{current.large}",
                                    class: "gallery__full",
                                    src: "{current.large}",
                                    draggable: "false",
                                    alt: caption.clone(),
                                    referrerpolicy: "no-referrer"
                                }
                                figcaption { class: "gallery__caption", {caption.clone()} }
                            }
                            p { class: "gallery__counter", "aria-live": "polite", "{i + 1} / {total}" }
                            button {
                                class: "gallery__control gallery__control--close",
                                r#type: "button",
                                "aria-label": "Tanca",
                                onclick: move |_| open.set(None),
                                svg {
                                    width: "24",
                                    height: "24",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    path { d: "M18 6 6 18" }
                                    path { d: "m6 6 12 12" }
                                }
                            }
                            button {
                                class: "gallery__control gallery__control--prev",
                                r#type: "button",
                                "aria-label": "Foto anterior",
                                onclick: move |_| step(-1),
                                svg {
                                    width: "24",
                                    height: "24",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    path { d: "m15 18-6-6 6-6" }
                                }
                            }
                            button {
                                class: "gallery__control gallery__control--next",
                                r#type: "button",
                                "aria-label": "Foto següent",
                                onclick: move |_| step(1),
                                svg {
                                    width: "24",
                                    height: "24",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    path { d: "m9 18 6-6-6-6" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
