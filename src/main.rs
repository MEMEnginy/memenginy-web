use dioxus::prelude::*;

mod components;
mod views;

use components::navbar::*;

use crate::views::hero::Hero;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(AppLayout)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styles/main.scss");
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
        Echo {}
    }
}

/// Blog page
#[component]
pub fn Blog(id: i32) -> Element {
    rsx! {
        div {
            id: "blog",

            // Content
            h1 { "This is blog #{id}!" }
            p { "In blog #{id}, we show how the Dioxus router works and how URL parameters can be passed as props to our route components." }

            // Navigation links
            Link {
                to: Route::Blog { id: id - 1 },
                "Previous"
            }
            span { " <---> " }
            Link {
                to: Route::Blog { id: id + 1 },
                "Next"
            }
        }
    }
}

/// Shared navbar component.
#[component]
fn AppLayout() -> Element {
    let nav = navigator();

    rsx! {
        Navbar {
            NavbarNav { index: 0_usize,
                NavbarTrigger { "Pages" }
                NavbarContent {
                    NavbarItem {
                        index: 0_usize,
                        value: "home",
                        on_select: move |_: String| { nav.push(Route::Home {}); },
                        to: Route::Home {},
                        "Home"
                    }
                }
            }
        }

        // This is where the routed page (Home / Blog) renders
        Outlet::<Route> {}
    }
}

/// Echo component that demonstrates fullstack server functions.
#[component]
fn Echo() -> Element {
    let mut response = use_signal(String::new);

    rsx! {
        div {
            id: "echo",
            h4 { "ServerFn Echo" }
            input {
                placeholder: "Type here to echo...",
                oninput:  move |event| async move {
                    let data = echo_server(event.value()).await.unwrap();
                    response.set(data);
                },
            }

            if !response().is_empty() {
                p {
                    "Server echoed: "
                    i { "{response}" }
                }
            }
        }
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

/// Echo the user input on the server.
#[post("/api/echo")]
async fn echo_server(input: String) -> Result<String, ServerFnError> {
    Ok(input)
}
