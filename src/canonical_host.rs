//! Redirigeix `memenginy.cat` cap a `www.memenginy.cat` amb una redirecció
//! permanent, perquè cada pàgina tingui una sola adreça (la de la URL canònica
//! i del sitemap) i no es repartiu els enllaços entre dos dominis.
//!
//! Només actua quan el domini de la petició és exactament `BARE_HOST`:
//! `localhost`, l'adreça IP o qualsevol altre nom passen de llarg. Si hi ha un
//! proxy davant (que ja redirigeix o que reescriu el `Host`), aquest
//! middleware no fa res de més.

use dioxus::server::axum::{
    extract::Request,
    http::{header, HeaderMap},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

/// Domini sense `www`, el que es redirigeix.
const BARE_HOST: &str = "memenginy.cat";
/// Domini canònic: ha de coincidir amb `SITE_URL` de `components/seo`.
const CANONICAL_HOST: &str = "www.memenginy.cat";

pub async fn redirect_to_canonical(request: Request, next: Next) -> Response {
    if host(request.headers()).is_some_and(|host| host.eq_ignore_ascii_case(BARE_HOST)) {
        let path = request
            .uri()
            .path_and_query()
            .map_or("/", |path_and_query| path_and_query.as_str());
        return Redirect::permanent(&format!("https://{CANONICAL_HOST}{path}")).into_response();
    }
    next.run(request).await
}

/// Domini que va escriure el visitant, sense port. Darrere d'un proxy
/// `X-Forwarded-Host` (si n'hi ha) en porta el valor original.
fn host(headers: &HeaderMap) -> Option<&str> {
    let value = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))?
        .to_str()
        .ok()?;
    // `X-Forwarded-Host` pot dur una llista: el primer és el del client.
    let first = value.split(',').next()?.trim();
    Some(first.split(':').next().unwrap_or(first))
}
