use dioxus::prelude::*;

use crate::{
    components::{
        coming_soon::ComingSoon,
        link_button::LinkButton,
        panel_grid::{Panel, PanelGrid, VerticalSide},
        seo::Seo,
        title::{SubsecTitle, Title},
    },
    Route,
};

const PONENCIES: Asset = asset!("/assets/ponencies.webp");
const ESCAPE_ROOM: Asset = asset!("/assets/escape_room.webp");
const WORKSHOPS: Asset = asset!("/assets/workshops.webp");

#[component]
pub fn Activitats() -> Element {
    rsx! {
        Seo {
            title: "Activitats: ponències, escape room i workshops – MEMEnginy",
            description: "Descobreix les activitats per a tothom de la MEMEnginy27, el 18 de març de 2027 a l'Escola d'Enginyeria de la UAB: ponències, escape room i workshops.",
        }
        section { class: "section",
            Title { title: "Activitats" }
            SubsecTitle { title: "Activitats per tothom",
                PanelGrid {
                    vertical_side: VerticalSide::Right,
                    vertical: Panel::new(PONENCIES, "Ponències"),
                    top: Panel::new(ESCAPE_ROOM, "Escape Room"),
                    bottom: Panel::new(WORKSHOPS, "Workshops"),
                }
            }
            ComingSoon {
                text: "Estem preparant el programa de conferències de la MEMEnginy 2027. \
                       Mentrestant, pots seguir nostres les novetats.",
                LinkButton { to: Route::Novetats {}, "Veure les novetats" }
            }
        }
    }
}
