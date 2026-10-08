use dioxus::prelude::*;

const LINK_BUTTON_SCSS: Asset = asset!("/assets/styles/link-button.scss");

/// A pill button linking somewhere, rendered as an `<a>` element.
#[component]
pub fn LinkButton(
    /// Where the button leads: a string `href` or a Dioxus route.
    #[props(into)]
    to: NavigationTarget,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: LINK_BUTTON_SCSS }

        Link {
            class: "link-button inline-block rounded-full px-9 py-3.5 text-lg font-bold",
            to,
            {children}
        }
    }
}
