use dioxus::prelude::*;

#[component]
fn Title(title: String) -> Element {
    rsx! {
        h1 { class: "title", "{title}" }
    }
}