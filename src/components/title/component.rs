use dioxus::prelude::*;

const TITLE_STYLE: Asset = asset!("/assets/styles/title.scss");


#[component]
pub fn Title(title: String, children: Element) -> Element {
    rsx! {
        document::Stylesheet { href: TITLE_STYLE }
        div {
            class: "title-div",
            h1 { class: "title", {title} }
            {children}
        }
    }
}