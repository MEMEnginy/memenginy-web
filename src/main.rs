#![allow(unreachable_code)]
use std::sync::LazyLock;

use dioxus::prelude::*;
use jiff::{
    civil::{datetime, DateTime},
    tz::{self, TimeZone},
    Zoned,
};
use web_styles::MAIN_SCSS;

#[cfg(feature = "server")]
mod canonical_host;
#[cfg(feature = "server")]
mod legacy_redirects;
#[cfg(feature = "server")]
mod sitemap;
mod components;
mod views;

use views::*;

use hub_frontend::HubRoutes;
use web_components::back_link::{back_param, use_track_previous_route, BackRoute};
use web_components::countdown::*;
use web_components::footer::*;
use components::gallery::{register_gallery_folders, FlickrGallery, GalleryFolder};
use web_components::link_button::LinkButton;
use web_components::navbar::*;
use components::news_post::{NewsPostRoute, PostGrid};
use web_components::seo::{
    absolute_url, JsonLd, Seo, DEFAULT_IMAGE, SITE_ALTERNATE_NAME, SITE_NAME, SITE_URL,
};
use web_components::sponsor_grid::{register_sponsor_categories, Sponsor, SponsorCategory};
use web_components::title::SubsecTitle;
use web_data::flickr::FlickrAlbum;
use web_data::news_post::{list_posts, register_news_assets};

include!(concat!(env!("OUT_DIR"), "/gallery.rs"));
include!(concat!(env!("OUT_DIR"), "/news_assets.rs"));
include!(concat!(env!("OUT_DIR"), "/sponsors.rs"));

fn register_assets() {
    register_gallery_folders(GALLERY_FOLDERS);
    register_news_assets(NEWS_ASSETS);
    register_sponsor_categories(SPONSOR_CATEGORIES);
}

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
        #[route("/lescola")]
        LEscola {},
        #[route("/novetats")]
        Novetats {},
        // `?from=` diu des d'on s'ha arribat a l'article (vegeu `back_param`);
        // decideix on porta «←». Sense ell, a `Novetats`.
        #[route("/:slug?:from")]
        NewsPost { slug: String, from: Option<String> },
        // Fora de la barra de navegació: s'hi arriba des de la previsualització
        // de la pàgina d'inici.
        #[route("/galeria?:from")]
        Galeria { from: Option<String> },
        #[route("/faqs")]
        Faqs {},
        #[layout(Hub)]
            #[child("/hub")]
            Hub { child: HubRoutes },
        #[end_layout]
        // Qualsevol altra adreça (p. ex. `/a/b`): respon amb un 404 real.
        // Ha de ser l'última ruta.
        #[route("/:..segments")]
        PageNotFound { segments: Vec<String> },
}

impl BackRoute for Route {
    fn back_label(&self) -> Option<&'static str> {
        match self {
            Route::Home {} => Some("Inici"),
            Route::Conferencies {} => Some("Conferències"),
            Route::Activitats {} => Some("Activitats"),
            Route::Empreses {} => Some("Empreses"),
            Route::LEscola {} => Some("L’Escola"),
            Route::Novetats {} => Some("Novetats"),
            Route::Faqs {} => Some("FAQs"),
            Route::Hub { child: _ } => Some("Hub"),
            Route::NewsPost { .. } | Route::Galeria { .. } | Route::PageNotFound { .. } => None,
        }
    }
}

impl NewsPostRoute for Route {
    fn news_post(slug: String, from: Option<String>) -> Self {
        Route::NewsPost { slug, from }
    }
}

const LOGO: Asset = asset!("/assets/logo_gradient.svg");
const HERO_IMG: Asset = asset!("/assets/banner-preparat-per-la-memenginy-uab-web-marc-2026.webp");
const NUNITO: Asset = asset!("/assets/fonts/Nunito.woff2");
const NUNITO_ITALIC: Asset = asset!("/assets/fonts/Nunito-Italic.woff2");
const UAB_ESCOLA_LOGO: Asset = asset!("/assets/escola.svg");
const CEEE_LOGO: Asset = asset!("/assets/ceee.svg");

const EVENT_DATE: DateTime = datetime(2027, 3, 18, 9, 0, 0, 0);
const EVENT_TZ: TimeZone = tz::get!("Europe/Madrid");
static EVENT_START: LazyLock<Zoned> = LazyLock::new(|| EVENT_DATE.to_zoned(EVENT_TZ).unwrap());

// El JSON-LD de la pàgina d'inici no du `endDate` a propòsit: l'hora de fi
// encara no està confirmada i Google no l'exigeix. Quan ho estigui, afegiu-hi
// la data de fi amb el mateix format que `startDate`.

const HOME_DESCRIPTION: &str = "La MEMEnginy és la fira de tecnologia i enginyeria de la UAB. \
    Torna el 18 de març de 2027 amb stands d'empreses, entrevistes 1 a 1, ponències i activitats.";

const UAB_LABEL: &str = "Universitat Autònoma de Barcelona";
const CEEE_LABEL: &str = "Consell d'Estudiants de l'Escola d'Enginyeria";

