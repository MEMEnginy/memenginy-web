use dioxus::prelude::*;

const COMING_SOON_STYLE: Asset = asset!("/assets/styles/coming-soon.scss");
const CHAMELEON: Asset = asset!("/assets/proximament.webp");

/// Bloc de «Pròximament» per a les pàgines que encara no tenen contingut: el
/// camaleó de la MEMEnginy endut-se un tros del logo, el títol i una frase.
/// Els `children` van a sota (p. ex. un `LinkButton` cap a una altra pàgina).
///
/// Va dins d'una `.section`, normalment just després del `Title` de la pàgina.
#[component]
pub fn ComingSoon(
    /// Què s'està preparant, en una o dues frases.
    text: String,
    #[props(default = VNode::empty())] children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: COMING_SOON_STYLE }
        div { class: "coming-soon",
            img {
                class: "coming-soon__image",
                src: CHAMELEON,
                alt: "El camaleó de la MEMEnginy s'emporta un tros del logo",
                width: 960,
                height: 638,
            }
            h2 { class: "coming-soon__title", "Pròximament" }
            p { class: "coming-soon__text", {text} }
            {children}
        }
    }
}
