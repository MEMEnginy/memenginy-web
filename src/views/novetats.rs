use dioxus::prelude::*;

use web_components::news_post::PostGrid;
use web_components::seo::Seo;
use web_components::title::Title;
use web_data::news_post::list_posts;
use crate::Route;

#[component]
pub fn Novetats() -> Element {
    rsx! {
        Seo {
            title: "Novetats i notícies de la MEMEnginy",
            description: "Totes les novetats de la MEMEnginy: programa, empreses participants, formacions prèvies i notícies de les edicions de l'Escola d'Enginyeria de la UAB.",
        }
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
