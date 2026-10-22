use std::str::FromStr;

use dioxus::prelude::*;

use crate::Route;

const BACK_LINK_SCSS: Asset = asset!("/assets/styles/back-link.scss");

/// Les dues últimes pàgines per les quals s'ha navegat dins del web (vegeu
/// `use_track_previous_route`). Només existeix al client: al servidor, i en
/// obrir una adreça directament, `previous` és `None`.
#[derive(Default)]
struct Trail {
    previous: Option<Route>,
    current: Option<Route>,
}

static TRAIL: GlobalSignal<Trail> = Signal::global(Trail::default);

/// Recorda la pàgina anterior de la navegació dins del web, perquè `BackLink`
/// sàpiga si pot tornar-hi amb l'historial del navegador. S'ha de cridar una
/// vegada, des del disseny (`AppLayout`) que envolta totes les pàgines.
pub fn use_track_previous_route() {
    let route = use_route::<Route>();
    use_effect(use_reactive!(|route| {
        let mut trail = TRAIL.write();
        if trail.current.as_ref() != Some(&route) {
            trail.previous = trail.current.take();
            trail.current = Some(route);
        }
    }));
}

/// Enllaç de tornada («← Inici», «← Novetats»...) de les pàgines que no són a
/// la barra de navegació.
///
/// On torna es decideix així, per ordre:
///
/// 1. `from`: el paràmetre d'URL `?from=/novetats` amb què la pàgina d'origen
///    ha enllaçat aquesta (vegeu `back_param`). Només s'accepta si és una
///    pàgina de la barra de navegació; qualsevol altra cosa (una adreça
///    externa, `//altre.web`, un valor inventat...) s'ignora, així l'enllaç
///    mai no pot dur fora del web.
/// 2. `fallback`: quan no hi ha `from` o no és vàlid (p. ex. s'ha obert
///    l'adreça directament). Cada pàgina tria el seu: la galeria torna a
///    l'inici i les notícies, a `Novetats`.
///
/// Si el destí és justament la pàgina des d'on s'ha arribat (la pàgina
/// anterior de la navegació dins del web), no s'obre una entrada nova de
/// l'historial sinó que es fa servir «enrere» del navegador. Així Dioxus
/// restaura la posició de desplaçament d'aquella pàgina. En qualsevol altre cas
/// (adreça oberta directament, enllaç compartit...) és un enllaç normal, i mai
/// no fa «enrere» cap a fora del web.
///
/// No es fa servir la capçalera `Referer`: molts navegadors la retallen o
/// l'ometen, no existeix en navegar des del router del client (només es veu
/// en la primera càrrega, i llavors renderitzat al servidor i hidratació
/// podrien discrepar) i no es pot posar en un enllaç compartit.
#[component]
pub fn BackLink(
    /// Destí quan no hi ha un `from` vàlid.
    fallback: Route,
    /// Valor del paràmetre d'URL `from`, tal com el rep la ruta.
    #[props(default)]
    from: Option<String>,
) -> Element {
    let to = from.as_deref().and_then(parse_origin).unwrap_or(fallback);
    let label = label(&to).unwrap_or("Enrere");
    let navigator = use_navigator();

    rsx! {
        document::Stylesheet { href: BACK_LINK_SCSS }
        Link {
            class: "back-link",
            to: to.clone(),
            // Amb `onclick_only` el clic el gestionem nosaltres; amb tecles
            // modificadores (obrir en una pestanya nova...) `Link` deixa fer
            // el navegador, i l'`href` continua sent correcte.
            onclick_only: true,
            onclick: move |_| {
                if TRAIL.peek().previous.as_ref() == Some(&to) {
                    navigator.go_back();
                } else {
                    navigator.push(to.clone());
                }
            },
            "← {label}"
        }
    }
}

/// El valor de `from` que cal posar a la ruta de destí per tornar a `origin`:
/// `Route::Galeria { from: back_param(Route::Home {}) }` duu a `/galeria?from=/`
/// i `Route::NewsPost { slug, from: back_param(Route::Empreses {}) }`, a
/// `/<slug>?from=/empreses`.
///
/// Les rutes que no es poden usar com a destí de tornada (vegeu
/// `label`) donen `None`, i la pàgina de destí farà servir el seu `fallback`.
pub fn back_param(origin: Route) -> Option<String> {
    label(&origin).map(|_| origin.to_string())
}

/// Interpreta `from` com una ruta del web; `None` si no ho és o si no és una
/// de les pàgines on s'accepta tornar.
fn parse_origin(from: &str) -> Option<Route> {
    // `Route::from_str` accepta qualsevol camí (la ruta comodí `/:..segments`
    // ho agafa tot), així que el que decideix és `label`, no el parseig.
    Route::from_str(from)
        .ok()
        .filter(|route| label(route).is_some())
}

/// Text de l'enllaç per a cada pàgina on es pot tornar: les de la barra de
/// navegació (mateixos noms). Les altres (articles, galeria, `/hub`, 404...)
/// no són un destí de tornada vàlid.
fn label(route: &Route) -> Option<&'static str> {
    Some(match route {
        Route::Home {} => "Inici",
        Route::Conferencies {} => "Conferències",
        Route::Activitats {} => "Activitats",
        Route::Empreses {} => "Empreses",
        Route::LEscola {} => "L’Escola",
        Route::Novetats {} => "Novetats",
        Route::Faqs {} => "FAQs",
        _ => return None,
    })
}
