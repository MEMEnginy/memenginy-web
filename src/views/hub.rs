use dioxus::prelude::*;

use crate::components::seo::Seo;

const HUB_STYLE: Asset = asset!("/assets/styles/hub.scss");
const HUB_URL: &str = "https://app.memenginy.cat";
const HUB_ALLOW: &str = "clipboard-read; clipboard-write; fullscreen; \
    camera; microphone; display-capture; geolocation; autoplay; \
    encrypted-media; picture-in-picture; web-share; screen-wake-lock; \
    storage-access; payment; midi; accelerometer; gyroscope; magnetometer";

/// Whether the user has entered the Hub section at least once. Provided by
/// `AppLayout`; flipped by [`Hub`] and read by [`HubHost`].
#[derive(Clone, Copy)]
pub struct HubLoaded(pub Signal<bool>);

#[component]
pub fn Hub() -> Element {
    let HubLoaded(mut loaded) = use_context::<HubLoaded>();
    use_effect(move || {
        if !*loaded.peek() {
            loaded.set(true);
        }
    });
    rsx! {
        Seo {
            title: "MEMEnginy Hub: inscripció i entrevistes 1 a 1",
            description: "El MEMEnginy Hub és la plataforma per apuntar-te a la MEMEnginy, completar el teu perfil i gestionar les entrevistes 1 a 1 amb empreses.",
        }
    }
}

#[component]
pub fn HubHost(visible: bool) -> Element {
    let HubLoaded(loaded) = use_context::<HubLoaded>();
    if !loaded() {
        return rsx! {};
    }

    rsx! {
        document::Stylesheet { href: HUB_STYLE }
        div {
            class: if visible { "hub-page" } else { "hub-page hub-page--hidden" },
            "aria-hidden": (!visible).to_string(),
            iframe {
                class: "hub-frame",
                title: "MEME Hub",
                src: HUB_URL,
                allow: HUB_ALLOW,
            }
        }
    }
}
