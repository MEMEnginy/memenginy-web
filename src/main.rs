use dioxus::prelude::*;

mod components;
mod views;

use components::navbar::*;
use views::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(AppLayout)]
        #[route("/")]
        Home {},
        #[route("/empreses")]
        Empreses {},
        #[route("/conferencies")]
        Conferencies {},
        #[route("/activitats")]
        Activitats {},
        #[route("/patrocini")]
        Patrocini {},
        #[route("/novetats")]
        Novetats {},
        #[route("/faqs")]
        Faqs {},
        #[route("/hub")]
        Hub {}
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styles/main.scss");
const LOGO: Asset = asset!("/assets/logotype (gradient).png");
const HERO_IMG: Asset = asset!("/assets/banner-preparat-per-la-memenginy-uab-web-marc-2026.png");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
const NUNITO: Asset = asset!("/assets/fonts/Nunito.woff2");
const NUNITO_ITALIC: Asset = asset!("/assets/fonts/Nunito-Italic.woff2");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        ImportFont { name: "Nunito", href: NUNITO, preload: true }
        ImportFont { name: "Nunito Italic", href: NUNITO_ITALIC }
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}

/// Home page
#[component]
fn Home() -> Element {
    rsx! {
        Hero {
            title: "MEMEnginy27 tindrà lloc el proper 18 de març de 2027",
            image: HERO_IMG,
        }
    }
}

/// Shared layout: the site navbar plus the routed page.
#[component]
fn AppLayout() -> Element {
    // (label, route) for every top-level page, in display order.
    let pages = [
        ("Inici", Route::Home {}),
        ("Empreses", Route::Empreses {}),
        ("Conferències", Route::Conferencies {}),
        ("Activitats", Route::Activitats {}),
        ("Patrocini", Route::Patrocini {}),
        ("Novetats", Route::Novetats {}),
        ("FAQs", Route::Faqs {}),
        ("Hub", Route::Hub {}),
    ];

    // The navbar floats over the page. On the home page it sits on top of the
    // hero; elsewhere we reserve space for it so content isn't covered.
    let is_home = matches!(use_route::<Route>(), Route::Home {});

    // Track scroll direction and write it to `<html data-nav-top / data-nav-hidden>`.
    // The CSS in navbar.scss reacts to those attributes, so scrolling never
    // triggers a Dioxus re-render. Runs client-side only.
    // HACK: this is horrible.
    use_effect(|| {
        document::eval(
            r#"
            if (!window.__navScrollInit) {
                window.__navScrollInit = true;
                const root = document.documentElement;
                let last = Math.max(window.scrollY, 0);
                const update = () => {
                    const y = Math.max(window.scrollY, 0);
                    root.dataset.navTop = String(y < 8);
                    if (y < 8) {
                        root.dataset.navHidden = "false";
                        last = y;
                    } else if (Math.abs(y - last) > 6) {
                        // Hide when scrolling down (past the first bit), show when scrolling up.
                        root.dataset.navHidden = String(y > last && y > 80);
                        last = y;
                    }
                };
                window.addEventListener("scroll", update, { passive: true });
                update();
            }
            "#,
        );
    });

    rsx! {
        header { class: if is_home { "site-header site-header--hero" } else { "site-header" },
        Navbar { aria_label: "Navegació principal",
            // Top-level links go directly inside `Navbar`. `NavbarNav` +
            // `NavbarContent` is only for dropdown menus and needs a
            // `NavbarTrigger`; without one its content is never shown.
            //
            // `NavbarItem` already navigates via `to`, so no `on_select`
            // handler is needed (pushing the route there navigates twice).
            for (index , (label , route)) in pages.into_iter().enumerate() {
                NavbarItem {
                    key: "{label}",
                    index,
                    value: label,
                    to: route.clone(),
                    active_class: "active",
                    // Always give the link an accessible name, since the
                    // home link only shows an image.
                    aria_label: label,
                    if route == (Route::Home {}) {
                        img {
                            class: "dx-navbar-logo",
                            src: LOGO,
                            alt: "",
                        }
                    } else {
                        {label}
                    }
                }
            }
        }
        }

        if !is_home {
            div { class: "site-header-spacer", "aria-hidden": "true" }
        }

        // This is where the routed page renders
        Outlet::<Route> {}
    }
}

#[component]
fn ImportFont(
    name: &'static str,
    href: Asset,
    #[props(default = false)] preload: bool,
    #[props(default = "woff2")] ty: &'static str,
    #[props(default = ("woff2", "font/woff2"))] font: (&'static str, &'static str),
) -> Element {
    let (ty, mime) = font;
    rsx! {
        if preload {
            document::Link {
                rel: "preload",
                r#as: "font",
                r#type: mime,
                crossorigin: "anonymous",
                href
            }
        }
        document::Style {
            r#"
                @font-face {{
                    font-family: "{name}";
                    src: url("{href}") format("{ty}");
                    font-display: swap;
                }}
            "#
        }
    }
}
