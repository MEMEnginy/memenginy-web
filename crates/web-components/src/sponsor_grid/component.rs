use std::sync::OnceLock;

use dioxus::prelude::*;

// Fa aparèixer els logos un darrere l'altre la primera vegada que es veuen.
pub const SPONSOR_REVEAL_JS: Asset = asset!("/assets/scripts/sponsor-reveal.js");

/// Un logo de patrocinador.
#[derive(Clone, PartialEq)]
pub struct Sponsor {
    /// Nom, derivat del fitxer; fa de text alternatiu.
    pub name: &'static str,
    pub src: Asset,
}

/// Els logos d'una carpeta de `assets/2026/sponsors/`.
pub struct SponsorCategory {
    /// Nom de la carpeta (`platinum`, `gold`...).
    pub name: &'static str,
    pub logos: &'static [Sponsor],
}

static SPONSOR_CATEGORIES: OnceLock<&'static [SponsorCategory]> = OnceLock::new();

/// Registra les categories de patrocinadors generades pel `build.rs` del
/// paquet principal.
pub fn register_sponsor_categories(categories: &'static [SponsorCategory]) {
    let _ = SPONSOR_CATEGORIES.set(categories);
}

/// Els logos d'una categoria, ordenats per nom de fitxer (buit si la carpeta
/// no existeix o no té imatges).
pub fn sponsor_logos(category: &str) -> &'static [Sponsor] {
    SPONSOR_CATEGORIES
        .get()
        .copied()
        .unwrap_or(&[])
        .iter()
        .find(|c| c.name == category)
        .map_or(&[], |c| c.logos)
}

/// Graella flex amb els logos d'una categoria de patrocinadors, és a dir, de
/// la carpeta `assets/2026/sponsors/{category}/`. S'instancia un cop per
/// categoria.
///
/// * `columns` / `mobile_columns`: logos per fila a partir de 600px
///   d'amplada i per sota. L'última fila, si no s'omple, queda centrada.
/// * `logo_width` / `logo_height`: mida de la caixa de cada logo (qualsevol
///   longitud CSS). El logo hi cap sencer, sense deformar-se ni retallar-se;
///   si la columna és més estreta que `logo_width`, la caixa s'encongeix.
/// * `gap`: espai entre logos, en horitzontal i en vertical.
/// * `label`: títol opcional de la categoria, damunt dels logos.
///
/// Els logos apareixen amb un fos, un darrere l'altre, la primera vegada que
/// entren a la pantalla en desplaçar-se (`sponsor-reveal.js`). Sense JS o amb
/// «reduir moviment» es veuen sempre.
///
/// Si la categoria no té cap logo no es dibuixa res (tampoc l'etiqueta).
///
/// Va dins d'un element amb la classe `section`, que en fixa l'amplada.
#[component]
pub fn SponsorGrid(
    /// Nom de la subcarpeta de `assets/2026/sponsors/`.
    #[props(into)]
    category: String,
    #[props(default = 3)] columns: u8,
    #[props(default = 2)] mobile_columns: u8,
    #[props(into, default = "12rem".to_string())] logo_width: String,
    #[props(into, default = "6rem".to_string())] logo_height: String,
    #[props(into, default = "1.5rem".to_string())] gap: String,
    #[props(into, default)] label: String,
) -> Element {
    let logos = sponsor_logos(&category);
    if logos.is_empty() {
        return VNode::empty();
    }

    let columns = columns.max(1);
    let mobile_columns = mobile_columns.max(1);

    rsx! {
        document::Script { src: SPONSOR_REVEAL_JS, defer: true }
        div {
            class: "sponsor-grid",
            style: "--sponsor-columns: {columns}; --sponsor-columns-mobile: {mobile_columns}; \
                    --sponsor-gap: {gap}; --sponsor-logo-width: {logo_width}; \
                    --sponsor-logo-height: {logo_height};",
            if !label.is_empty() {
                h3 { class: "sponsor-grid__label", {label} }
            }
            ul { class: "sponsor-grid__list",
                for sponsor in logos.iter() {
                    li { key: "{sponsor.src}", class: "sponsor-grid__item",
                        img {
                            class: "sponsor-grid__logo",
                            src: "{sponsor.src}",
                            alt: "{sponsor.name}",
                            loading: "lazy",
                            decoding: "async",
                        }
                    }
                }
            }
        }
    }
}
