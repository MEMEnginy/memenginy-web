use std::sync::{Arc, OnceLock};

use dioxus::prelude::*;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

static NEWS_ASSETS: OnceLock<&'static [Asset]> = OnceLock::new();

/// Registra la llista de recursos de les novetats generada pel `build.rs` del
/// paquet principal. S'ha de cridar a l'arrencada abans de renderitzar o
/// servir cap article.
pub fn register_news_assets(assets: &'static [Asset]) {
    let _ = NEWS_ASSETS.set(assets);
}

/// URL del recurs `index` de `NEWS_ASSETS`, o `None` si l'índex no existeix.
///
/// Els `Asset` no es poden enviar del servidor al client (la seva ruta depèn
/// de la compilació), així que les metadades només porten l'índex i cada costat
/// el resol amb la seva pròpia llista.
pub fn news_asset_url(index: usize) -> Option<String> {
    NEWS_ASSETS
        .get()
        .and_then(|assets| assets.get(index))
        .map(ToString::to_string)
}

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

/// Tot el que necessita una targeta de la llista: les metadades i el temps de
/// lectura, però no el cos de l'article. Així la llista no incrusta l'HTML de
/// tots els articles a la pàgina (hidratació) ni els fa baixar en navegar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostSummary {
    pub metadata: PostMetadata,
    pub reading_minutes: u32,
}

#[cfg(feature = "server")]
impl Post {
    /// La versió sense cos d'aquest article, per a les targetes.
    pub fn summary(&self) -> PostSummary {
        PostSummary {
            metadata: self.metadata.clone(),
            reading_minutes: self.reading_minutes,
        }
    }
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
    /// Cover image: index into `NEWS_ASSETS`.
    pub image: Option<usize>,
    /// Optional video shown under the cover: index into `NEWS_ASSETS`.
    pub video: Option<usize>,
    pub cta: Option<PostCta>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostAuthor {
    pub name: String,
    pub slug: String,
    /// Index into `NEWS_ASSETS`.
    pub avatar: usize,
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

/// Les metadades d'un article sense el cos (vegeu `PostSummary`), per a les
/// targetes de les llistes. Surt de la mateixa memòria cau que `render_post`.
#[get("/api/news/:slug/summary")]
pub async fn render_post_summary(slug: String) -> Result<PostSummary, ServerFnError> {
    server::get_post(&slug)
        .await
        .map(|post| post.summary())
        .ok_or_else(|| ServerFnError::new("Error"))
}

/// Slug and date of every post that parses, newest first, for the sitemap.
#[cfg(feature = "server")]
pub async fn list_entries() -> Option<Vec<(String, Option<Date>)>> {
    server::list_entries().await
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

    use jiff::civil::Date;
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

    pub async fn list_slugs() -> Option<Arc<[String]>> {
        let entries = list_entries().await?;
        Some(entries.into_iter().map(|(slug, _)| slug).collect())
    }

    /// Reads `CONTENT_DIR` and sorts by date. Each post goes through
    /// `get_post`, so the cards that load them next hit the cache, and a post
    /// that fails to parse is left out instead of becoming a broken card.
    pub async fn list_entries() -> Option<Vec<(String, Option<Date>)>> {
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
        Some(posts.into_iter().map(|(date, slug)| (slug, date)).collect())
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
            *cat = category_label(cat);
        }

        let html = markdown::to_html_with_options(body, &markdown::Options::gfm()).ok()?;
        let html = resolve_asset_links(&html);
        let words = body.split_whitespace().count();

        Some(Post {
            reading_minutes: words.div_ceil(READING_SPEED).max(1) as u32,
            html,
            metadata,
        })
    }

    /// Prefix amb què el markdown fa referència a un recurs de `NEWS_ASSETS`:
    /// `![](/__asset/21)` o `[vídeo](/__asset/28)`. És una ruta relativa perquè
    /// `markdown` descarta els protocols que no coneix.
    const ASSET_LINK_PREFIX: &str = "/__asset/";

    /// Substitueix cada `/__asset/<índex>` de l'HTML per la URL del recurs. Un
    /// índex que no existeix es deixa tal qual (un enllaç trencat visible).
    fn resolve_asset_links(html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;
        while let Some(at) = rest.find(ASSET_LINK_PREFIX) {
            let (before, after) = rest.split_at(at);
            out.push_str(before);
            let after = &after[ASSET_LINK_PREFIX.len()..];
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            match after[..digits].parse().ok().and_then(super::news_asset_url) {
                Some(url) => out.push_str(&url),
                // Índex absent o fora de rang: es deixa el text original.
                None => {
                    out.push_str(ASSET_LINK_PREFIX);
                    out.push_str(&after[..digits]);
                }
            }
            rest = &after[digits..];
        }
        out.push_str(rest);
        out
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
