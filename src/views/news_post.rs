use std::sync::Arc;

use dioxus::prelude::*;

use crate::components::link_button::LinkButton;
use crate::data::news_post::{format_date, render_post, Post, PostCta};
use crate::Route;

const NEWS_POST_STYLE: Asset = asset!("/assets/styles/news-post.scss");

#[component]
pub fn NewsPost(slug: ReadSignal<String>) -> Element {
    rsx! {
        document::Stylesheet { href: NEWS_POST_STYLE }
        SuspenseBoundary {
            fallback: |_| rsx! {
                section { class: "news-post news-post--status",
                    p { class: "news-post__status-text", "Carregant…" }
                }
            },
            PostLoader { slug }
        }
    }
}

#[component]
fn PostLoader(slug: ReadSignal<String>) -> Element {
    // Suspends until the server future resolves, so the match below only
    // ever sees a finished value.
    let post = use_server_future(move || render_post(slug()))?;

    match post() {
        Some(Ok(post)) => rsx! { PostView { post } },
        Some(Err(_)) => rsx! { NotFound {} },
        // Unreachable after the `?` above, but `Resource` still yields an `Option`.
        None => VNode::empty(),
    }
}

#[component]
fn NotFound() -> Element {
    rsx! {
        section { class: "news-post news-post--status",
            BackLink {}
            h1 { class: "news-post__title", "No hem trobat aquesta notícia" }
            p { class: "news-post__status-text",
                "Pot ser que l'enllaç sigui incorrecte o que la notícia ja no estigui disponible."
            }
        }
    }
}

#[component]
fn BackLink() -> Element {
    rsx! {
        Link { class: "news-post__back", to: Route::Novetats {}, "← Novetats" }
    }
}

#[component]
fn PostView(post: Arc<Post>) -> Element {
    let metadata = &post.metadata;
    let page_title = format!("{} – MEMEnginy", metadata.title);

    rsx! {
        document::Title { {page_title} }
        if let Some(description) = &metadata.description {
            document::Meta { name: "description", content: Some(description.clone()) }
            document::Meta { property: "og:description", content: Some(description.clone()) }
        }
        document::Meta { property: "og:title", content: Some(metadata.title.clone()) }
        if let Some(image) = &metadata.image {
            document::Meta { property: "og:image", content: Some(image.clone()) }
        }

        article { class: "news-post",
            header { class: "news-post__header",
                BackLink {}
                if let Some(category) = &metadata.category {
                    span { class: "news-post__category", {category.clone()} }
                }
                h1 { class: "news-post__title", "{metadata.title}" }
                div { class: "news-post__meta",
                        span { class: "news-post__author",
                            img {
                                class: "news-post__avatar",
                                src: metadata.author.avatar.clone(),
                                alt: "",
                                width: "32",
                                height: "32",
                                referrerpolicy: "no-referrer",
                            }
                            {metadata.author.name.clone()}
                        }
                    if let Some(date) = metadata.date {
                        time { datetime: "{date}", {format_date(&date)} }
                    }
                    span { "{post.reading_minutes} min de lectura" }
                }
            }

            if let Some(src) = &metadata.image {
                // The image is also the (blurred) backdrop, so covers of any
                // shape fill the frame without being cropped.
                figure {
                    class: "news-post__cover",
                    style: "--cover: url(\"{src}\")",
                    img { src, alt: "", referrerpolicy: "no-referrer", }
                }
            }
            if let Some(src) = &metadata.video {
                video {
                    class: "news-post__video",
                    src,
                    poster: metadata.image.as_deref(),
                    controls: true,
                    preload: "metadata",
                }
            }

            div {
                class: "news-post__body",
                lang: metadata.lang.as_deref(),
                dangerous_inner_html: "{post.html}",
            }

            if let Some(PostCta { href: to, enabled, name }) = metadata.cta.clone() {
                LinkButton { to, enabled, {name} }
            }
        }
    }
}
