use dioxus::prelude::*;

use crate::components::news_post::{PostGrid, NEWS_POST_STYLE};
use crate::components::seo::Seo;
use crate::components::title::Title;
use crate::data::news_post::list_posts;
use crate::Route;

#[component]
pub fn Novetats() -> Element {
    rsx! {
        Seo {
            title: "Novetats i notícies de la MEMEnginy",
            description: "Totes les novetats de la MEMEnginy: programa, empreses participants, formacions prèvies i notícies de les edicions de l'Escola d'Enginyeria de la UAB.",
        }
        document::Stylesheet { href: NEWS_POST_STYLE }
        section { class: "section news-list",
            Title { title: "Novetats" }
            // Així no perdem tota la web mentre carrega la secció
            SuspenseBoundary {
                fallback: |_| rsx! { section { class: "section" } },
                AllPostsGrid {}
            }
        }
    }
}

#[component]
fn AllPostsGrid() -> Element {
    let slugs = use_server_future(list_posts)?;

    match slugs() {
        Some(Ok(slugs)) if slugs.is_empty() => rsx! {
            p { class: "status-text", "Encara no hi ha cap novetat." }
        },
        Some(Ok(slugs)) => rsx! {
            PostGrid { slugs, origin: Route::Novetats {} }
        },
        Some(Err(_)) => rsx! {
            p { class: "status-text", "No s'han pogut carregar les novetats." }
        },
        // Unreachable after the `?` above, but `Resource` still yields an `Option`.
        None => VNode::empty(),
    }
}
