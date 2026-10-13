use dioxus::prelude::*;

use crate::components::title::Title;

#[component]
pub fn Activitats() -> Element {
    rsx! {
        section { class: "section",
            Title { title: "Activitats" }
        }
    }
}
