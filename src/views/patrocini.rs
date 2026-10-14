use std::sync::Arc;

use dioxus::prelude::*;

use crate::components::{
    news_post::PostGrid,
    title::{SubsecTitle, Title},
};

const PATROCINI_STYLE: Asset = asset!("/assets/styles/patrocini.scss");

#[component]
pub fn Patrocini() -> Element {
    rsx! {
        document::Stylesheet { href: PATROCINI_STYLE }
        section { class: "section",
            Title { title: "Per què no hi podeu faltar",
                p { "La MEMEnginy és el congrés capdavanter: ser-hi no és opcional." } }
            SubsecTitle { title: "Connectem empreses amb el personal del futur",
                div { class: "subsec-news-list",
                    PostGrid { slugs: Arc::new([
                            "la-memenginy-2026-reunira-80-empreses-1-500-participants-i-programara-1-000-entrevistes-rapides-de-feina".into(),
                            "programa-memenginy-2026-30-activitats-8-espais-enginyeria-uab".into()
                        ])
                    }
                }
            }
            SubsecTitle { title: "Projecta la teva imatge",
                div { class: "subsec-news-list",
                }
            }
            SubsecTitle { title: "Activitats per tothom",
                div { class: "subsec-news-list",
                }
            }
        }
    }
}
