//! FAQs de la MEMEnginy. Per a altres edicions, creariem un altre `static` amb la mateixa estructura i li passariem a la vista.
//! `static` amb la mateixa estructura i passar-la a la vista.
//! Una estàtica per idioma.

/// Un tros de resposta: text pla, negreta o enllaç.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fragment {
    Text(&'static str),
    Bold(&'static str),
    Link {
        text: &'static str,
        href: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faq {
    pub question: &'static str,
    pub answer: &'static [Fragment],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaqSection {
    pub title: &'static str,
    pub faqs: &'static [Faq],
}

/// Tot el que mostra la pàgina de FAQs en un idioma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaqPage {
    pub title: &'static str,
    pub intro: &'static [Fragment],
    pub sections: &'static [FaqSection],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Ca,
    #[allow(dead_code)] // treure quan hi hagi selector d'idioma
    Es,
}

impl Lang {
    pub fn faqs(self) -> &'static FaqPage {
        match self {
            Lang::Ca => &FAQS_CA,
            Lang::Es => &FAQS_ES,
        }
    }
}

use Fragment::{Bold, Link, Text};

// Enllaços compartits entre idiomes
const MAPA_ESCOLA: &str = "https://maps.app.goo.gl/ibLmiMBvkJGqztN37";
const TRANSPORTS: &str =
    "https://www.uab.cat/web/viure-el-campus/serveis/transports-i-com-arribar-1345681847476.html";
const EMPRESES: &str = "https://www.memenginy.cat/edicions/v2026/empreses/";
const PROGRAMA: &str = "https://www.memenginy.cat/edicions/v2026/conferencies/";
const WEB: &str = "https://www.memenginy.cat/";
const INSTAGRAM: &str = "https://www.instagram.com/memenginyuab/";
const LINKEDIN: &str = "https://www.linkedin.com/company/memenginyuab";
const FORMULARI: &str = "https://forms.gle/Sh2CZSR2NCq1mRxC7";
const ENTREVISTES: &str = "https://www.memenginy.cat/edicions/v2026/entrevistes/";
const MAIL_PATROCINI: &str = "mailto:premsa.enginyeria@uab.cat";
const HOTEL: &str = "https://www.google.com/maps/place/Hotel+Exe+Campus/@41.500159,2.0961715,15z";
const MAIL_SUPORT: &str = "mailto:soporte@memenginy.cat";

pub static FAQS_CA: FaqPage = FaqPage {
    title: "Preguntes freqüents",
    intro: &[
        Text("Si no trobes el que busques, escriu-nos a "),
        Link { text: "soporte@memenginy.cat", href: MAIL_SUPORT },
        Text("."),
    ],
    sections: &[
        FaqSection {
            title: "Generals",
            faqs: &[
                Faq {
                    question: "Quan i on se celebra la MEMEnginy?",
                    answer: &[
                        Text("La 12a edició se celebrarà el pròxim 26 de març de 2026, de 10:00 a 18:00, a l’"),
                        Link { text: "Escola d’Enginyeria de la Universitat Autònoma de Barcelona", href: MAPA_ESCOLA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "Com puc arribar a l’Escola d’Enginyeria?",
                    answer: &[
                        Text("El campus de la UAB està connectat amb Barcelona i els voltants del Vallès per diferents mitjans de transport. Per a veure totes les opcions possibles, consulta la secció "),
                        Link { text: "«Transports i com arribar»", href: TRANSPORTS },
                        Text(" de la pàgina oficial de la UAB."),
                    ],
                },
                Faq {
                    question: "Quines empreses hi seran presents?",
                    answer: &[
                        Text("Pots veure totes les empreses col·laboradores i participants de la MEMEnginy a la nostra secció "),
                        Link { text: "empreses", href: EMPRESES },
                        Text("."),
                    ],
                },
                Faq {
                    question: "Quines activitats es duen a terme durant la MEMEnginy?",
                    answer: &[
                        Text("Durant l’esdeveniment s’organitzen xerrades i conferències impartides per representants de diferents empreses, es realitzen entrevistes d'ocupació i s'ofereixen oportunitats de networking perquè els estudiants es connectin amb professionals del sector. Pots consultar l’horari i el contingut de les activitats al "),
                        Link { text: "programa", href: PROGRAMA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "Com puc obtenir més informació sobre la MEMEnginy?",
                    answer: &[
                        Text("Per obtenir més informació, estigues atent a les comunicacions oficials de la MEMEnginy a través de la seva "),
                        Link { text: "pàgina web", href: WEB },
                        Text(" i de les xarxes socials, "),
                        Link { text: "Instagram", href: INSTAGRAM },
                        Text(" i "),
                        Link { text: "LinkedIn", href: LINKEDIN },
                        Text("."),
                    ],
                },
            ],
        },
        FaqSection {
            title: "Estudiants",
            faqs: &[
                Faq {
                    question: "Com puc obtenir entrades per a l’esdeveniment?",
                    answer: &[
                        Text("Per registrar-te i poder venir a la jornada, has d’inscriure't a través del següent "),
                        Link { text: "formulari", href: FORMULARI },
                        Text("."),
                    ],
                },
                Faq {
                    question: "A partir de quin curs puc participar a la MEMEnginy?",
                    answer: &[Text("Tothom pot assistir a la MEMEnginy, conèixer les empreses i participar en les activitats. Tot i així, algunes activitats, com les entrevistes 1TO1, estan més pensades per a alumnes de 3r i 4t curs o persones graduades. Revisa també la pàgina web: algunes activitats requereixen inscripció prèvia.")],
                },
                Faq {
                    question: "Quines xerrades i activitats hi ha programades?",
                    answer: &[
                        Text("Pots trobar la informació de les xerrades i de la resta d’activitats al "),
                        Link { text: "programa", href: PROGRAMA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "Hi ha oportunitats de pràctiques o de feina durant la MEMEnginy?",
                    answer: &[Text("Sí, moltes de les empreses participants ofereixen oportunitats de pràctiques i de feina a temps parcial o complet per a estudiants o persones graduades interessades.")],
                },
                Faq {
                    question: "Hi ha algun requisit per participar en les entrevistes de feina?",
                    answer: &[
                        Text("Sí, és una activitat que requereix inscripció prèvia. Pots trobar-ne més informació "),
                        Link { text: "aquí", href: ENTREVISTES },
                        Text(". Recomanem a totes les persones interessades que estiguin atentes a les instruccions de l’organització."),
                    ],
                },
                Faq {
                    question: "Hi ha codi de vestimenta per a les entrevistes?",
                    answer: &[Text("No hi ha cap restricció ni codi de vestimenta a les entrevistes. Tanmateix, es tracta d’una entrevista de feina i d’un primer contacte amb l’empresa. L’objectiu és causar una bona impressió a qui t’entrevisti, així que et recomanem venir vestit de manera «business casual».")],
                },
                Faq {
                    question: "Com puc ajudar a la MEMEnginy?",
                    answer: &[Text("La MEMEnginy l’organitzen alumnes del CEEE (Consell d’Estudiants de l’Escola d’Enginyeria), amb el suport de la Direcció de l’Escola d’Enginyeria de la UAB. Ens encantarà comptar amb tu! Si vols participar en la propera edició, no dubtis a contactar-nos: sempre estem pendents de les xarxes socials, i també ens pots trobar a la sala del Consell d’Estudiants, al costat dels UAB Open Labs de l’Escola.")],
                },
            ],
        },
        FaqSection {
            title: "Empreses",
            faqs: &[
                Faq {
                    question: "Com puc patrocinar l’esdeveniment?",
                    answer: &[
                        Text("Si tu o la teva empresa esteu interessats a patrocinar l’esdeveniment i donar suport al talent jove de l’Escola d’Enginyeria de la UAB, visita la secció "),
                        Bold("Vull ser patrocinador"),
                        Text(" de la nostra web o envia un correu electrònic a "),
                        Link { text: "premsa.enginyeria@uab.cat", href: MAIL_PATROCINI },
                        Text("."),
                    ],
                },
                Faq {
                    question: "Teniu recomanacions d’hotels per als assistents?",
                    answer: &[
                        Text("Encara no tenim cap conveni amb hotels. No obstant això, al mateix campus de la UAB hi ha l’"),
                        Link { text: "Hotel EXE Campus", href: HOTEL },
                        Text(", a prop de l’Escola d’Enginyeria."),
                    ],
                },
            ],
        },
    ],
};

pub static FAQS_ES: FaqPage = FaqPage {
    title: "Preguntas frecuentes",
    intro: &[
        Text("Si no encuentras lo que buscas, escríbenos a "),
        Link { text: "soporte@memenginy.cat", href: MAIL_SUPORT },
        Text("."),
    ],
    sections: &[
        FaqSection {
            title: "Generales",
            faqs: &[
                Faq {
                    question: "¿Cuándo y dónde se celebra la MEMEnginy?",
                    answer: &[
                        Text("La 12a edición se celebrará el próximo 26 de marzo de 2026 de 10:00 a 18:00 en la "),
                        Link { text: "Escola d’Enginyeria de la Universitat Autònoma de Barcelona", href: MAPA_ESCOLA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿Cómo puedo llegar a la Escola d'Enginyeria?",
                    answer: &[
                        Text("El campus de la UAB está conectado con Barcelona y alrededores del Vallès por diferentes medios de transporte. Para ver todas las opciones posibles mira la sección "),
                        Link { text: "«Transports i com arribar»", href: TRANSPORTS },
                        Text(" de la página oficial de la UAB."),
                    ],
                },
                Faq {
                    question: "¿Qué empresas estarán presentes?",
                    answer: &[
                        Text("Puedes ver todas las empresas colaboradoras y participantes de la MEMEnginy en nuestra sección "),
                        Link { text: "empresas", href: EMPRESES },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿Qué actividades se llevan a cabo durante la MEMEnginy?",
                    answer: &[
                        Text("Durante el evento se organizan charlas y conferencias impartidas por representantes de diferentes empresas, se realizan entrevistas de empleo y se ofrecen oportunidades de networking para que los estudiantes se conecten con profesionales del sector. Puedes consultar el horario y contenido de las actividades en el "),
                        Link { text: "programa", href: PROGRAMA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿Cómo puedo obtener más información sobre la MEMEnginy?",
                    answer: &[
                        Text("Para obtener más información del congreso estate atento a las comunicaciones oficiales de la MEMEnginy a través de su "),
                        Link { text: "página web", href: WEB },
                        Text(" y redes sociales, "),
                        Link { text: "Instagram", href: INSTAGRAM },
                        Text(" y "),
                        Link { text: "LinkedIn", href: LINKEDIN },
                        Text("."),
                    ],
                },
            ],
        },
        FaqSection {
            title: "Estudiantes",
            faqs: &[
                Faq {
                    question: "¿Cómo puedo obtener entradas para el evento?",
                    answer: &[
                        Text("Para registrarte y poder venir a la jornada tienes que inscribirte a través del siguiente "),
                        Link { text: "formulario", href: FORMULARI },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿A partir de qué curso puedo participar en la MEMEnginy?",
                    answer: &[Text("Todo el mundo puede asistir a la MEMEnginy, conocer las empresas y participar en las actividades. Aun así, algunas actividades como las entrevistas 1TO1 están más pensadas para alumnos de 3r, 4t curso o personas graduadas. Revisa también la página web, algunas actividades requieren inscripción previa para participar.")],
                },
                Faq {
                    question: "¿Qué charlas y actividades hay programadas?",
                    answer: &[
                        Text("Puedes encontrar la información de las charlas y el resto de actividades en el "),
                        Link { text: "programa", href: PROGRAMA },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿Hay oportunidades de prácticas o empleo durante la MEMEnginy?",
                    answer: &[Text("Sí, muchas empresas que participan ofrecen oportunidades de prácticas, empleo a tiempo parcial o completo para estudiantes o graduados interesados.")],
                },
                Faq {
                    question: "¿Existe algún requisito para participar en las entrevistas de empleo?",
                    answer: &[
                        Text("Sí, es una actividad que requiere inscripción previa. Puedes encontrar más información "),
                        Link { text: "aquí", href: ENTREVISTES },
                        Text(". Recomendamos que todos los interesados estén atentos a las instrucciones proporcionadas por la organización."),
                    ],
                },
                Faq {
                    question: "¿Hay código de vestimenta para las entrevistas?",
                    answer: &[Text("No hay ninguna restricción ni código de vestimenta en las entrevistas. Sin embargo, se trata de una entrevista de empleo y una primera toma de contacto con la empresa. El objetivo es causar una buena impresión al entrevistador o entrevistadora, así que recomendamos venir vestido de manera «business casual».")],
                },
                Faq {
                    question: "¿Cómo puedo ayudar en la MEMEnginy?",
                    answer: &[Text("La MEMEnginy está organizada por alumnos del CEEE (Consell d’Estudiants de l’Escola d’Enginyeria), con el apoyo de la Dirección de la Escola d’Enginyeria de la UAB. Será genial poder contar contigo. Si quieres participar en la próxima edición no dudes en contactar con nosotros, estamos siempre pendientes de las redes sociales o en la sala del Consell d’Estudiants, al lado de los UAB Open Labs de la Escola.")],
                },
            ],
        },
        FaqSection {
            title: "Empresas",
            faqs: &[
                Faq {
                    question: "¿Cómo puedo patrocinar el evento?",
                    answer: &[
                        Text("Si tú o tu empresa estáis interesados en patrocinar el evento y dar apoyo al talento joven de la Escola d’Enginyeria de la UAB, por favor, visita la sección "),
                        Bold("Quiero ser patrocinador"),
                        Text(" en nuestra web o envía un correo electrónico a "),
                        Link { text: "premsa.enginyeria@uab.cat", href: MAIL_PATROCINI },
                        Text("."),
                    ],
                },
                Faq {
                    question: "¿Tenéis recomendaciones de hoteles para los asistentes?",
                    answer: &[
                        Text("Aún no tenemos ningún convenio con hoteles. No obstante, en el campus de la UAB se encuentra el "),
                        Link { text: "Hotel EXE Campus", href: HOTEL },
                        Text(", cerca de la Escola d’Enginyeria, en el mismo campus de la UAB."),
                    ],
                },
            ],
        },
    ],
};
