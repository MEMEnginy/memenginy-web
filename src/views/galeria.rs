use dioxus::prelude::*;

use crate::components::{back_link::BackLink, gallery::Gallery, seo::Seo, title::Title};
use crate::Route;

/// Carpeta de la galeria (dins `assets/`); vegeu `GALLERY_DIRS` a `build.rs`.
pub const GALLERY_FOLDER: &str = "2026/gallery";

/// Peus de foto de `assets/2026/gallery/`, per nom de fitxer sense extensió.
/// Una imatge nova sense peu surt com a «Foto N» fins que se li'n posi un.
pub const GALLERY_CAPTIONS: &[(&str, &str)] = &[
    (
        "1",
        "L'edifici de maó de l'Escola amb les carpes blanques de la fira a l'exterior",
    ),
    (
        "2",
        "Cua d'estudiants amb la dessuadora de MEMEnginy esperant per entrar a la fira",
    ),
    ("3", "Passadís ple d'estudiants entre els estands"),
    ("4", "Pila de bosses de tela del material de benvinguda"),
    (
        "5",
        "Un voluntari repassa les acreditacions i els cordons penjats al taulell d'acollida",
    ),
    (
        "6",
        "Estand de Deloitte amb una pantalla gran i estudiants parlant amb l'equip",
    ),
    (
        "7",
        "Un ponent assenyala una pantalla amb eines d'IA mentre el públic alça la mà",
    ),
    (
        "8",
        "Una xerrada amb públic assegut en cadires sobre la moqueta blava",
    ),
    (
        "9",
        "Estudiants s'apleguen davant l'estand de Toyota Material Handling",
    ),
    (
        "10",
        "Un ponent presenta un gràfic de barres sota el lema «Las personas a lo importante y la IA al resto»",
    ),
    ("11", "Zona d'estands amb els taulells de Pimec i Endesa"),
    ("12", "Una representant d'EY a l'estand, davant dels plafons blaus"),
    ("13", "Un càmera grava l'ambient de la zona d'entrevistes"),
    (
        "14",
        "Una estudiant conversa amb una representant de Grifols al voltant d'un portàtil",
    ),
    (
        "15",
        "Tres joves parlen a una taula alta amb un portàtil durant una entrevista",
    ),
    (
        "16",
        "Vista general de la carpa plena de taules altes, entrevistes i estudiants",
    ),
    (
        "17",
        "Estudiants parlen amb una representant de Seidor davant la roda de sorteig",
    ),
    (
        "18",
        "Una sala amb llum càlida i pantalles, ambientada per a una activitat",
    ),
    (
        "19",
        "Un representant de Dynatrace al seu estand, amb adhesius i bolígrafs sobre la taula",
    ),
    (
        "20",
        "Tres assistents conversen davant del rètol d'Applus+",
    ),
    (
        "21",
        "Tres persones somriuen a la càmera a l'estand, amb un portàtil i components electrònics",
    ),
    (
        "22",
        "La carpa amb la moqueta blava i la gent fent cua entre cordons",
    ),
    (
        "23",
        "Retransmissió en directe d'UAB Ràdio amb auriculars i micròfons",
    ),
    (
        "24",
        "Una estudiant entrevista dos participants amb un micròfon",
    ),
    (
        "25",
        "Estand d'Accenture, amb dues representants atenent estudiants",
    ),
    ("26", "Multitud d'estudiants al vestíbul, sota el rètol d'informació"),
    (
        "27",
        "Un ponent davant la pantalla del projector en una aula plena",
    ),
    (
        "28",
        "Els estands de Larian Studios i NTT Data, amb estudiants passant-hi pel davant",
    ),
    ("29", "Estudiants concentrats davant dels ordinadors durant una activitat"),
    ("30", "Una representant de Lidl somriu mentre atén un estudiant"),
    (
        "31",
        "Un representant de Semidynamics somriu a l'estand assenyalant-se l'acreditació",
    ),
    (
        "32",
        "Dues representants d'Applus+ atenen un estudiant en una taula alta",
    ),
];

/// Galeria completa de fotos de l'edició 2026. No és a la barra de
/// navegació: s'hi arriba des de la previsualització de la pàgina d'inici.
///
/// `from` és el paràmetre d'URL `?from=` amb la pàgina des d'on s'ha enllaçat
/// (vegeu `back_param`); decideix on porta «←». Sense ell, a l'inici.
#[component]
pub fn Galeria(from: Option<String>) -> Element {
    rsx! {
        Seo {
            title: "Galeria de fotos de la MEMEnginy 2026 – MEMEnginy",
            description: "Fotos de l'edició 2026 de la MEMEnginy: estands d'empreses, entrevistes 1 a 1, ponències i ambient a l'Escola d'Enginyeria de la UAB.",
        }
        section { class: "section",
            Title {
                title: "Galeria",
                before: rsx! {
                    BackLink { fallback: Route::Home {}, from }
                },
                Gallery { folder: GALLERY_FOLDER, captions: GALLERY_CAPTIONS }
            }
        }
    }
}
