use dioxus::prelude::*;

use crate::components::link_button::{LinkButton, LinkButtonColor};

/// Full-viewport hero: background image fitted to the bottom of the screen,
/// a dark overlay for legibility, and a title above supporting text and an
/// Enroll button.
///
/// Place `hero.css` and `hero.jpg` in your project's `assets/` folder.
const HERO_SCSS: Asset = asset!("/assets/styles/hero.scss");
/// Writes the scroll offset to `--hero-scroll` so the CSS can parallax the image.
const HERO_PARALLAX_JS: Asset = asset!("/assets/scripts/hero-parallax.js");

#[derive(Clone, PartialEq, Eq)]
pub struct Cta {
    pub label: &'static str,
    pub to: NavigationTarget,
}

#[component]
pub fn Hero(
    /// Background image, e.g. `asset!("/assets/hero.jpg")`.
    image: Asset,
    /// Alt text for the image. Leave empty if it's purely decorative.
    #[props(default)]
    image_alt: String,
    title: String,
    cta1: Option<Cta>,
    cta2: Option<Cta>,
    /// Any element(s) shown between the title and the button.
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: HERO_SCSS }
        document::Script { src: HERO_PARALLAX_JS, defer: true }

        section { class: "hero",
            // Moves at a different speed than the page (see hero-parallax.js).
            div { class: "hero__bg",
                // It is the largest element above the fold (the LCP), so the
                // browser should fetch it first and never lazy-load it.
                img {
                    class: "hero__image",
                    src: "{image}",
                    alt: &image_alt,
                    "aria-hidden": if image_alt.is_empty() { "true" },
                    "fetchpriority": "high",
                    decoding: "async",
                }
            }
            div { class: "hero__overlay" }

            div { class: "hero__content",
                h1 { class: "hero__title",
                    {title}
                }
                {children}
                if cta1.is_some() || cta2.is_some() {
                    // Stacked on mobile, side by side from `sm` up.
                    div { class: "hero__ctas",
                        if let Some(Cta { label, to }) = cta1 {
                            LinkButton { to, {label} }
                        }

                        if let Some(Cta { label, to }) = cta2 {
                            LinkButton { to, color: LinkButtonColor::Secondari, {label} }
                        }
                    }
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
        p { class: "hero__text",
            {children}
        }
    }
}
