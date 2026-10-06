//! FAQs de la MEMEnginy. Per a altres edicions, creariem un altre `static` amb la mateixa estructura i li passariem a la vista.
//! `static` amb la mateixa estructura i passar-la a la vista.

/// Un tros de resposta: text pla, negreta o enllaç.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fragment {
    Text(&'static str),
    Bold(&'static str),
    Link { text: &'static str, href: &'static str },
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

use Fragment::{Bold, Link, Text};

const PROGRAMA: &str = "https://www.memenginy.cat/edicions/v2026/conferencies/";

pub static FAQS: &[FaqSection] = &[
    FaqSection {
        title: "Generales",
        faqs: &[
            Faq {
                question: "¿Cuándo y dónde se celebra la MEMEnginy?",
                answer: &[
                    Text("La 12a edición se celebrará el próximo 26 de marzo de 2026 de 10:00 a 18:00 en la "),
                    Link { text: "Escola d’Enginyeria de la Universitat Autònoma de Barcelona", href: "https://maps.app.goo.gl/ibLmiMBvkJGqztN37" },
                    Text("."),
                ],
            },
            Faq {
                question: "¿Cómo puedo llegar a la Escola d'Enginyeria?",
                answer: &[
                    Text("El campus de la UAB está conectado con Barcelona y alrededores del Vallès por diferentes medios de transporte. Para ver todas las opciones posibles mira la sección "),
                    Link { text: "«Transports i com arribar»", href: "https://www.uab.cat/web/viure-el-campus/serveis/transports-i-com-arribar-1345681847476.html" },
                    Text(" de la página oficial de la UAB."),
                ],
            },
            Faq {
                question: "¿Qué empresas estarán presentes?",
                answer: &[
                    Text("Puedes ver todas las empresas colaboradoras y participantes de la MEMEnginy en nuestra sección "),
                    Link { text: "empresas", href: "https://www.memenginy.cat/edicions/v2026/empreses/" },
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
                    Link { text: "página web", href: "https://www.memenginy.cat/" },
                    Text(" y redes sociales, "),
                    Link { text: "Instagram", href: "https://www.instagram.com/memenginyuab/" },
                    Text(" y "),
                    Link { text: "LinkedIn", href: "https://www.linkedin.com/company/memenginyuab" },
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
                    Link { text: "formulario", href: "https://forms.gle/Sh2CZSR2NCq1mRxC7" },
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
                    Link { text: "aquí", href: "https://www.memenginy.cat/edicions/v2026/entrevistes/" },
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
                    Link { text: "premsa.enginyeria@uab.cat", href: "mailto:premsa.enginyeria@uab.cat" },
                    Text("."),
                ],
            },
            Faq {
                question: "¿Tenéis recomendaciones de hoteles para los asistentes?",
                answer: &[
                    Text("Aún no tenemos ningún convenio con hoteles. No obstante, en el campus de la UAB se encuentra el "),
                    Link { text: "Hotel EXE Campus", href: "https://www.google.com/maps/place/Hotel+Exe+Campus/@41.500159,2.0961715,15z" },
                    Text(", cerca de la Escola d’Enginyeria, en el mismo campus de la UAB."),
                ],
            },
        ],
    },
];
