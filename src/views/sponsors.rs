use dioxus::prelude::*;

use crate::components::sponsor_grid::SponsorGrid;

#[component]
pub fn Sponsors2026() -> Element {
    rsx! {
        SponsorGrid {
            category: "platinum",
            label: "Platí",
            columns: 2,
            mobile_columns: 1,
            logo_width: "16rem",
            logo_height: "8rem",
        }
        SponsorGrid {
            category: "gold",
            label: "Or",
            columns: 3,
            mobile_columns: 2,
            logo_width: "14rem",
            logo_height: "6.5rem",
        }
        SponsorGrid {
            category: "silver",
            label: "Plata",
            columns: 4,
            mobile_columns: 2,
            logo_width: "12rem",
            logo_height: "6rem",
        }
        SponsorGrid {
            category: "bronce",
            label: "Bronze",
            columns: 5,
            mobile_columns: 3,
            logo_width: "9rem",
            logo_height: "4.5rem",
        }
        SponsorGrid {
            category: "healthy-partners",
            label: "Healthy Partners",
            columns: 5,
            mobile_columns: 3,
            logo_width: "16rem",
            logo_height: "8rem",
        }
        SponsorGrid {
            category: "media-partners",
            label: "Media Partners",
            columns: 5,
            mobile_columns: 3,
            logo_width: "16rem",
            logo_height: "8rem",
        }
        SponsorGrid {
            category: "collaboradors",
            label: "Col·laboradors",
            columns: 5,
            mobile_columns: 3,
            logo_width: "16rem",
            logo_height: "8rem",
        }
    }
}
