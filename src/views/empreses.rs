use dioxus::prelude::*;

use crate::components::title::Title;

#[component]
pub fn Empreses() -> Element {
    rsx! {
        section { class: "section",
            Title { title: "Empreses" }
        }
    }
}
