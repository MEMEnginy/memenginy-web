use dioxus::prelude::*;
use jiff::civil::Date;

use super::NEWS_POST_STYLE;
use crate::data::news_post::{format_date, news_asset_url, PostAuthor};

/// Autor, data i temps de lectura d'un article.
///
/// Tots tres camps són els de `Post`; el temps de lectura només surt a la
/// versió completa.
#[component]
pub fn PostByline(
    author: PostAuthor,
    date: Option<Date>,
    reading_minutes: u32,
    /// Versió reduïda per a les targetes: avatar i text més petits i sense el
    /// temps de lectura, perquè autor i data hi càpiguen en una línia.
    #[props(default)]
    compact: bool,
) -> Element {
    let avatar_size = if compact { "24" } else { "32" };

    rsx! {
        document::Stylesheet { href: NEWS_POST_STYLE }
        div {
            class: "news-post__meta",
            class: if compact { "news-post__meta--compact" },
            span { class: "news-post__author",
                if let Some(src) = news_asset_url(author.avatar) {
                    img {
                        class: "news-post__avatar",
                        src,
                        alt: "",
                        width: avatar_size,
                        height: avatar_size,
                    }
                }
                {author.name}
            }
            if let Some(date) = date {
                time { datetime: "{date}", {format_date(&date)} }
            }
            if !compact {
                span { "{reading_minutes} min de lectura" }
            }
        }
    }
}
