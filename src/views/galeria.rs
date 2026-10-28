use dioxus::prelude::*;

use crate::components::{back_link::BackLink, gallery::FlickrGallery, seo::Seo, title::Title};
use crate::Route;

pub const FLICKR_ALBUM: &str = "72177720332951933";

/// Galeria completa de fotos de l'edició 2026. No és a la barra de
/// navegació: s'hi arriba des de la previsualització de la pàgina d'inici.
///
/// `from` és el paràmetre d'URL `?from=` amb la pàgina des d'on s'ha enllaçat
/// (vegeu `back_param`); decideix on porta «←». Sense ell, a l'inici.
#[component]
pub fn Galeria(from: Option<String>) -> Element {
    rsx! {
        Seo {
            title: "Galeria de fotos de la MEMEnginy 2026 – MEMEnginy",
            description: "Fotos de l'edició 2026 de la MEMEnginy: estands d'empreses, entrevistes 1 a 1, ponències i ambient a l'Escola d'Enginyeria de la UAB.",
        }
        // Mateixa columna ampla i mateix espaiat que Novetats (`wide-section`,
        // vegeu `gallery.scss`); per això la galeria va sota el títol i no a
        // dins.
        section { class: "section gallery-page",
            Title {
                title: "Galeria",
                before: rsx! {
                    BackLink { fallback: Route::Home {}, from }
                },
            }
            FlickrGallery { album: FLICKR_ALBUM }
        }
    }
}
