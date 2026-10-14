use dioxus::prelude::*;

use crate::components::news_post::{PostPreview, NEWS_POST_STYLE};
use crate::components::title::Title;
use crate::data::news_post::list_posts;

#[component]
pub fn Novetats() -> Element {
    rsx! {
        document::Title { "Novetats – MEMEnginy" }
        document::Stylesheet { href: NEWS_POST_STYLE }
        section { class: "section news-list",
            Title { title: "Novetats" }
            // Així no perdem tota la web mentre carrega la secció
            SuspenseBoundary {
                fallback: |_| rsx! { section { class: "section" } },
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
