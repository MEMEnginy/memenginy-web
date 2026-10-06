use dioxus::prelude::*;

use crate::components::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::data::faqs::{FaqSection, Fragment, FAQS};

const FAQS_STYLE: Asset = asset!("/assets/faqs.scss");

/// Pàgina de FAQs. Per a una altra edició, crida `FaqList { sections: ALTRA_STATIC }`.
#[component]
pub fn Faqs() -> Element {
    rsx! {
        document::Stylesheet { href: FAQS_STYLE }
        section { class: "faqs",
            h1 { "Preguntas frecuentes" }
            p { class: "faqs-intro",
                "Si no encuentras lo que buscas, escríbenos a "
                a { href: "mailto:soporte@memenginy.cat", "soporte@memenginy.cat" }
                "."
            }
            FaqList { sections: FAQS }
        }
    }
}

#[component]
pub fn FaqList(sections: &'static [FaqSection]) -> Element {
    rsx! {
        for section in sections.iter() {
            div { class: "faq-section", key: "{section.title}",
                h2 { "{section.title}" }
                div { class: "faq-accordion",
                    Accordion { allow_multiple_open: true, collapsible: true,
                        for (i, faq) in section.faqs.iter().enumerate() {
                            AccordionItem { index: i, key: "{faq.question}",
                                AccordionTrigger { "{faq.question}" }
                                AccordionContent {
                                    p {
                                        for fragment in faq.answer.iter() {
                                            FaqFragment { fragment: *fragment }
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
        Fragment::Text(text) => rsx! { "{text}" },
        Fragment::Bold(text) => rsx! { strong { "{text}" } },
        Fragment::Link { text, href } => rsx! {
            a { href, target: "_blank", rel: "noopener noreferrer", strong { "{text}" } }
        },
    }
}
