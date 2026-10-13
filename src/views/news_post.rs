use std::sync::Arc;

use dioxus::prelude::*;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::components::link_button::LinkButton;
use crate::Route;

const NEWS_POST_STYLE: Asset = asset!("/assets/styles/news-post.scss");

/// A newsletter post: the front-matter fields plus the body rendered to HTML.
///
/// Only `title` and `html` are guaranteed; every other front-matter field is
/// optional so a sparsely tagged post still renders.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Post {
    /// The markdown body (front matter excluded) rendered to HTML.
    pub html: String,
    pub metadata: PostMetadata,
    pub reading_minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostMetadata {
    pub title: String,
    /// ISO date (`2026-03-02`), exactly as written in the front matter.
    pub date: Option<Date>,
    pub author: PostAuthor,
    /// Category slug (`conferencias`, `hub`, ...).
    pub category: Option<String>,
    /// Language of the post (`ca`, `es`), for the body's `lang` attribute.
    pub lang: Option<String>,
    pub description: Option<String>,
    /// Cover image URL.
    pub image: Option<String>,
    /// Optional video URL shown under the cover.
    pub video: Option<String>,
    pub cta: Option<PostCta>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostAuthor {
    name: String,
    slug: String,
    avatar: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostCta {
    name: String,
    href: String,
    enabled: bool,
}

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
    let date = metadata.date.as_ref().and_then(|raw| {
        let human = format_date(raw)?;
        Some((raw.to_owned(), human))
    });
    let category = metadata.category.as_deref().map(category_label);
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
                if let Some(category) = category {
                    span { class: "news-post__category", {category} }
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
                    if let Some((iso, human)) = date {
                        time { datetime: "{iso}", {human} }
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

/// `2026-03-02` → `2 de març de 2026` (`15 d’abril de 2024` before a vowel).
fn format_date(date: &Date) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "gener", "febrer", "març", "abril", "maig", "juny", "juliol", "agost", "setembre",
        "octubre", "novembre", "desembre",
    ];
    let month = MONTHS[usize::try_from(date.month() - 1).ok()?];
    let de = if month.starts_with(['a', 'o']) {
        "d’"
    } else {
        "de "
    };
    Some(format!("{} {de}{month} de {}", date.day(), date.year()))
}

/// Display name for a WordPress category slug; unknown slugs are capitalised.
fn category_label(slug: &str) -> String {
    match slug {
        "conferencias" => "Conferències".into(),
        "actividades" => "Activitats".into(),
        "formaciones" => "Formacions".into(),
        "memenginy" => "MEMEnginy".into(),
        "hub" => "Hub".into(),
        "networking" => "Networking".into(),
        other => {
            let mut chars = other.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
    }
}

#[get("/api/news/:slug")]
async fn render_post(slug: String) -> Result<Arc<Post>, ServerFnError> {
    server::get_post(&slug)
        .await
        .ok_or_else(|| ServerFnError::new("Error"))
}

#[cfg(feature = "server")]
mod server {
    use std::path::PathBuf;
    use std::sync::{Arc, LazyLock};

    use quick_cache::sync::Cache;

    use super::Post;

    static POST_CACHE: LazyLock<Cache<String, Arc<Post>>> = LazyLock::new(|| Cache::new(64));

    /// Words per minute used for the reading-time estimate.
    const READING_SPEED: usize = 200;
    const CONTENT_DIR: &str = "content/news";

    pub async fn get_post(slug: &str) -> Option<Arc<Post>> {
        POST_CACHE
            .get_or_insert_async(slug, async { fetch_post(slug).await.ok_or(()) })
            .await
            .ok()
    }

    async fn fetch_post(slug: &str) -> Option<Arc<Post>> {
        let path = parse_post_path(slug)?;
        parse_post(&tokio::fs::read_to_string(path).await.ok()?).map(Arc::new)
    }

    /// Maps a slug to its markdown file, rejecting anything that could
    /// escape the content directory.
    fn parse_post_path(slug: &str) -> Option<PathBuf> {
        let valid = !slug.is_empty()
            && slug
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
        valid.then(|| PathBuf::from(CONTENT_DIR).join(format!("{slug}.md")))
    }

    fn parse_post(src: &str) -> Option<Post> {
        let (front, body) = split_front_matter(src)?;
        let metadata = yaml_serde::from_str(front).ok()?;

        let html = markdown::to_html_with_options(body, &markdown::Options::gfm()).ok()?;
        let words = body.split_whitespace().count();

        Some(Post {
            reading_minutes: words.div_ceil(READING_SPEED).max(1) as u32,
            html,
            metadata,
        })
    }

    /// Splits `---\n<front matter>\n---\n<body>` into `(frontmatter, body)`.
    fn split_front_matter(src: &str) -> Option<(&str, &str)> {
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        let src = src
            .strip_prefix("---\n")
            .or_else(|| src.strip_prefix("---\r\n"))?;

        src.split_once("\n---\n")
            .or_else(|| src.split_once("\r\n---\r\n"))
    }
}
