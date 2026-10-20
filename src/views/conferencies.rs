use dioxus::prelude::*;

use crate::components::{coming_soon::ComingSoon, link_button::LinkButton, title::Title};
use crate::Route;

#[component]
pub fn Conferencies() -> Element {
    rsx! {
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
