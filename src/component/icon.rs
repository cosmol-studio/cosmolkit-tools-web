use dioxus::prelude::*;

pub const MDI_OPEN_IN_NEW: &str = r#"M14,3V5H17.59L7.76,14.83L9.17,16.24L19,6.41V10H21V3M19,19H5V5H12V3H5C3.89,3 3,3.9 3,5V19A2,2 0 0,0 5,21H19A2,2 0 0,0 21,19V12H19V19Z"#;
pub const MDI_CHEVRON_DOWN: &str = r#"M7.41,8.58L12,13.17L16.59,8.58L18,10L12,16L6,10L7.41,8.58Z"#;
pub const MDI_ARROW_RIGHT: &str =
    "M4,11V13H16L10.5,18.5L11.92,19.92L19.84,12L11.92,4.08L10.5,5.5L16,11H4Z";
pub const MDI_IMAGE_OUTLINE: &str = "M19,19H5V5H19M19,3H5A2,2 0 0,0 3,5V19A2,2 0 0,0 5,21H19A2,2 0 0,0 21,19V5A2,2 0 0,0 19,3M13.96,12.29L11.21,15.83L9.25,13.47L6.5,17H17.5L13.96,12.29Z";
pub const MDI_GITHUB: &str = "M12,2A10,10 0 0,0 2,12C2,16.42 4.87,20.17 8.84,21.5C9.34,21.58 9.5,21.27 9.5,21C9.5,20.77 9.5,20.14 9.5,19.31C6.73,19.91 6.14,17.97 6.14,17.97C5.68,16.81 5.03,16.5 5.03,16.5C4.12,15.88 5.1,15.9 5.1,15.9C6.1,15.97 6.63,16.93 6.63,16.93C7.5,18.45 8.97,18 9.54,17.76C9.63,17.11 9.89,16.67 10.17,16.42C7.95,16.17 5.62,15.31 5.62,11.5C5.62,10.39 6,9.5 6.65,8.79C6.55,8.54 6.2,7.5 6.75,6.15C6.75,6.15 7.59,5.88 9.5,7.17C10.29,6.95 11.15,6.84 12,6.84C12.85,6.84 13.71,6.95 14.5,7.17C16.41,5.88 17.25,6.15 17.25,6.15C17.8,7.5 17.45,8.54 17.35,8.79C18,9.5 18.38,10.39 18.38,11.5C18.38,15.32 16.04,16.16 13.81,16.41C14.17,16.72 14.5,17.33 14.5,18.26C14.5,19.6 14.5,20.68 14.5,21C14.5,21.27 14.66,21.59 15.17,21.5C19.14,20.16 22,16.42 22,12A10,10 0 0,0 12,2Z";
pub const MDI_MESSAGE_TEXT_OUTLINE: &str = "M20,2A2,2 0 0,1 22,4V16A2,2 0 0,1 20,18H6L2,22V4C2,2.89 2.9,2 4,2H20M4,4V17.17L5.17,16H20V4H4M6,7H18V9H6V7M6,11H15V13H6V11Z";
pub const MDI_LAPTOP: &str = "M4,6H20V16H4M20,18A2,2 0 0,0 22,16V6C22,4.89 21.1,4 20,4H4C2.89,4 2,4.89 2,6V16A2,2 0 0,0 4,18H0V20H24V18H20Z";
pub const MDI_CHECK: &str = "M21,7L9,19L3.5,13.5L4.91,12.09L9,16.17L19.59,5.59L21,7Z";
pub const MDI_CLOSE: &str = "M19,6.41L17.59,5L12,10.59L6.41,5L5,6.41L10.59,12L5,17.59L6.41,19L12,13.41L17.59,19L19,17.59L13.41,12L19,6.41Z";

#[component]
pub fn MdiIcon(
    path: &'static str,
    #[props(default = 24)] size: u32,
    #[props(default = "currentColor")] color: &'static str,
    #[props(default = "")] class: &'static str,
) -> Element {
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "{color}",
            class: "{class}",
            path {
                d: "{path}"
            }
        }
    }
}

#[component]
pub fn DepictionCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "depiction",
            path { d: "M24 6 39.6 15v18L24 42 8.4 33V15Z" }
            path { d: "M24 11.2 35.1 17.6M35.1 30.4 24 36.8M12.9 30.4V17.6" }
        }
    }
}

#[component]
pub fn FormatCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "format",
            path { d: "M28 6H13a3 3 0 0 0-3 3v30a3 3 0 0 0 3 3h22a3 3 0 0 0 3-3V16Z" }
            path { d: "M28 6v7a3 3 0 0 0 3 3h7" }
            path { d: "M16 24h16m-4-4 4 4-4 4M32 34H16m4-4-4 4 4 4" }
        }
    }
}

#[component]
pub fn ConformerCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "conformer",
            path { d: "M20.2 26.4 12.7 32.6M27.8 26.4 35.3 32.6M25.8 18.3 28.7 11.7" }
            path { d: "M20.8 19.2 15.3 12.7" }
            circle { cx: "24", cy: "23", r: "5", fill: "currentColor", fill_opacity: "0.12" }
            circle { cx: "9.5", cy: "35.2", r: "4" }
            circle { cx: "38.5", cy: "35.2", r: "4" }
            circle { cx: "30.3", cy: "8", r: "4" }
            circle { cx: "13", cy: "10", r: "3.5" }
        }
    }
}

#[component]
pub fn IdentifierCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "identifier",
            path { d: "M25 20a10 10 0 1 0-6 6l15 15h7v-7h-5v-5h-5Z" }
            circle { cx: "13", cy: "14", r: "2.5" }
        }
    }
}

#[component]
pub fn PropertiesCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "properties",
            rect { x: "10", y: "6", width: "28", height: "36", rx: "4" }
            rect { x: "16", y: "12", width: "16", height: "8", rx: "1" }
            path { d: "M16 27h2m6 0h2m-10 8h2m6 0h2M32 27v8" }
        }
    }
}

#[component]
pub fn CanonicalCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "canonical",
            circle { cx: "10", cy: "10", r: "3.5" }
            circle { cx: "10", cy: "38", r: "3.5" }
            path { d: "M10 13.5V16a8 8 0 0 0 8 8h13M10 34.5V32a8 8 0 0 1 8-8M27 20l4 4-4 4" }
            circle { cx: "40", cy: "24", r: "4" }
        }
    }
}

#[component]
pub fn FilterAlertCardIcon(class: &'static str, label: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 48 48",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2.2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "img",
            "aria-label": label,
            "data-card-icon": "filter-alert",
            path { d: "M6 8h30v4L24 25v13l-6 3V25L6 12Z" }
            circle { cx: "36", cy: "34", r: "8", fill: "currentColor", fill_opacity: "0.08" }
            path { d: "M36 30v4" }
            circle { cx: "36", cy: "38", r: "1", fill: "currentColor", stroke: "none" }
        }
    }
}
