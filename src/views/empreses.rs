use std::sync::Arc;

use dioxus::prelude::*;

use crate::components::{
    link_button::{LinkButton, LinkButtonColor},
    news_post::PostGrid,
    panel_grid::{Panel, PanelGrid, VerticalSide},
    sponsor_grid::SponsorGrid,
    title::{SubsecTitle, Title},
};

const EMPRESES_STYLE: Asset = asset!("/assets/styles/empreses.scss");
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
        document::Stylesheet { href: EMPRESES_STYLE }
        section { class: "section",
            Title { title: "Per què no hi podeu faltar",
                p {
                    "La MEMEnginy és el congrés capdavanter: ser-hi no és opcional. \
                     Escriu-nos a "
                    Link { to: MAILTO_LINK.to_string(), strong { "empresas@memenginy.cat" } }
                    "."
                }
            }
            SubsecTitle { title: "Connectem empreses amb el personal del futur",
                div { class: "subsec-news-list",
                    PostGrid { slugs: Arc::new([
                            "la-memenginy-2026-reunira-80-empreses-1-500-participants-i-programara-1-000-entrevistes-rapides-de-feina".into(),
                            "programa-memenginy-2026-30-activitats-8-espais-enginyeria-uab".into()
                        ])
                    }
                    div { class: "news-post__body empreses-text",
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
            }
            SubsecTitle { title: "Projecta la teva imatge",
                div { class: "subsec-news-list",
                    PanelGrid {
                        vertical_side: VerticalSide::Left,
                        vertical: Panel::new(STANDS, "Stands"),
                        top: Panel::new(ENTREVISTES, "Entrevistes 1 a 1"),
                        bottom: Panel::new(MEDIS, "Medis i Xarxes"),
                    }
                }
            }
            SubsecTitle { title: "Activitats per tothom",
                div { class: "subsec-news-list",
                    PanelGrid {
                        vertical_side: VerticalSide::Right,
                        vertical: Panel::new(PONENCIES, "Ponències"),
                        top: Panel::new(ESCAPE_ROOM, "Escape Room"),
                        bottom: Panel::new(WORKSHOPS, "Workshops"),
                    }
                }
            }
            SubsecTitle { title: "Els nostres sponsors de 2026 — sereu el següent?",
                div { class: "subsec-news-list",
                    SponsorGrid {
                        category: "platinum",
                        label: "Platí",
                        columns: 2,
                        mobile_columns: 1,
                        logo_width: "16rem",
                        logo_height: "8rem",
                    }
                    SponsorGrid {
                        category: "gold",
                        label: "Or",
                        columns: 3,
                        mobile_columns: 2,
                        logo_width: "14rem",
                        logo_height: "6.5rem",
                    }
                    SponsorGrid {
                        category: "silver",
                        label: "Plata",
                        columns: 4,
                        mobile_columns: 2,
                        logo_width: "12rem",
                        logo_height: "6rem",
                    }
                    SponsorGrid {
                        category: "bronce",
                        label: "Bronze",
                        columns: 5,
                        mobile_columns: 3,
                        logo_width: "9rem",
                        logo_height: "4.5rem",
                    }
                    SponsorGrid {
                        category: "healthy-partners",
                        label: "Healthy Partners",
                        columns: 5,
                        mobile_columns: 3,
                        logo_width: "16rem",
                        logo_height: "8rem",
                    }
                    SponsorGrid {
                        category: "media-partners",
                        label: "Media Partners",
                        columns: 5,
                        mobile_columns: 3,
                        logo_width: "16rem",
                        logo_height: "8rem",
                    }
                    SponsorGrid {
                        category: "collaboradors",
                        label: "Col·laboradors",
                        columns: 5,
                        mobile_columns: 3,
                        logo_width: "16rem",
                        logo_height: "8rem",
                    }
                }
            }
            div { class: "patrocini-fab",
                LinkButton {
                    to: MAILTO_LINK,
                    color: LinkButtonColor::Secondari,
                    "Contacta'ns!"
                }
            }
        }
    }
}
