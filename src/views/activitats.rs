use dioxus::prelude::*;

use crate::components::{
    panel_grid::{Panel, PanelGrid, VerticalSide},
    title::{SubsecTitle, Title},
};

const PONENCIES: Asset = asset!("/assets/ponencies.webp");
const ESCAPE_ROOM: Asset = asset!("/assets/escape_room.webp");
const WORKSHOPS: Asset = asset!("/assets/workshops.webp");

#[component]
pub fn Activitats() -> Element {
    rsx! {
        section { class: "section",
            Title { title: "Activitats" }
            SubsecTitle { title: "Activitats per tothom",
                div { class: "subsec-news-list",
                    PanelGrid {
                        vertical_side: VerticalSide::Right,
                        vertical: Panel::new(PONENCIES, "Ponències"),
                        top: Panel::new(ESCAPE_ROOM, "Escape Room"),
                        bottom: Panel::new(WORKSHOPS, "Workshops"),
                    }
                }
            }
        }
    }
}
