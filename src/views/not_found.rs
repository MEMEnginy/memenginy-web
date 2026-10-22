use dioxus::fullstack::FullstackContext;
use dioxus::prelude::*;

use crate::components::{link_button::LinkButton, seo::Seo, title::Title};
use crate::Route;

/// Fa que el servidor respongui amb un 404 real en comptes d'un 200 amb el
/// missatge d'error (un «soft 404», que els cercadors penalitzen).
///
/// Només té efecte durant el renderitzat al servidor, abans que s'enviï la
/// capçalera de la resposta; al navegador no fa res.
pub fn respond_not_found() {
    FullstackContext::commit_http_status(StatusCode::NOT_FOUND, None);
}

/// Qualsevol adreça que no coincideix amb cap ruta (p. ex. `/a/b`). Les d'un
/// sol segment les agafa `NewsPost`, que també respon amb un 404 si l'article
/// no existeix.
#[component]
pub fn PageNotFound(segments: Vec<String>) -> Element {
    // `segments` només hi és perquè la ruta comodí el necessita.
    let _ = segments;
    respond_not_found();

    rsx! {
        Seo {
            title: "Pàgina no trobada – MEMEnginy",
            description: "L'adreça que has obert no existeix o ha canviat de lloc.",
            noindex: true,
        }
        section { class: "section",
            Title { title: "No hem trobat aquesta pàgina",
                p { class: "status-text",
                    "Pot ser que l'enllaç sigui incorrecte o que la pàgina ja no existeixi."
                }
                LinkButton { to: Route::Home {}, "Torna a l'inici" }
            }
        }
    }
}
