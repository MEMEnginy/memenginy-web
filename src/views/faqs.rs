use dioxus::prelude::*;

use crate::components::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::components::seo::Seo;
use crate::components::title::Title;
use crate::data::faqs::{FaqPage, Fragment, Lang};

const FAQS_STYLE: Asset = asset!("/assets/styles/faqs.scss");

/// Pàgina de FAQs en l'idioma per defecte (català).
#[component]
pub fn Faqs() -> Element {
    rsx! {
        Seo {
            title: "Preguntes freqüents – MEMEnginy",
            description: "Resol els teus dubtes sobre la MEMEnginy: quan i on se celebra, com arribar-hi, inscripció, entrevistes 1 a 1 i participació d'empreses.",
        }
        FaqPageView { page: Lang::default().faqs() }
    }
}

/// Renderitza una pàgina de FAQs qualsevol: un altre idioma o una altra edició.
#[component]
pub fn FaqPageView(page: &'static FaqPage) -> Element {
    // Un sol acordió per a totes les seccions, perquè obrir una pregunta tanqui l'anterior encara que sigui d'una altra secció.
    // Per això l'índex de cada pregunta és global: el desplaçament de la seva secció + la posició dins seu.
    let offsets: Vec<usize> = page
        .sections
        .iter()
        .scan(0, |acc, section| {
            let offset = *acc;
            *acc += section.faqs.len();
            Some(offset)
        })
        .collect();

    rsx! {
        document::Stylesheet { href: FAQS_STYLE }
        section { class: "section",
            Title { title: "{page.title}",
                p {
                    for fragment in page.intro.iter().copied() {
                        FaqFragment { fragment }
                    }
                }
            }
            div { class: "faq-accordion",
                Accordion { allow_multiple_open: false, collapsible: true,
                    for (section, offset) in page.sections.iter().zip(offsets.iter().copied()) {
                        h2 { key: "{section.title}", "{section.title}" }
                        for (i, faq) in section.faqs.iter().enumerate() {
                            AccordionItem { index: offset + i, key: "{faq.question}",
                                AccordionTrigger { "{faq.question}" }
                                AccordionContent {
                                    p {
                                        for fragment in faq.answer.iter().copied() {
                                            FaqFragment { fragment }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FaqFragment(fragment: Fragment) -> Element {
    match fragment {
        Fragment::Text(text) => rsx! { {text} },
        Fragment::Bold(text) => rsx! { strong { {text} } },
        Fragment::Link { text, href } => rsx! {
            a { href, target: "_blank", rel: "noopener noreferrer", strong { {text} } }
        },
    }
}
