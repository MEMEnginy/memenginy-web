use dioxus::prelude::*;

const FOOTER_SCSS: Asset = asset!("/assets/styles/footer.scss");

#[derive(Clone, PartialEq)]
pub struct Logo {
    pub src: Asset,
    pub alt: &'static str,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Notice {
    pub label: &'static str,
    pub to: NavigationTarget,
}

/// Site footer on a `$blau-pissarra` background.
///
/// * Desktop: logos side by side on the left, vertically centered (wrapping
///   only if they don't fit); on the right, copyright lines stacked above the
///   legal notices (side by side with a separator bar), all left-aligned.
/// * Mobile: logos stacked in a centered column (aspect ratio preserved, never
///   stretched), then copyright lines, then notices, each row centered; the
///   copyright lines and notices sit side by side when they fit and stack when
///   they don't.
///
/// `copy` holds one copyright line per `\n`.
#[component]
pub fn Footer(logo1: Logo, logo2: Logo, copy: String, legal: Notice, gdpr: Notice) -> Element {
    rsx! {
        document::Stylesheet { href: FOOTER_SCSS }

        footer { class: "site-footer",
            div { class: "site-footer__inner",
                div { class: "site-footer__logos",
                    for logo in [logo1, logo2] {
                        img {
                            key: "{logo.alt}",
                            class: "site-footer__logo",
                            src: "{logo.src}",
                            alt: logo.alt,
                        }
                    }
                }

                div { class: "site-footer__info",
                    div { class: "site-footer__copy",
                        for line in copy.lines().map(str::trim).filter(|l| !l.is_empty()) {
                            p { key: "{line}", class: "site-footer__copy-line", "{line}" }
                        }
                    }

                    nav { class: "site-footer__notices", "aria-label": "Avisos legals",
                        ul { class: "site-footer__notices-list",
                            for notice in [legal, gdpr] {
                                li { key: "{notice.label}", class: "site-footer__notice",
                                    // Only external links open in a new tab.
                                    Link {
                                        class: "site-footer__link",
                                        new_tab: matches!(notice.to, NavigationTarget::External(_)),
                                        rel: "noopener noreferrer",
                                        to: notice.to.clone(),
                                        {notice.label}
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
