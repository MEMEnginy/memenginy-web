use dioxus::prelude::*;

use crate::components::title::Title;

#[component]
pub fn LEscola() -> Element {
    rsx! {
        section { class: "section",
            Title { title: "L'Escola" }
        }
    }
}