#[cfg(not(feature = "server"))]
fn main() {
    register_assets();
    dioxus::launch(App);
}

/// Al servidor es munta l'aplicació sobre un router d'Axum propi per poder
/// afegir-hi `/sitemap.xml`, que depèn dels articles de `content/news/`.
#[cfg(feature = "server")]
fn main() {
    register_assets();
    web_data::install_default_crypto_provider();
    dioxus::serve(|| async move {
        let router = dioxus::server::router(App)
            .route(
                "/sitemap.xml",
                dioxus::server::axum::routing::get(sitemap::sitemap),
            )
            // Adreces del WordPress antic → pàgina nova (301).
            .layer(dioxus::server::axum::middleware::from_fn(
                legacy_redirects::redirect_legacy,
            ))
            // Per a totes les rutes: `memenginy.cat` → `www.memenginy.cat`.
            .layer(dioxus::server::axum::middleware::from_fn(
                canonical_host::redirect_to_canonical,
            ));
        Ok(router)
    });
}

#[component]
fn App() -> Element {
    rsx! {
        ImportFont { name: "Nunito", href: NUNITO, preload: true }
        ImportFont { name: "Nunito Italic", href: NUNITO_ITALIC }
        document::Link { rel: "stylesheet", href: MAIN_SCSS }
        Router::<Route> {}
    }
}

/// Home page
#[component]
fn Home() -> Element {
    // L'inici d'edició amb el desplaçament horari, p. ex. `2027-03-18T09:00:00+01:00`.
    let start_date = EVENT_START.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let event = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "Event",
        "name": "MEMEnginy27",
        "description": HOME_DESCRIPTION,
        "url": absolute_url("/"),
        "image": [
            absolute_url(&HERO_IMG.to_string()),
            absolute_url(&DEFAULT_IMAGE.to_string()),
        ],
        "startDate": start_date,
        "eventStatus": "https://schema.org/EventScheduled",
        "eventAttendanceMode": "https://schema.org/OfflineEventAttendanceMode",
        "inLanguage": "ca",
        "location": {
            "@type": "Place",
            "name": "Escola d'Enginyeria de la UAB",
            "address": {
                "@type": "PostalAddress",
                "streetAddress": "Carrer de les Sitges, s/n (Edifici Q, Campus de la UAB)",
                "postalCode": "08193",
                "addressLocality": "Cerdanyola del Vallès",
                "addressRegion": "Barcelona",
                "addressCountry": "ES",
            },
        },
        "organizer": {
            "@type": "Organization",
            "name": CEEE_LABEL,
        },
        // L'entrada és gratuïta: sense `offers`, Google marca l'esdeveniment
        // com a incomplet.
        "isAccessibleForFree": true,
        "offers": {
            "@type": "Offer",
            "url": absolute_url(&Route::hub_home().to_string()),
            "price": "0",
            "priceCurrency": "EUR",
            "availability": "https://schema.org/InStock",
        },
    });
    // Perquè Google mostri «MEMEnginy» com a nom del lloc als resultats.
    let website = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": SITE_NAME,
        "alternateName": SITE_ALTERNATE_NAME,
        "url": SITE_URL,
        "inLanguage": "ca",
    });
    let organization = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "Organization",
        "name": SITE_NAME,
        "url": SITE_URL,
        "logo": absolute_url(&LOGO.to_string()),
        "sameAs": [
            "https://www.instagram.com/memenginyuab/",
            "https://www.linkedin.com/company/memenginyuab",
        ],
    });

    rsx! {
        Seo {
            title: "MEMEnginy27 – 18 de març de 2027 | Escola d'Enginyeria UAB",
            description: HOME_DESCRIPTION,
        }
        JsonLd { data: event }
        JsonLd { data: organization }
        JsonLd { data: website }
        Hero {
            title: "MEMEnginy27 tindrà lloc el proper 18 de març de 2027",
            image: HERO_IMG,
            cta1: Cta { label: "Apunta't ara!", to: Route::hub_home().into() },
            // Enllaç normal (no del router) perquè el navegador baixi fins a
            // `#formulari` en carregar la pàgina d'empreses.
            cta2: Cta {
                label: "Ets empresa? Prem aquí!",
                to: Route::Empreses {}.into(),
            },
            // Sits between the title and the button.
            Countdown { target: &EVENT_START }
        }
        section { class: "section",
            SubsecTitle { title: "Novetats",
                // Així no perdem tota la pàgina d'inici mentre carreguen.
                SuspenseBoundary { fallback: |_| rsx! {}, LatestPosts {} }
                div { class: "news-more",
                    LinkButton { to: Route::Novetats {}, "Veure totes les novetats" }
                }
            }
        }
        section { class: "section",
            SubsecTitle { title: "Galeria",
                // Només les primeres files, la darrera esvaïda; el visor
                // funciona igual que a la galeria completa.
                FlickrGallery { album: FlickrAlbum::Meme2026, preview_rows: 2 }
                div { class: "gallery-more",
                    LinkButton {
                        // Perquè «←» de la galeria torni aquí.
                        to: Route::Galeria {
                            from: back_param(Route::Home {}),
                        },
                        "Veure tota la galeria"
                    }
                }
            }
        }
        section { class: "section",
            SubsecTitle { title: "Els nostres patrocinadors de 2026", Sponsors2026 {} }
        }
    }
}

