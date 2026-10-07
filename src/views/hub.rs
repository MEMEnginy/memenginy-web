use dioxus::prelude::*;

const HUB_STYLE: Asset = asset!("/assets/styles/hub.scss");

#[component]
pub fn Hub() -> Element {
    rsx! {
        document::Stylesheet { href: HUB_STYLE }
        div { class: "hub-page",
            iframe {
                class: "hub-frame",
                title: "MEME Hub",
                src: "https://app.memenginy.cat",
            }
        }
    }
}
