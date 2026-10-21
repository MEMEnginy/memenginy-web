use std::sync::Arc;

use dioxus::prelude::*;

use crate::components::link_button::LinkButton;
use crate::components::news_post::{PostByline, PostCategory, NEWS_POST_STYLE};
use crate::components::title::Title;
use crate::data::news_post::{news_asset_url, render_post, Post, PostCta};
use crate::Route;

#[component]
pub fn NewsPost(slug: ReadSignal<String>) -> Element {
    rsx! {
        document::Stylesheet { href: NEWS_POST_STYLE }
        // Així no perdem tota la web mentre carrega la secció
        SuspenseBoundary {
            fallback: |_| rsx! { section { class: "section" } },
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
        section { class: "section news-post",
            Title {
                title: "No hem trobat aquesta notícia",
                before: rsx! { BackLink {} },
                p { class: "status-text",
                    "Pot ser que l'enllaç sigui incorrecte o que la notícia ja no estigui disponible."
                }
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
    let image = metadata.image.and_then(news_asset_url);
    let video = metadata.video.and_then(news_asset_url);

    rsx! {
        document::Title { {page_title} }
        if let Some(description) = &metadata.description {
            document::Meta { name: "description", content: Some(description.clone()) }
            document::Meta { property: "og:description", content: Some(description.clone()) }
        }
        document::Meta { property: "og:title", content: Some(metadata.title.clone()) }
        if let Some(image) = &image {
            document::Meta { property: "og:image", content: Some(image.clone()) }
        }

        article { class: "section news-post",
            header {
                Title {
                    title: metadata.title.clone(),
                    before: rsx! {
                        BackLink {}
                        if let Some(category) = &metadata.category {
                            PostCategory { category: category.clone() }
                        }
                    },
                    PostByline {
                        author: metadata.author.clone(),
                        date: metadata.date,
                        reading_minutes: post.reading_minutes,
                    }
                }
            }

            if let Some(src) = image.clone() {
                // The image is also the (blurred) backdrop, so covers of any
                // shape fill the frame without being cropped.
                figure {
                    class: "cover",
                    style: "--cover: url(\"{src}\")",
                    img { src, alt: "" }
                }
            }
            if let Some(src) = video {
                video {
                    class: "news-post__video",
                    src,
                    poster: image,
                    controls: true,
                    preload: "metadata",
                }
            }

            div {
                class: "body",
                lang: metadata.lang.as_deref(),
                dangerous_inner_html: "{post.html}",
            }

            if let Some(PostCta { href: to, enabled, name }) = metadata.cta.clone() {
                LinkButton { to, enabled, {name} }
            }
        }
    }
}
