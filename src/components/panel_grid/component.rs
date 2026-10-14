use dioxus::prelude::*;

const PANEL_GRID_SCSS: Asset = asset!("/assets/styles/panel-grid.scss");

/// Costat de la graella on va el panell vertical.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum VerticalSide {
    #[default]
    Left,
    Right,
}

/// Un panell: imatge de fons (lleugerament enfosquida) amb text a sobre,
/// alineat a baix a l'esquerra.
#[derive(Clone, PartialEq)]
pub struct Panel {
    pub image: Asset,
    pub text: String,
    /// Text alternatiu de la imatge. Buit per defecte (decorativa): el text del
    /// panell ja diu què hi ha.
    pub alt: String,
}

impl Panel {
    pub fn new(image: Asset, text: impl Into<String>) -> Self {
        Self {
            image,
            text: text.into(),
            alt: String::new(),
        }
    }

    #[allow(dead_code)]
    pub fn with_alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }
}

/// Graella de tres panells amb imatge: un de vertical (ocupa les dues files) i
/// dos d'horitzontals (un sobre l'altre), amb el vertical a l'esquerra o a la
/// dreta segons `vertical_side`.
///
/// La disposició és la mateixa a tots els tamanys de pantalla: la graella
/// ocupa l'amplada del pare, manté la proporció i el text s'escala amb la
/// seva amplada. La proporció es pot ajustar des de la secció amb
/// `--panel-grid-ratio` (per defecte `4 / 3`).
///
/// Va dins d'un element amb la classe `section`, que en fixa l'amplada.
#[component]
pub fn PanelGrid(
    vertical: Panel,
    top: Panel,
    bottom: Panel,
    #[props(default)] vertical_side: VerticalSide,
) -> Element {
    let side_class = match vertical_side {
        VerticalSide::Left => "panel-grid--vertical-left",
        VerticalSide::Right => "panel-grid--vertical-right",
    };

    rsx! {
        document::Stylesheet { href: PANEL_GRID_SCSS }
        div { class: "panel-grid {side_class}",
            {panel_figure(vertical, "vertical")}
            {panel_figure(top, "top")}
            {panel_figure(bottom, "bottom")}
        }
    }
}

fn panel_figure(panel: Panel, area: &'static str) -> Element {
    rsx! {
        figure { class: "panel-grid__panel panel-grid__panel--{area}",
            img {
                class: "panel-grid__image",
                src: "{panel.image}",
                alt: "{panel.alt}",
                loading: "lazy",
                decoding: "async",
            }
            figcaption { class: "panel-grid__text", "{panel.text}" }
        }
    }
}
