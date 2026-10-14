use dioxus::prelude::*;

const TITLE_STYLE: Asset = asset!("/assets/styles/title.scss");

/// Capçalera d'una secció: el títol amb degradat, amb contingut opcional a
/// sobre (`before`: enllaç de tornada, etiqueta de categoria...) i a sota
/// (`children`: introducció, autor i data...).
///
/// Va dins d'un element amb la classe `section`, que és qui en fixa l'amplada.
/// L'espaiat sota el títol i la seva interlínia es poden ajustar des de la
/// secció amb `--title-gap` i `--title-line-height`.
#[component]
pub fn Title(
    title: String,
    #[props(default = VNode::empty())] before: Element,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: TITLE_STYLE }
        div {
            class: "title-div",
            {before}
            h1 { class: "title", {title} }
            {children}
        }
    }
}

#[component]
pub fn SubsecTitle(
    title: String,
    #[props(default = VNode::empty())] before: Element,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: TITLE_STYLE }
        div {
            class: "subsec-title-div",
            {before}
            h2 { class: "subsec-title", {title} }
            {children}
        }
    }
}
