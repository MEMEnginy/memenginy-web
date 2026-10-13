//! Peces d'un article de novetats, compartides entre la llista (`PostPreview`)
//! i la pàgina de l'article (`PostView`).

mod byline;
mod category;
mod preview;

pub use byline::*;
pub use category::*;
pub use preview::*;

use dioxus::prelude::*;

/// Full d'estils compartit per tots els components d'aquest mòdul i per les
/// vistes de novetats. Cada component l'enllaça; Dioxus només l'injecta un cop.
pub const NEWS_POST_STYLE: Asset = asset!("/assets/styles/news-post.scss");
