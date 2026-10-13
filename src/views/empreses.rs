use dioxus::prelude::*;

use crate::components::title::{Title};

const TITLE_STYLE: Asset = asset!("/assets/styles/title.scss");

#[component]
pub fn Empreses() -> Element {
    rsx! {
        document::Stylesheet { href: TITLE_STYLE }
        Title {
            title: "test",
            p { "Subtitle" }
        }
    }
}
