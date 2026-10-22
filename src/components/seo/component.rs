//! SEO de cada pàgina: títol, descripció, URL canònica, Open Graph i Twitter
//! Card, més un ajudant per al JSON-LD (dades estructurades).

use dioxus::prelude::*;

use crate::Route;

/// Origen públic de la web, sense barra final. Serveix per construir les URL
/// absolutes (canònica, `og:url`, `og:image`, sitemap...). És el mateix domini
/// que declara `public/robots.txt`: si canvia, cal canviar-lo als dos llocs i
/// a `CANONICAL_HOST` de `src/canonical_host.rs`.
///
/// Amb `www`, perquè és el domini que ja té indexat Google i el que fan servir
/// els enllaços existents (la web anterior ja redirigia `memenginy.cat` cap a
/// `www.memenginy.cat`).
pub const SITE_URL: &str = "https://www.memenginy.cat";
pub const SITE_NAME: &str = "MEMEnginy";
/// Nom alternatiu del lloc per al JSON-LD `WebSite` (el que Google pot mostrar
/// si no n'hi ha prou amb `SITE_NAME`). No hi poseu el nom de l'edició
/// («MEMEnginy27»): canvia cada any.
pub const SITE_ALTERNATE_NAME: &str = "MEMEnginy UAB";

/// Imatge de previsualització quan la pàgina no en té una de pròpia, perquè
/// cap enllaç compartit surti sense imatge. És un JPEG de 1200×630 (la mida
/// recomanada per a Open Graph); es va retallar del bàner de l'inici.
/// Els rastrejadors socials no sempre accepten WebP, per això no és el bàner.
pub const DEFAULT_IMAGE: Asset = asset!("/assets/og-image.jpg");
/// Mides de `DEFAULT_IMAGE`, per a `og:image:width` i `og:image:height`.
const DEFAULT_IMAGE_SIZE: (&str, &str) = ("1200", "630");
/// Descripció de `DEFAULT_IMAGE` (`og:image:alt`).
const DEFAULT_IMAGE_ALT: &str =
    "Lletres gegants de la MEMEnginy a l'edifici de l'Escola d'Enginyeria de la UAB";

/// URL absoluta: deixa passar les que ja ho són i afegeix `SITE_URL` a les
/// rutes del mateix lloc (`/empreses`, `/assets/logo.svg`...). Els rastrejadors
/// socials solen ignorar les URL relatives.
pub fn absolute_url(path: &str) -> String {
    if path.starts_with("http://") || path.starts_with("https://") {
        path.to_string()
    } else {
        format!("{SITE_URL}/{}", path.trim_start_matches('/'))
    }
}

/// Metadades de la pàgina: s'ha de posar a totes les vistes, un cop per vista.
///
/// La URL canònica i `og:url` surten de la ruta actual, així que no es poden
/// desquadrar de l'adreça real. El `<title>` ha de venir complet (ja amb el
/// sufix «– MEMEnginy» si cal).
///
/// Les metadades han de ser al `<head>` de la primera resposta del servidor.
/// Funciona mentre no s'activi `enable_out_of_order_streaming()`: amb el
/// streaming, el que es renderitza dins d'un component suspès ja no arriba al
/// `<head>` inicial.
#[component]
pub fn Seo(
    /// Títol de la pàgina (~60 caràcters com a màxim).
    #[props(into)]
    title: String,
    /// Descripció (~150 caràcters).
    #[props(into)]
    description: String,
    /// Imatge de previsualització: URL absoluta o ruta del mateix lloc. Si és
    /// buida es fa servir la imatge per defecte.
    #[props(into, default)]
    image: String,
    /// Text alternatiu de `image` (`og:image:alt`). Amb la imatge per defecte
    /// es fa servir la descripció d'aquesta; amb una imatge pròpia i sense
    /// text, no es posa cap `og:image:alt`.
    #[props(into, default)]
    image_alt: String,
    /// Valor d'`og:type`: `website` o `article`.
    #[props(default = "website")]
    kind: &'static str,
    /// Data de publicació ISO (`2026-03-02`), només per als articles.
    #[props(into, default)]
    published: String,
    /// Pàgina que no s'ha d'indexar (404...): sense canònica ni `og:url`.
    #[props(default)]
    noindex: bool,
) -> Element {
    // Sense la cadena de consulta (`?from=...`): totes les variants d'una
    // pàgina comparteixen la mateixa canònica.
    let route = use_route::<Route>().to_string();
    let url = absolute_url(route.split('?').next().unwrap_or(&route));
    // Només de la imatge per defecte en sabem les mides i la descripció.
    let default_image = image.is_empty();
    let image = if default_image {
        absolute_url(&DEFAULT_IMAGE.to_string())
    } else {
        absolute_url(&image)
    };
    let image_alt = if default_image {
        DEFAULT_IMAGE_ALT.to_string()
    } else {
        image_alt
    };

    rsx! {
        document::Title { {title.clone()} }
        document::Meta { name: "description", content: description.clone() }

        if noindex {
            document::Meta { name: "robots", content: "noindex" }
        } else {
            document::Link { rel: "canonical", href: url.clone() }
            document::Meta { property: "og:url", content: url }
        }

        document::Meta { property: "og:type", content: kind }
        document::Meta { property: "og:site_name", content: SITE_NAME }
        document::Meta { property: "og:locale", content: "ca_ES" }
        document::Meta { property: "og:title", content: title.clone() }
        document::Meta { property: "og:description", content: description }
        document::Meta { property: "og:image", content: image }
        if !image_alt.is_empty() {
            document::Meta { property: "og:image:alt", content: image_alt.clone() }
            document::Meta { name: "twitter:image:alt", content: image_alt }
        }
        if default_image {
            document::Meta { property: "og:image:width", content: DEFAULT_IMAGE_SIZE.0 }
            document::Meta { property: "og:image:height", content: DEFAULT_IMAGE_SIZE.1 }
        }
        document::Meta { name: "twitter:card", content: "summary_large_image" }

        if !published.is_empty() {
            document::Meta { property: "article:published_time", content: published }
        }
    }
}

/// Un bloc de dades estructurades (`<script type="application/ld+json">`).
#[component]
pub fn JsonLd(data: serde_json::Value) -> Element {
    // Dins d'un `<script>` el text no s'escapa: un `</script>` a les dades
    // tancaria l'etiqueta abans d'hora, així que se substitueix cada `<`.
    let json = data.to_string().replace('<', "\\u003c");
    rsx! {
        document::Script { r#type: "application/ld+json", {json} }
    }
}