/// Les dues novetats més recents, amb les mateixes targetes que la llista
/// completa de `Novetats`.
#[component]
fn LatestPosts() -> Element {
    let slugs = use_server_future(list_posts)?;

    match slugs() {
        Some(Ok(slugs)) if slugs.is_empty() => rsx! {
            p { class: "status-text", "Encara no hi ha cap novetat." }
        },
        Some(Ok(slugs)) => {
            // `list_posts` ja ordena de més nou a més antic.
            let latest: std::sync::Arc<[String]> = slugs.iter().take(2).cloned().collect();
            rsx! {
                PostGrid { slugs: latest, origin: Route::Home {} }
            }
        }
        Some(Err(_)) => rsx! {
            p { class: "status-text", "No s'han pogut carregar les novetats." }
        },
        None => VNode::empty(),
    }
}

/// Shared layout: the site navbar plus the routed page.
#[component]
fn AppLayout() -> Element {
    // The navbar floats over the page. On the home page it sits on top of the
    // hero; elsewhere we reserve space for it so content isn't covered.
    let route = use_route::<Route>();
    use_track_previous_route::<Route>();
    let is_home = matches!(route, Route::Home {});
    let on_hub = matches!(route, Route::Hub { .. });

    // Remember the last visited Hub sub-route so leaving `/hub/...` and
    // clicking "Hub" in the navbar returns to where the user left off.
    let mut last_hub = use_hook(|| CopyValue::new(HubRoutes::home()));
    if let Route::Hub { child } = &route {
        last_hub.set(child.clone());
    }

    // (label, route) for every top-level page, in display order.
    let pages = [
        ("Inici", Route::Home {}),
        ("Conferències", Route::Conferencies {}),
        ("Activitats", Route::Activitats {}),
        ("Empreses", Route::Empreses {}),
        ("L’Escola", Route::LEscola {}),
        ("Novetats", Route::Novetats {}),
        ("FAQs", Route::Faqs {}),
        (
            "Hub",
            Route::Hub {
                child: last_hub.cloned(),
            },
        ),
    ];

    rsx! {
        // Column that is at least as tall as the window, so that the footer
        // (pushed down by the growing `.app-layout__main`) never floats
        // mid-screen on short pages. See `main.scss`.
        div { class: "app-layout",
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
                                    alt: "Inici",
                                }
                            } else {
                                span {
                                    class: "dx-navbar-label",
                                    "data-label": label,
                                    {label}
                                }
                            }
                        }
                    }
                    // Compact countdown on the right (before the hamburger on mobile).
                    // It's always rendered; CSS fades it in whenever the full-size
                    // countdown isn't on screen (other pages, or scrolled past the hero).
                    div { class: "dx-navbar-countdown",
                        Countdown { target: &EVENT_START, compact: true }
                    }
                }
            }

            if !is_home {
                div { class: "site-header-spacer", "aria-hidden": "true" }
            }

            // This is where the routed page renders. The wrapper is a plain block
            // container, so the page lays out exactly as it would without it.
            div { class: "app-layout__main", Outlet::<Route> {} }

            if !on_hub {
                Footer {
                    logo1: Logo {
                        src: UAB_ESCOLA_LOGO,
                        alt: UAB_LABEL,
                    },
                    logo2: Logo {
                        src: CEEE_LOGO,
                        alt: CEEE_LABEL,
                    },
                    copy: "© 2026 {UAB_LABEL}",
                    legal: Notice {
                        label: "Avís legal",
                        to: "https://www.uab.cat/web/la-uab/itineraris/avis-legal-1345668257191.html"
                            .into(),
                    },
                    gdpr: Notice {
                        label: "Protecció de dades",
                        to: "https://www.uab.cat/web/la-uab/itineraris/proteccio-de-dades-1345668257177.html"
                            .into(),
                    },
                }
            }

        }
    }
}

#[component]
fn Hub() -> Element {
    rsx! {
        Seo {
            title: "MEMEnginy Hub: inscripció i entrevistes 1 a 1",
            description: "El MEMEnginy Hub és la plataforma per apuntar-te a la MEMEnginy, completar el teu perfil i gestionar les entrevistes 1 a 1 amb empreses.",
        }
        Outlet::<Route> {}
    }
}

impl Route {
    fn hub_home() -> Self {
        Self::Hub {
            child: HubRoutes::Home {},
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
                href,
            }
        }
        document::Style {
            r#"
                @font-face {{
                    font-family: "{name}";
                    src: url("{href}") format("{ty}");
                    font-display: swap;
                    font-weight: 200 1000;
                }}
            "#
        }
    }
}
