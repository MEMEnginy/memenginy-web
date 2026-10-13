use dioxus::prelude::*;

use crate::components::title::Title;

#[component]
pub fn Conferencies() -> Element {
    rsx! {
        section { class: "section",
            Title { title: "Conferències" }
        }
    }
}
