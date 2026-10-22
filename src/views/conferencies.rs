use dioxus::prelude::*;

use crate::components::{
    coming_soon::ComingSoon, link_button::LinkButton, seo::Seo, title::Title,
};
use crate::Route;

#[component]
pub fn Conferencies() -> Element {
    rsx! {
        Seo {
            title: "Conferències de la MEMEnginy27 – Escola d'Enginyeria UAB",
            description: "Ponències i xerrades de la MEMEnginy27 a l'Escola d'Enginyeria de la UAB. Estem preparant el programa: segueix les novetats per conèixer-lo.",
        }
        section { class: "section",
            Title { title: "Conferències" }
            ComingSoon {
                text: "Estem preparant el programa de conferències de la MEMEnginy 2027. \
                       Mentrestant, pots seguir nostres les novetats.",
                LinkButton { to: Route::Novetats {}, "Veure les novetats" }
            }
        }
    }
}
