use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::navbar::{
    self, NavbarContentProps, NavbarItemProps, NavbarNavProps, NavbarProps, NavbarTriggerProps,
};

const NAVBAR_SCSS: Asset = asset!("/assets/styles/navbar.scss");
const NAVBAR_SCROLL_JS: Asset = asset!("/assets/scripts/navbar-scroll.js");
const COUNTDOWN_VISIBILITY_JS: Asset = asset!("/assets/scripts/countdown-visibility.js");

/// Whether the mobile (hamburger) menu is open. Provided by [`Navbar`] so that
/// [`NavbarItem`] can close it after a link is chosen.
#[derive(Clone, Copy)]
struct MenuOpen(Signal<bool>);

#[component]
pub fn Navbar(props: NavbarProps) -> Element {
    let mut open = use_signal(|| false);
    use_context_provider(|| MenuOpen(open));

    // Whether the links are collapsed is decided purely in CSS (media query in
    // navbar.scss); `open` only matters below the breakpoint. The toggle button
    // itself is `display: none` on wide screens.
    let class = if open() {
        "dx-navbar dx-navbar--open"
    } else {
        "dx-navbar"
    };

    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_SCSS }
        // Sets `data-nav-top` on <html> so the CSS can restyle the bar once scrolled.
        document::Script { src: NAVBAR_SCROLL_JS, defer: true }
        // Sets `data-countdown-in-view` on <html> so the CSS can fade the navbar's
        // compact countdown in once the full-size one is out of view.
        document::Script { src: COUNTDOWN_VISIBILITY_JS, defer: true }
        navbar::Navbar {
            class,
            disabled: props.disabled,
            roving_loop: props.roving_loop,
            attributes: props.attributes,
            {props.children}
            button {
                class: "dx-navbar-toggle",
                r#type: "button",
                "aria-label": if open() { "Tanca el menú" } else { "Obre el menú" },
                "aria-expanded": open().to_string(),
                onclick: move |_| open.toggle(),
                onkeydown: move |e| {
                    if e.key() == Key::Escape {
                        open.set(false);
                    }
                },
                svg {
                    width: "24",
                    height: "24",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    "aria-hidden": "true",
                    if open() {
                        path { d: "M18 6 6 18" }
                        path { d: "m6 6 12 12" }
                    } else {
                        path { d: "M4 6h16" }
                        path { d: "M4 12h16" }
                        path { d: "M4 18h16" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn NavbarNav(props: NavbarNavProps) -> Element {
    rsx! {
        navbar::NavbarNav {
            class: "dx-navbar-nav",
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NavbarTrigger(props: NavbarTriggerProps) -> Element {
    rsx! {
        navbar::NavbarTrigger { class: "dx-navbar-trigger", attributes: props.attributes,
            {props.children}
            ChevronDown {
                class: "dx-navbar-expand-icon",
                size: "20px",
                stroke: "var(--secondary-color-4)",
            }
        }
    }
}

#[component]
pub fn NavbarContent(props: NavbarContentProps) -> Element {
    rsx! {
        navbar::NavbarContent {
            class: "dx-navbar-content",
            id: props.id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NavbarItem(props: NavbarItemProps) -> Element {
    // Collapse the mobile menu once a link has been chosen.
    let menu = try_use_context::<MenuOpen>();
    let close = move || {
        if let Some(MenuOpen(mut open)) = menu {
            open.set(false);
        }
    };
    let on_select = props.on_select;
    let onclick = props.onclick;

    rsx! {
        navbar::NavbarItem {
            class: "dx-navbar-item",
            index: props.index,
            value: props.value,
            disabled: props.disabled,
            new_tab: props.new_tab,
            to: props.to,
            active_class: props.active_class,
            attributes: props.attributes,
            on_select: move |v| {
                close();
                on_select.call(v);
            },
            onclick: move |e| {
                close();
                if let Some(handler) = onclick {
                    handler.call(e);
                }
            },
            onclick_only: props.onclick_only,
            rel: props.rel,
            onmounted: props.onmounted,
            {props.children}
        }
    }
}
