//! Shared SVG icons. One stroke set instead of Unicode glyphs: they look
//! consistent in every theme, scale sharply and don't depend on the device's
//! emoji font.

use dioxus::prelude::*;

/// Icon by name. An unknown name falls back to a neutral "info" - better than
/// rendering nothing.
pub fn icon(name: &str, size: u32) -> Element {
    let paths = match name {
        "chats" => rsx! {
            path { d: "M21 11.5a8.5 8.5 0 0 1-8.5 8.5c-1.5 0-3-.4-4.2-1.1L3 20l1.2-5A8.5 8.5 0 1 1 21 11.5Z" }
        },
        "contacts" => rsx! {
            circle { cx: "9", cy: "8", r: "3.5" }
            path { d: "M2.5 20a6.5 6.5 0 0 1 13 0" }
            path { d: "M16 4.6a3.5 3.5 0 0 1 0 6.8" }
            path { d: "M18.6 14.1A6.5 6.5 0 0 1 21.5 20" }
        },
        "discover" => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "m15.5 8.5-2 5-5 2 2-5z" }
        },
        "communities" => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M3 12h18" }
            path { d: "M12 3c2.5 2.4 4 5.6 4 9s-1.5 6.6-4 9c-2.5-2.4-4-5.6-4-9s1.5-6.6 4-9z" }
        },
        "me" => rsx! {
            circle { cx: "12", cy: "8", r: "4" }
            path { d: "M4 21a8 8 0 0 1 16 0" }
        },
        "heart" => rsx! {
            path { d: "M12 20.5C6.5 16.7 3 13.4 3 9.8 3 7 5.2 5 7.8 5c1.5 0 3 .7 4.2 2.2C13.2 5.7 14.7 5 16.2 5 18.8 5 21 7 21 9.8c0 3.6-3.5 6.9-9 10.7Z" }
        },
        "star" => rsx! {
            path { d: "m12 3.5 2.6 5.4 5.9.8-4.3 4.1 1 5.8-5.2-2.8-5.2 2.8 1-5.8-4.3-4.1 5.9-.8z" }
        },
        "info" => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 11v5" }
            path { d: "M12 8h.01" }
        },
        "feed" => rsx! {
            path { d: "M4 6h16M4 12h16M4 18h10" }
        },
        "pen" => rsx! {
            path { d: "m14.5 4.5 5 5L8 21H3v-5L14.5 4.5z" }
            path { d: "m12.5 6.5 5 5" }
        },
        "news" => rsx! {
            path { d: "M4 5h13v14a2 2 0 0 0 2 2H6a2 2 0 0 1-2-2V5z" }
            path { d: "M17 8h3v11a2 2 0 0 1-2 2" }
            path { d: "M7.5 9h6M7.5 13h6M7.5 17h4" }
        },
        "scale" => rsx! {
            path { d: "M12 3v18" }
            path { d: "M5 7h14" }
            path { d: "m7 7-4 7h8L7 7z" }
            path { d: "m17 7-4 7h8l-4-7z" }
            path { d: "M8 21h8" }
        },
        "package" => rsx! {
            path { d: "m12 2.5 8.5 4.5v10L12 21.5 3.5 17V7z" }
            path { d: "M3.5 7 12 11.5 20.5 7" }
            path { d: "M12 11.5v10" }
        },
        "group" => rsx! {
            circle { cx: "9", cy: "8", r: "3.5" }
            path { d: "M2.5 20a6.5 6.5 0 0 1 13 0" }
            path { d: "M16 4.6a3.5 3.5 0 0 1 0 6.8" }
            path { d: "M18.6 14.1A6.5 6.5 0 0 1 21.5 20" }
        },
        "channel" => rsx! {
            path { d: "M4 10v4l11 5V5L4 10z" }
            path { d: "M15 8.5a4 4 0 0 1 0 7" }
            path { d: "M18 6a7.5 7.5 0 0 1 0 12" }
        },
        // Plus variants: new group, new channel, new contact.
        "group-plus" => rsx! {
            circle { cx: "8", cy: "8.5", r: "3" }
            path { d: "M2 19.5a6 6 0 0 1 12 0" }
            path { d: "M14 5.7a3 3 0 0 1 0 5.6" }
            path { d: "M17.5 13.5v5" }
            path { d: "M15 16h5" }
        },
        "channel-plus" => rsx! {
            path { d: "M3 10v4l9 4V6L3 10z" }
            path { d: "M14.5 9a3.5 3.5 0 0 1 0 6" }
            path { d: "M18.5 4.5v5" }
            path { d: "M16 7h5" }
        },
        "contact-plus" => rsx! {
            circle { cx: "9", cy: "8", r: "3.5" }
            path { d: "M2.5 20a6.5 6.5 0 0 1 13 0" }
            path { d: "M18.5 5v6" }
            path { d: "M15.5 8h6" }
        },
        "plus" => rsx! {
            path { d: "M12 5v14M5 12h14" }
        },
        "send" => rsx! {
            path { d: "M21 3 3 10.5l6.5 2.5L12 19.5 21 3z" }
            path { d: "m9.5 13 5-5" }
        },
        "trash" => rsx! {
            path { d: "M4 7h16" }
            path { d: "M9.5 7V4.5h5V7" }
            path { d: "m6.5 7 1 13h9l1-13" }
            path { d: "M10 11v5" }
            path { d: "M14 11v5" }
        },
        "search" => rsx! {
            circle { cx: "11", cy: "11", r: "7" }
            path { d: "m20 20-3.5-3.5" }
        },
        "bell" => rsx! {
            path { d: "M6 9a6 6 0 0 1 12 0c0 5 2 6 2 6H4s2-1 2-6" }
            path { d: "M10 20a2 2 0 0 0 4 0" }
        },
        "eye" => rsx! {
            path { d: "M2 12s3.5-6.5 10-6.5S22 12 22 12s-3.5 6.5-10 6.5S2 12 2 12z" }
            circle { cx: "12", cy: "12", r: "3" }
        },
        "lock" => rsx! {
            rect { x: "5", y: "10", width: "14", height: "10", rx: "2" }
            path { d: "M8 10V7a4 4 0 0 1 8 0v3" }
        },
        _ => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 11v5" }
            path { d: "M12 8h.01" }
        },
    };
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "{size}",
            height: "{size}",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            {paths}
        }
    }
}
