use dioxus::prelude::*;

const GALLERY_SCSS: Asset = asset!("/assets/styles/gallery.scss");
// Gestos del visor: lliscar a un costat canvia de foto, lliscar avall el tanca.
const GALLERY_SWIPE_JS: Asset = asset!("/assets/scripts/gallery-swipe.js");

/// Una imatge de la galeria.
#[derive(Clone, PartialEq)]
pub struct GalleryImage {
    /// Nom del fitxer sense extensió; és la clau dels peus de foto.
    pub name: &'static str,
    pub src: Asset,
}

/// Les imatges d'una carpeta de `GALLERY_DIRS` (vegeu `build.rs`).
pub struct GalleryFolder {
    /// Ruta de la carpeta dins `assets/` (`lescola`, `2026/gallery`...).
    pub name: &'static str,
    pub images: &'static [GalleryImage],
}

// `GALLERY_FOLDERS`, generat per `build.rs` amb un `asset!` per imatge.
include!(concat!(env!("OUT_DIR"), "/gallery.rs"));

/// Les imatges d'una carpeta, en ordre natural pel nom de fitxer (`2.webp`
/// abans de `10.webp`). Buit si la carpeta no existeix o no té imatges.
pub fn gallery_images(folder: &str) -> &'static [GalleryImage] {
    GALLERY_FOLDERS
        .iter()
        .find(|f| f.name == folder)
        .map_or(&[], |f| f.images)
}

/// Peu de foto d'una imatge: el de `captions` (clau = nom del fitxer sense
/// extensió) o, si no n'hi ha, un text genèric amb el número.
fn caption_of(image: &GalleryImage, index: usize, captions: &[(&str, &str)]) -> String {
    captions
        .iter()
        .find(|(name, _)| *name == image.name)
        .map_or_else(
            || format!("Foto {}", index + 1),
            |(_, text)| (*text).to_string(),
        )
}

/// Galeria d'imatges: miniatures en collage que s'amplien en un visor a
/// pantalla completa (fletxes, teclat i tancament amb `Esc` o tocant el
/// fons). En pantalles tàctils (o amb el ratolí) també es pot lliscar a
/// l'esquerra o a la dreta per anar a la foto següent o l'anterior, i avall
/// per tancar-lo (`gallery-swipe.js`). Mostra totes les imatges de la carpeta `assets/{folder}/`, que
/// `build.rs` ha de tenir a `GALLERY_DIRS`.
///
/// Les miniatures conserven la proporció natural de cada imatge i es
/// reparteixen en columnes (estil «masonry») sense forats entre elles. La
/// proporció no es coneix ni es calcula enlloc: el navegador la treu de la
/// pròpia imatge (`aspect-ratio: auto`), i mentre es descarrega s'hi reserva
/// un espai provisional (vegeu `gallery.scss`). Les imatges van omplint les
/// columnes de dalt a baix, de manera que el DOM i el visor segueixen
/// l'ordre natural dels fitxers.
///
/// * `folder`: ruta de la carpeta dins `assets/` (`"lescola"`).
/// * `captions`: peus de foto `(nom del fitxer sense extensió, text)`. Fan de
///   text alternatiu de la miniatura i surten sota la foto al visor.
/// * `columns` / `mobile_columns`: columnes del collage a partir de 600px
///   d'amplada i per sota.
/// * `preview_rows`: si és més gran que 0, només es dibuixen les miniatures
///   de les primeres `preview_rows` «files» (`preview_rows * columns`
///   imatges), més una fila addicional que es va esvaint cap avall per
///   convidar a veure'n més. Com que les alçades varien, l'esvaïment
///   s'aplica a l'últim tram de tot el collage, no imatge per imatge. El visor continua sent
///   ple: s'hi poden recórrer totes les imatges de la carpeta. `0` (per
///   defecte) mostra la galeria sencera.
///
/// Si la carpeta no té cap imatge no es dibuixa res.
///
/// Va dins d'un element amb la classe `section`, que en fixa l'amplada.
#[component]
pub fn Gallery(
    #[props(into)] folder: String,
    #[props(default)] captions: &'static [(&'static str, &'static str)],
    #[props(default = 3)] columns: u8,
    #[props(default = 2)] mobile_columns: u8,
    #[props(default = 0)] preview_rows: u8,
) -> Element {
    let images = gallery_images(&folder);
    let total = images.len();

    // Índex de la imatge oberta al visor (`None` = tancat).
    let mut open = use_signal(|| None::<usize>);

    // El visor és un `<dialog>` natiu: `showModal()` s'encarrega de la
    // capa superior, de bloquejar la resta de la pàgina, de tancar amb `Esc`
    // i de tornar el focus a la miniatura en tancar-lo.
    let dialog_id = format!("gallery-{}", folder.replace('/', "-"));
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

    let columns = columns.max(1);
    let mobile_columns = mobile_columns.max(1);

    // Mode previsualització: es dibuixen `rows + 1` files (l'última, esvaïda)
    // i, com que el nombre de columnes canvia amb l'amplada, cada miniatura
    // porta classes que diuen en quina de les dues disposicions s'amaga, i la
    // llista en quines s'ha d'esvair per sota (només si hi ha més imatges de
    // les que es veuen sense esvaïment).
    let preview_rows = usize::from(preview_rows);
    let (wide, narrow) = (usize::from(columns), usize::from(mobile_columns));
    let shown = if preview_rows == 0 {
        total
    } else {
        ((preview_rows + 1) * wide.max(narrow)).min(total)
    };
    let thumb_class = |i: usize| -> String {
        let mut class = String::from("gallery__item");
        if preview_rows > 0 {
            for (layout, cols) in [("wide", wide), ("narrow", narrow)] {
                let visible = (preview_rows + 1) * cols;
                if i >= visible {
                    class.push_str(&format!(" gallery__item--hidden-{layout}"));
                }
            }
        }
        class
    };
    let mut list_class = String::from("gallery__list");
    if preview_rows > 0 {
        for (layout, cols) in [("wide", wide), ("narrow", narrow)] {
            if total > preview_rows * cols {
                list_class.push_str(&format!(" gallery__list--fade-{layout}"));
            }
        }
    }

    let thumbs: Vec<(usize, GalleryImage, String, String)> = images
        .iter()
        .enumerate()
        .take(shown)
        .map(|(i, image)| {
            (
                i,
                image.clone(),
                caption_of(image, i, captions),
                thumb_class(i),
            )
        })
        .collect();

    rsx! {
        document::Stylesheet { href: GALLERY_SCSS }
        document::Script { src: GALLERY_SWIPE_JS, defer: true }
        div {
            class: "gallery",
            style: "--gallery-columns: {columns}; --gallery-columns-mobile: {mobile_columns}; --gallery-preview-rows: {preview_rows};",
            ul { class: list_class,
                for (i, image, caption, class) in thumbs {
                    li { key: "{image.src}", class,
                        button {
                            class: "gallery__thumb",
                            r#type: "button",
                            "aria-haspopup": "dialog",
                            onclick: move |_| open.set(Some(i)),
                            img {
                                class: "gallery__image",
                                src: "{image.src}",
                                alt: caption,
                                loading: "lazy",
                                decoding: "async",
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
                        let caption = &caption_of(current, i, captions);
                        rsx! {
                            // El fons tanca el visor; la foto i els botons hi van per sobre.
                            div { class: "gallery__backdrop", onclick: move |_| open.set(None) }
                            figure { class: "gallery__stage",
                                img {
                                    key: "{current.src}",
                                    class: "gallery__full",
                                    src: "{current.src}",
                                    draggable: "false",
                                    alt: caption.clone(),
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
