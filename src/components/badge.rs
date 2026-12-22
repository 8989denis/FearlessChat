use dioxus::prelude::*;

/// Plakietka „verified”. Pojawia się wyłącznie, gdy tożsamość/kontakt ma
/// ważną atestację. W MVP nikt jej nie ma — to celowy stan, nie błąd.
#[component]
pub fn VerifiedBadge(verified: bool) -> Element {
    if !verified {
        return rsx! {};
    }
    rsx! {
        span {
            class: "verified-badge",
            title: "Tożsamość potwierdzona atestacją",
            svg {
                view_box: "0 0 24 24",
                width: "14",
                height: "14",
                fill: "currentColor",
                "aria-hidden": "true",
                path { d: "M12,2 9.8,4.6 6.4,4.2 5.6,7.5 2.6,9.4 4,12.6 2.6,15.8 5.6,17.7 6.4,21 9.8,20.6 12,23.2 14.2,20.6 17.6,21 18.4,17.7 21.4,15.8 20,12.6 21.4,9.4 18.4,7.5 17.6,4.2 14.2,4.6Z" }
                path { d: "M10.6,15.4 7.8,12.6 9.2,11.2 10.6,12.6 14.8,8.4 16.2,9.8Z", fill: "#0b0b10" }
            }
        }
    }
}
