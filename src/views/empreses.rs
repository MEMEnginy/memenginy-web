use std::sync::Arc;

use dioxus::prelude::*;

use crate::{
    components::{
        lead_form::LeadFormSection,
        news_post::PostGrid,
        panel_grid::{Panel, PanelGrid, VerticalSide},
        seo::Seo,
        title::{SubsecTitle, Title},
    },
    views::Sponsors2026,
    Route,
};

const EMPRESES_STYLE: Asset = asset!("/assets/styles/empreses.scss");
// El mateix full que carrega `LinkButton`, per al botó flotant.
const LINK_BUTTON_STYLE: Asset = asset!("/assets/styles/link-button.scss");
// Amaga el botó flotant mentre el formulari ja es veu.
const LEAD_FORM_VISIBILITY_JS: Asset = asset!("/assets/scripts/lead-form-visibility.js");
const MAILTO_LINK: &str = "mailto:empresas@memenginy.cat?subject=Atendre%20MEMEnginy%202027";

// Quan tinguis les imatges, descomenta això i els `PanelGrid` de sota:
const STANDS: Asset = asset!("/assets/stands.webp");
const ENTREVISTES: Asset = asset!("/assets/entrevistes.webp");
const MEDIS: Asset = asset!("/assets/medis.webp");
const PONENCIES: Asset = asset!("/assets/ponencies.webp");
const ESCAPE_ROOM: Asset = asset!("/assets/escape_room.webp");
const WORKSHOPS: Asset = asset!("/assets/workshops.webp");

#[component]
pub fn Empreses() -> Element {
    rsx! {
        Seo {
            title: "Empreses: stand i entrevistes 1 a 1 – MEMEnginy",
            description: "Participa a la MEMEnginy27 amb un stand, entrevista estudiants de grau i màster 1 a 1 i connecta amb el talent de l'Escola d'Enginyeria de la UAB.",
        }
        document::Stylesheet { href: EMPRESES_STYLE }
        section { class: "section",
            Title { title: "Per què no hi podeu faltar",
                p {
                    "La MEMEnginy és el congrés capdavanter: ser-hi no és opcional. \
                     Fes el "
                    Link { to: "#formulari", strong { "nostre formulari" } }
                    " o escriu-nos a "
                    Link { to: MAILTO_LINK.to_string(), strong { "empresas@memenginy.cat" } }
                    "."
                }
            }
            SubsecTitle { title: "Connectem empreses amb el personal del futur",
                PostGrid {
                    origin: Route::Empreses {},
                    slugs: Arc::new([
                        "la-memenginy-2026-reunira-80-empreses-1-500-participants-i-programara-1-000-entrevistes-rapides-de-feina".into(),
                        "programa-memenginy-2026-30-activitats-8-espais-enginyeria-uab".into()
                    ])
                }
                div { class: "body empreses-text",
                    p {
                        "Aquesta serà la tretzena edició de la MEMEnginy, el dia en què es coneix \
                         el talent de l'escola d'enginyeria de la UAB; podràs tenir uns stand \
                         propi, entrevistar 1 a 1 amb estudiants de grau i màster, i gaudir de \
                         la cobertura mediàtica de l'escola. Es farà el dia 18 de marc a \
                         l'escola d'enginyeria. A l'edició del 2026 vam gaudir d'unes 80 \
                         empreses, unes 1000 entrevistes 1 a 1 en un sol dia, i havien repetit \
                         el 61% de les empreses."
                    }
                    p { "Pots tenir:" }
                    ul {
                        li { "Stand tota la jornada." }
                        li {
                             "Entrevistes 1 a 1 amb estudiants que encaixen preparades abans \
                              del dia."
                        }
                        li { "Visibilitat a les xarxes i els canals de la facultat." }
                        li {
                            "Més enllà del 18 de març, podràs participar en TecnoDays, reptes \
                             de la UAB THE HACK! i altres activitats de la facultat."
                        }
                    }
                }
            }
            SubsecTitle { title: "Projecta la teva imatge",
                PanelGrid {
                    vertical_side: VerticalSide::Left,
                    vertical: Panel::new(STANDS, "Stands"),
                    top: Panel::new(ENTREVISTES, "Entrevistes 1 a 1"),
                    bottom: Panel::new(MEDIS, "Medis i Xarxes"),
                }
            }
            SubsecTitle { title: "Activitats per tothom",
                PanelGrid {
                    vertical_side: VerticalSide::Right,
                    vertical: Panel::new(PONENCIES, "Ponències"),
                    top: Panel::new(ESCAPE_ROOM, "Escape Room"),
                    bottom: Panel::new(WORKSHOPS, "Workshops"),
                }
            }
            div { id: "formulari", class: "empreses-form",
                SubsecTitle { title: "Vols més informació?",
                    div { class: "body empreses-form__intro",
                        p {
                            "Hi ha diferents nivells de participació (Platí, Or, Plata i PIMES). \
                             Omple el formulari i t'enviem el dossier amb el detall."
                        }
                        ul {
                            li { strong { "Novembre de 2026:" } " s'obre la reserva d'estands." }
                            li { strong { "Dijous 18 de març de 2027:" } " MEMEnginy a l'Escola d'Enginyeria." }
                        }
                    }
                }
                LeadFormSection {}
            }
            SubsecTitle { title: "Els nostres sponsors de 2026 — sereu el següent?",
                Sponsors2026 {}
            }
            // Baixa al formulari. És un `a` normal i no un `LinkButton`: el
            // `Link` del router podria tractar `#formulari` com una ruta i
            // canviar de pàgina en lloc de desplaçar-se.
            div { class: "patrocini-fab",
                document::Stylesheet { href: LINK_BUTTON_STYLE }
                document::Script { src: LEAD_FORM_VISIBILITY_JS, defer: true }
                a {
                    class: "link-button link-button-2",
                    href: "#formulari",
                    "Contacta'ns!"
                }
            }
        }
    }
}
