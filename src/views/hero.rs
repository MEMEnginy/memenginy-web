use dioxus::prelude::*;

/// Full-viewport hero: background image fitted to the bottom of the screen,
/// a dark overlay for legibility, and a title above supporting text and an
/// Enroll button.
///
/// Place `hero.css` and `hero.jpg` in your project's `assets/` folder.
const HERO_SCSS: Asset = asset!("/assets/styles/hero.scss");

#[component]
pub fn Hero(
    /// Background image, e.g. `asset!("/assets/hero.jpg")`.
    image: Asset,
    /// Alt text for the image. Leave empty if it's purely decorative.
    #[props(default)]
    image_alt: String,
    #[props(default = "Learn something that sticks".to_string())] title: String,
    #[props(default = "Enroll now".to_string())] cta_label: String,
    #[props(default = "/enroll".to_string())] cta_href: String,
    on_enroll: Option<EventHandler<MouseEvent>>,
    /// Any element(s) shown between the title and the button.
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: HERO_SCSS }

        section { class: "hero relative flex min-h-[28rem] items-center overflow-hidden bg-slate-900 text-white",
            img {
                class: "absolute inset-0 h-full w-full object-cover object-bottom",
                src: "{image}",
                alt: "{image_alt}",
                "aria-hidden": if image_alt.is_empty() { "true" },
            }
            div { class: "hero__overlay absolute inset-0" }

            div { class: "relative z-10 w-full max-w-6xl px-6 py-8 text-left sm:px-12 lg:px-20",
                h1 { class: "mb-4 max-w-5xl text-4xl font-extrabold leading-tight tracking-tight sm:text-5xl lg:text-7xl",
                    "{title}"
                }
                {children}
                a {
                    class: "inline-block rounded-full px-9 py-3.5 text-lg font-bold hero_enroll",
                    href: "{cta_href}",
                    onclick: move |evt| {
                        if let Some(handler) = on_enroll {
                            evt.prevent_default();
                            handler.call(evt);
                        }
                    },
                    "{cta_label}"
                }
            }
        }
    }
}

/// Default styled paragraph for use inside `Hero`.
/// Swap it for any other component or element if you want something richer.
#[component]
pub fn HeroText(children: Element) -> Element {
    rsx! {
        p { class: "mb-8 max-w-xl text-base leading-relaxed text-white/90 sm:text-lg lg:text-xl",
            {children}
        }
    }
}
