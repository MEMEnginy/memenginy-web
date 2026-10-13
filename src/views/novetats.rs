use dioxus::prelude::*;

use crate::components::news_post::{PostPreview, NEWS_POST_STYLE};
use crate::data::news_post::list_posts;

#[component]
pub fn Novetats() -> Element {
    rsx! {
        document::Title { "Novetats – MEMEnginy" }
        document::Stylesheet { href: NEWS_POST_STYLE }
        section { class: "news-list",
            h1 { class: "news-list__title", "Novetats" }
            SuspenseBoundary {
                fallback: |_| rsx! {
                    p { class: "news-post__status-text", "Carregant…" }
                },
                PostGrid {}
            }
        }
    }
}

/// Una targeta per article, de més nou a més antic.
#[component]
fn PostGrid() -> Element {
    let slugs = use_server_future(list_posts)?;

    match slugs() {
        Some(Ok(slugs)) if slugs.is_empty() => rsx! {
            p { class: "news-post__status-text", "Encara no hi ha cap novetat." }
        },
        Some(Ok(slugs)) => rsx! {
            div { class: "news-grid",
                for slug in slugs.iter() {
                    PostPreview { key: "{slug}", slug: slug.clone() }
                }
            }
        },
        Some(Err(_)) => rsx! {
            p { class: "news-post__status-text", "No s'han pogut carregar les novetats." }
        },
        // Unreachable after the `?` above, but `Resource` still yields an `Option`.
        None => VNode::empty(),
    }
}
