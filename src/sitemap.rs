//! `/sitemap.xml`, generat al servidor: les pàgines fixes més una entrada per
//! cada article de `content/news/`, amb la data de l'article com a `lastmod`.
//! L'inici i `/novetats` fan servir la data de l'article més nou.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use dioxus::server::axum::{http::header, response::IntoResponse};
use jiff::civil::Date;

use web_components::seo::absolute_url;
use web_data::news_post::list_entries;

use crate::Route;

/// Quant de temps es reaprofita el sitemap abans de tornar a llegir
/// `content/news/`.
const TTL: Duration = Duration::from_secs(60 * 60);

static CACHE: Mutex<Option<(Instant, Arc<str>)>> = Mutex::new(None);

pub async fn sitemap() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        cached_or_build().await.to_string(),
    )
}

async fn cached_or_build() -> Arc<str> {
    let hit = {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        cache
            .as_ref()
            .filter(|(built_at, _)| built_at.elapsed() < TTL)
            .map(|(_, xml)| xml.clone())
    };
    if let Some(xml) = hit {
        return xml;
    }

    let entries = list_entries().await;
    // Si no s'han pogut llegir els articles es respon igualment amb les
    // pàgines fixes, però no es guarda: el pròxim cop es torna a provar.
    let complete = entries.is_some();
    let xml: Arc<str> = build(entries.unwrap_or_default()).into();
    if complete {
        *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), xml.clone()));
    }
    xml
}

fn build(posts: Vec<(String, Option<Date>)>) -> String {
    let fixed = [
        Route::Home {},
        Route::Empreses {},
        Route::Conferencies {},
        Route::Activitats {},
        Route::LEscola {},
        Route::Novetats {},
        Route::Galeria { from: None },
        Route::Faqs {},
        // `/hub` no hi és: el servidor només en renderitza un `<iframe>` buit
        // (el contingut és a `app.memenginy.cat`), i una pàgina gairebé buida
        // al sitemap acaba com a «rastrejada, no indexada».
    ];

    // La pàgina d'inici i la llista de novetats canvien quan surt un article.
    let newest = posts.iter().filter_map(|(_, date)| *date).max();

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for route in fixed {
        let lastmod = matches!(route, Route::Home {} | Route::Novetats {})
            .then_some(newest)
            .flatten();
        // `Galeria` porta un `?` final buit (el paràmetre `from` és opcional).
        push_url(&mut xml, route.to_string().trim_end_matches('?'), lastmod);
    }
    for (slug, date) in posts {
        push_url(&mut xml, &Route::NewsPost { slug, from: None }.to_string(), date);
    }
    xml.push_str("</urlset>\n");
    xml
}

fn push_url(xml: &mut String, path: &str, lastmod: Option<Date>) {
    xml.push_str("  <url>\n    <loc>");
    xml.push_str(&xml_escape(&absolute_url(path)));
    xml.push_str("</loc>\n");
    if let Some(date) = lastmod {
        xml.push_str(&format!("    <lastmod>{date}</lastmod>\n"));
    }
    xml.push_str("  </url>\n");
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
