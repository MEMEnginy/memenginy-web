use std::fmt::{self, Debug, Formatter};

use dioxus::prelude::*;

const LINK_BUTTON_SCSS: Asset = asset!("/assets/styles/link-button.scss");

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum LinkButtonColor {
    #[default]
    Primari,
    Secondari,
}

/// A pill button linking somewhere, rendered as an `<a>` element.
#[component]
pub fn LinkButton(
    /// Where the button leads: a string `href` or a Dioxus route.
    #[props(into)]
    to: NavigationTarget,
    #[props(default)] color: LinkButtonColor,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: LINK_BUTTON_SCSS }

        Link {
            class: "{color:?} inline-block rounded-full px-9 py-3.5 text-lg font-bold",
            to,
            {children}
        }
    }
}

impl Debug for LinkButtonColor {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Primari => "link-button-1",
            Self::Secondari => "link-button-2",
        })
    }
}
