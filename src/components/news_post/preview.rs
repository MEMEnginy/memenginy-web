use std::sync::Arc;

use dioxus::prelude::*;

use web_components::back_link::{back_param, BackRoute};
use super::{PostByline, PostCategory};
use web_data::news_post::{news_asset_url, render_post_summary};

/// Ruta que pot construir l'enllaç cap a un article de novetats.
pub trait NewsPostRoute: BackRoute {
    fn news_post(slug: String, from: Option<String>) -> Self;
}

/// Targeta d'un article per a la llista de novetats: portada, categoria,
/// títol, entradeta, i autor i data.
///
/// Carrega només les metadades amb `render_post_summary` (sense el cos de
/// l'article, que faria créixer la pàgina i la hidratació amb cada article).
/// Suspèn mentre carrega: s'ha de fer servir dins d'un `SuspenseBoundary`.
///
/// `origin` és la pàgina on es mostra la targeta: l'article enllaçat hi
/// tornarà amb «←» (vegeu `back_param`).
#[component]
pub fn PostPreview<R: NewsPostRoute>(slug: ReadSignal<String>, origin: R) -> Element {
    let post = use_server_future(move || render_post_summary(slug()))?;

    // Si un article no es pot carregar, no surt a la llista en lloc de deixar
    // una targeta trencada.
    let Some(Ok(post)) = post() else {
        return VNode::empty();
    };
    let metadata = &post.metadata;

    rsx! {
        article { class: "news-card",
            if let Some(src) = metadata.image.and_then(news_asset_url) {
                // Mateix truc que la portada de l'article: la imatge sencera
                // al mig i difuminada al fons, sense retallar-la.
                figure {
                    class: "news-card__cover",
                    style: "--cover: url(\"{src}\")",
                    img {
                        src,
                        alt: "Imatge de la notícia «{metadata.title}»",
                        loading: "lazy",
                        decoding: "async",
                    }
                }
            }
            div { class: "news-card__body",
                if let Some(category) = &metadata.category {
                    PostCategory { category: category.clone(), compact: true }
                }
                h2 { class: "news-card__title",
                    // L'únic enllaç de la targeta; amb CSS s'estén per tota la
                    // targeta, així s'hi pot clicar a qualsevol lloc.
                    Link {
                        to: R::news_post(slug(), back_param(origin.clone())),
                        "{metadata.title}"
                    }
                }
                if let Some(description) = &metadata.description {
                    p { class: "news-card__excerpt", {description.clone()} }
                }
                PostByline {
                    author: metadata.author.clone(),
                    date: metadata.date,
                    reading_minutes: post.reading_minutes,
                    compact: true,
                }
            }
        }
    }
}

/// Una targeta per article, de més nou a més antic. `origin` és la pàgina on
/// es mostra la graella (vegeu `PostPreview`).
///
/// Cada targeta té el seu propi `SuspenseBoundary`. Si en compartissin un amb
/// la llista que les conté, aquest es tornaria a suspendre després d'haver-se
/// mostrat, i en sortir de la pàgina abans que acabés de carregar, Dioxus 0.7
/// alliberaria dues vegades els mateixos `ElementId` i trencaria la navegació.
#[component]
pub fn PostGrid<R: NewsPostRoute>(slugs: Arc<[String]>, origin: R) -> Element {
    rsx! {
        div { class: "news-grid",
            for slug in slugs.iter() {
                SuspenseBoundary { key: "{slug}", fallback: |_| rsx! {},
                    PostPreview { slug: slug.clone(), origin: origin.clone() }
                }
            }
        }
    }
}
