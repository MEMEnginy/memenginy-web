use std::sync::Arc;

use dioxus::prelude::*;

use super::not_found::respond_not_found;
use crate::components::back_link::BackLink;
use crate::components::link_button::LinkButton;
use crate::components::news_post::{PostByline, PostCategory, NEWS_POST_STYLE};
use crate::components::seo::{absolute_url, JsonLd, Seo, SITE_NAME};
use crate::components::title::Title;
use crate::data::news_post::{news_asset_url, render_post, Post, PostCta};
use crate::Route;

/// Logo de la web, per a l'editor del JSON-LD.
const LOGO: Asset = asset!("/assets/logo_gradient.svg");
/// Google recomana titulars de com a molt 110 caràcters.
const MAX_HEADLINE_CHARS: usize = 110;

/// `from` és el paràmetre d'URL `?from=` amb la pàgina des d'on s'ha enllaçat
/// l'article (vegeu `back_param`); decideix on porta «←». Sense ell (o amb un
/// valor no vàlid), a `Novetats`.
#[component]
pub fn NewsPost(slug: ReadSignal<String>, from: ReadSignal<Option<String>>) -> Element {
    rsx! {
        document::Stylesheet { href: NEWS_POST_STYLE }
        // Així no perdem tota la web mentre carrega la secció
        SuspenseBoundary {
            fallback: |_| rsx! { section { class: "section" } },
            PostLoader { slug, from }
        }
    }
}

#[component]
fn PostLoader(slug: ReadSignal<String>, from: ReadSignal<Option<String>>) -> Element {
    // Suspends until the server future resolves, so the match below only
    // ever sees a finished value.
    let post = use_server_future(move || render_post(slug()))?;

    match post() {
        Some(Ok(post)) => rsx! { PostView { post, slug: slug(), from: from() } },
        Some(Err(_)) => rsx! { NotFound { from: from() } },
        // Unreachable after the `?` above, but `Resource` still yields an `Option`.
        None => VNode::empty(),
    }
}

#[component]
fn NotFound(from: Option<String>) -> Element {
    // Sense això la pàgina d'error sortiria amb un 200 (un «soft 404»).
    respond_not_found();

    rsx! {
        Seo {
            title: "Notícia no trobada – MEMEnginy",
            description: "L'enllaç és incorrecte o la notícia ja no està disponible.",
            noindex: true,
        }
        section { class: "section news-post",
            Title {
                title: "No hem trobat aquesta notícia",
                before: rsx! { NewsBackLink { from } },
                p { class: "status-text",
                    "Pot ser que l'enllaç sigui incorrecte o que la notícia ja no estigui disponible."
                }
            }
        }
    }
}

/// Les notícies tornen a la pàgina des d'on s'hi ha arribat (`from`) i, si no
/// n'hi ha (adreça oberta directament, enllaç compartit, valor no vàlid), a
/// `Novetats`.
#[component]
fn NewsBackLink(from: Option<String>) -> Element {
    rsx! {
        BackLink { fallback: Route::Novetats {}, from }
    }
}

#[component]
fn PostView(post: Arc<Post>, slug: String, from: Option<String>) -> Element {
    let metadata = &post.metadata;
    let page_title = format!("{} – {SITE_NAME}", metadata.title);
    let description = metadata
        .description
        .clone()
        .unwrap_or_else(|| format!("Notícia de la MEMEnginy: {}", metadata.title));
    let image = metadata.image.and_then(news_asset_url);
    let video = metadata.video.and_then(news_asset_url);
    let cover_alt = format!("Imatge de la notícia «{}»", metadata.title);
    let published = metadata.date.map(|date| date.to_string());

    let url = absolute_url(&Route::NewsPost { slug, from: None }.to_string());
    let headline: String = metadata.title.chars().take(MAX_HEADLINE_CHARS).collect();
    let mut article = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "NewsArticle",
        "mainEntityOfPage": { "@type": "WebPage", "@id": url },
        "headline": headline,
        "description": description,
        "author": { "@type": "Organization", "name": metadata.author.name },
        "publisher": {
            "@type": "Organization",
            "name": SITE_NAME,
            "logo": { "@type": "ImageObject", "url": absolute_url(&LOGO.to_string()) },
        },
    });
    if let Some(fields) = article.as_object_mut() {
        if let Some(date) = &published {
            fields.insert("datePublished".into(), date.clone().into());
        }
        if let Some(image) = &image {
            fields.insert("image".into(), vec![absolute_url(image)].into());
        }
        if let Some(lang) = &metadata.lang {
            fields.insert("inLanguage".into(), lang.clone().into());
        }
    }
    let breadcrumbs = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "BreadcrumbList",
        "itemListElement": [
            {
                "@type": "ListItem",
                "position": 1,
                "name": "Inici",
                "item": absolute_url(&Route::Home {}.to_string()),
            },
            {
                "@type": "ListItem",
                "position": 2,
                "name": "Novetats",
                "item": absolute_url(&Route::Novetats {}.to_string()),
            },
            { "@type": "ListItem", "position": 3, "name": metadata.title },
        ],
    });

    rsx! {
        Seo {
            title: page_title,
            description,
            image: image.clone().unwrap_or_default(),
            // Sense portada es fa servir la imatge per defecte i la seva descripció.
            image_alt: if image.is_some() { cover_alt.clone() } else { String::new() },
            kind: "article",
            published: published.unwrap_or_default(),
        }
        JsonLd { data: article }
        JsonLd { data: breadcrumbs }

        article { class: "section news-post",
            header {
                Title {
                    title: metadata.title.clone(),
                    before: rsx! {
                        NewsBackLink { from }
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
                    img { src, alt: cover_alt }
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
