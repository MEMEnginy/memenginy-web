use dioxus::prelude::*;

use crate::components::{
    gallery::Gallery,
    link_button::LinkButton,
    seo::Seo,
    title::{SubsecTitle, Title},
};

const LESCOLA_STYLE: Asset = asset!("/assets/styles/lescola.scss");
const LESCOLA_IMAGE: Asset = asset!("/assets/lescola.webp");

/// Peus de foto de `assets/lescola/`, per nom de fitxer sense extensió. Una
/// imatge nova sense peu surt com a «Foto N» fins que se li'n posi un.
const LESCOLA_CAPTIONS: &[(&str, &str)] = &[
    (
        "1",
        "Façana de l'Escola d'Enginyeria, amb el rètol sobre el maó",
    ),
    (
        "2",
        "Una aula gran, buida, amb les files de taules de fusta",
    ),
    ("3", "Estudiants amb portàtils en una classe plena"),
    ("4", "Una fórmula escrita amb guix a la pissarra verda"),
    (
        "5",
        "Cambra anecoica d'un laboratori, folrada de cons absorbents",
    ),
    (
        "6",
        "Una professora explica a la pissarra en una aula d'ordinadors",
    ),
    (
        "7",
        "Un investigador amb bata ajusta un equip de laboratori",
    ),
    ("8", "El camí arbrat del campus de la UAB"),
    ("9", "Estudiants treballant a les taules d'un espai comú"),
    ("10", "Armari de servidors d'un centre de càlcul"),
    ("11", "Una aula amb pupitres de fusta, buida"),
    ("12", "Estudiants al vestíbul de l'edifici"),
];

#[component]
pub fn LEscola() -> Element {
    rsx! {
        Seo {
            title: "L'Escola d'Enginyeria de la UAB – MEMEnginy",
            description: "Coneix l'Escola d'Enginyeria de la UAB: estudis d'intel·ligència artificial, informàtica, telecomunicacions, enginyeria química i més, al campus de la UAB.",
            image: LESCOLA_IMAGE.to_string(),
        }
        document::Stylesheet { href: LESCOLA_STYLE }
        section { class: "section",
            Title { title: "L'Escola",
                figure {
                    class: "cover",
                    style: "--cover: url(\"{LESCOLA_IMAGE}\")",
                    img { src: LESCOLA_IMAGE, alt: "L'Escola d'Enginyeria de la UAB" }
                }
            }
            SubsecTitle {
                title: "Un ampli ventall de possibilitats en el camp estratègic de la indústria",
                div { class: "body",
                    p {
                        "En un món on la tecnologia està transformant radicalment la nostra manera \
                         de comunicar-nos, treballar i socialitzar, " strong { "l'Escola \
                         d'Enginyeria de la UAB es posiciona com un referent en la formació de \
                         professionals capaços de mantenir, reparar, innovar i liderar la propera \
                         revolució tecnològica." } " Oferint estudis de punta com Intel·ligència \
                         Artificial, Enginyeria de Dades, Informàtica, Electrònica de \
                         Telecomunicació, Sistemes de Telecomunicació, Enginyeria Química, Gestió \
                         Aeronàutica i Gestió de Ciutats Intel·ligents i Sostenibles, l'Escola \
                         s’adreça a aquells amb passió per la tecnologia, habilitats matemàtiques, \
                         capacitat analítica i un esperit autodidacte. Ubicada en un dels \
                         principals pols tecnològics i industrials del país, amb una densa xarxa \
                         d’empreses i centres de R+D, "
                        Link {
                            to: "https://www.instagram.com/enginyeriauab",
                            strong { "#EnginyeriaUAB" }
                        }
                        " ofereix un ventall de possibilitats dins el sector estratègic de la \
                         indústria, " strong { "fomentant una estreta col·laboració entre el món \
                                                acadèmic, l’empresa i els centres de recerca" }
                        " per al desenvolupament de la docència, els projectes i la investigació."
                    }
                }
                LinkButton {
                    to: "https://www.uab.cat/ca/enginyeria",
                    "Coneix-la!"
                }
            }
            SubsecTitle { title: "Un tomb per l'Escola",
                Gallery { folder: "lescola", captions: LESCOLA_CAPTIONS }
            }
            SubsecTitle { title: "Ubicació",
                iframe {
                    title: "Ubicació",
                    src: "https://www.google.com/maps/embed?pb=!1m14!1m8!1m3!1d8722.380832287214!2d2.1093114551874095!3d41.50035756871669!3m2!1i1024!2i768!4f13.1!3m3!1m2!1s0x12a495d5c73a87eb%3A0x21585445892b1413!2sUAB%20-%20Escola%20d'Enginyeria!5e0!3m2!1ses!2ses!4v1708844190228!5m2!1ses!2ses",
                    class: "lescola-map",
                    referrerpolicy: "no-referrer-when-downgrade",
                    "loading": "lazy"
                }
            }
        }
    }
}
