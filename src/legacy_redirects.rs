//! Redireccions permanents (301) de les adreces del WordPress antic de
//! `memenginy.cat` cap a la pàgina equivalent de la web nova (23/10/2026, el dia
//! del canvi de DNS). Sense això, els enllaços que hi ha a LinkedIn, a correus i a
//! l'índex de Google acaben al 404.
//!
//! Els articles NO són aquí: conserven el mateix slug (`content/news/<slug>.md`)
//! i ja responen. El que es redirigeix són les pàgines i els arxius que la web
//! nova no té: les edicions per any, el programa, les categories, els arxius per
//! data, l'autor i el feed. La llista surt de l'API de WordPress del 22/10/2026
//! (29 pàgines, 21 articles) i de la còpia estàtica d'aquell dia.
//!
//! Va abans del router de Dioxus, com `canonical_host`: si la ruta no és antiga,
//! passa de llarg i la resol la web nova.

use dioxus::server::axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

pub async fn redirect_legacy(request: Request, next: Next) -> Response {
    if let Some(to) = legacy_target(request.uri().path()) {
        return Redirect::permanent(to).into_response();
    }
    next.run(request).await
}

/// Ruta nova d'una adreça del WordPress antic, o `None` si no és antiga.
pub fn legacy_target(path: &str) -> Option<&'static str> {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        ["soporte"] => Some("/faqs"),
        ["escola-enginyeria-uab"] => Some("/lescola"),
        ["los-10-anos"] => Some("/celebrant-els-10-anys-memenginy-a-la-uab"),
        ["home-evento-26-marc"] | ["voluntaris"] => Some("/"),
        // /edicions/, /edicions/v2026/, /edicions/v2026/<secció>/...
        ["edicions"] | ["edicions", _] => Some("/"),
        ["edicions", _, section, ..] => Some(section_target(section)),
        ["ediciones", ..] => Some("/"),
        // /programa/<secció>/ i /v2025/entrevistes/
        ["programa", section, ..] | ["v2025", section, ..] => Some(section_target(section)),
        ["programa"] | ["v2025"] => Some("/"),
        // Subpàgines d'activitats (`/activitats/jornada-connecta-...`)
        ["activitats", _, ..] => Some("/activitats"),
        // Arxius de WordPress: categories, autor, feed i arxius per data (/2026/03/)
        ["categoria", ..] | ["author", ..] | ["feed", ..] => Some("/novetats"),
        [year, ..] if is_year(year) => Some("/novetats"),
        _ => None,
    }
}

/// Secció d'una edició antiga (en català o castellà) → pàgina nova.
fn section_target(section: &str) -> &'static str {
    match section {
        "activitats" | "actividades" => "/activitats",
        "conferencies" | "conferencias" => "/conferencies",
        "empreses" | "empresas" | "entrevistes" | "entrevistas" | "entrevistes-1to1"
        | "entrevistas-1to1" => "/empreses",
        _ => "/",
    }
}

fn is_year(segment: &str) -> bool {
    segment.len() == 4 && segment.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::legacy_target;

    #[test]
    fn old_pages_go_to_their_new_page() {
        assert_eq!(legacy_target("/soporte/"), Some("/faqs"));
        assert_eq!(legacy_target("/escola-enginyeria-uab/"), Some("/lescola"));
        assert_eq!(legacy_target("/edicions/v2026/empreses/"), Some("/empreses"));
        assert_eq!(legacy_target("/edicions/v2024/conferencias/"), Some("/conferencies"));
        assert_eq!(legacy_target("/edicions/v2025/activitats/tallers/"), Some("/activitats"));
        assert_eq!(legacy_target("/edicions/v2026/"), Some("/"));
        assert_eq!(legacy_target("/programa/entrevistes-1to1/"), Some("/empreses"));
        assert_eq!(legacy_target("/2026/03/"), Some("/novetats"));
        assert_eq!(legacy_target("/categoria/hub/"), Some("/novetats"));
    }

    #[test]
    fn new_routes_and_posts_pass_through() {
        for path in ["/", "/empreses", "/activitats", "/novetats", "/faqs", "/hub", "/galeria",
            "/celebrant-els-10-anys-memenginy-a-la-uab/", "/sitemap.xml", "/assets/main.css"] {
            assert_eq!(legacy_target(path), None, "{path}");
        }
    }
}
