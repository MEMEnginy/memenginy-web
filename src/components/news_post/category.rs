use dioxus::prelude::*;

/// L'etiqueta de categoria que encapçala un article.
#[component]
pub fn PostCategory(
    category: String,
    /// Etiqueta més petita, per a les targetes de la llista.
    #[props(default)]
    compact: bool,
) -> Element {
    rsx! {
        span {
            class: "news-post__category",
            class: if compact { "news-post__category--compact" },
            {category}
        }
    }
}
