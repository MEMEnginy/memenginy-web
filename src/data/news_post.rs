use std::sync::Arc;

use dioxus::prelude::*;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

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
    pub name: String,
    pub slug: String,
    pub avatar: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostCta {
    pub name: String,
    pub href: String,
    pub enabled: bool,
}

/// `2026-03-02` → `2 de març de 2026` (`15 d’abril de 2024` before a vowel).
pub fn format_date(date: &Date) -> Option<String> {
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

/// Loads a post by its slug (the markdown file name without `.md`).
#[get("/api/news/:slug")]
pub async fn render_post(slug: String) -> Result<Arc<Post>, ServerFnError> {
    server::get_post(&slug)
        .await
        .ok_or_else(|| ServerFnError::new("Error"))
}

/// Slugs of every post that parses, newest first; undated posts go last.
#[get("/api/news")]
pub async fn list_posts() -> Result<Arc<[String]>, ServerFnError> {
    server::list_slugs()
        .await
        .ok_or_else(|| ServerFnError::new("Error"))
}

#[cfg(feature = "server")]
mod server {
    use std::path::PathBuf;
    use std::sync::{Arc, LazyLock};

    use quick_cache::sync::Cache;

    use super::{Post, PostMetadata};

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

    /// Reads `CONTENT_DIR` and sorts by date. Each post goes through
    /// `get_post`, so the cards that load them next hit the cache, and a post
    /// that fails to parse is left out instead of becoming a broken card.
    pub async fn list_slugs() -> Option<Arc<[String]>> {
        let mut entries = tokio::fs::read_dir(CONTENT_DIR).await.ok()?;
        let mut posts = Vec::new();

        while let Some(entry) = entries.next_entry().await.ok()? {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            let Some(slug) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if let Some(post) = get_post(slug).await {
                posts.push((post.metadata.date, slug.to_owned()));
            }
        }

        // `None < Some(_)`, so sorting in reverse puts undated posts last.
        posts.sort_unstable_by(|a, b| b.cmp(a));
        Some(posts.into_iter().map(|(_, slug)| slug).collect())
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
        let mut metadata = yaml_serde::from_str::<PostMetadata>(front).ok()?;

        if let Some(cat) = metadata.category.as_mut() {
            *cat = category_label(&cat);
        }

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
}
