//! Line-icon set, ported from the design's `atoms.jsx` `Icon`.
//!
//! Returns the raw `<svg>` markup so it can be injected via `inner_html`.
//! `stroke="currentColor"` means the icon inherits the parent element's color.

/// Build the SVG markup for `name` at the given pixel `size` and `stroke` width.
pub fn icon_svg(name: &str, size: f64, stroke: f64) -> String {
    let inner = match name {
        "budget" => {
            r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18M9 9v11"/>"#
        }
        "accounts" => {
            r#"<rect x="3" y="6" width="18" height="13" rx="2"/><path d="M3 10h18M16 15h2"/>"#
        }
        "receipts" => {
            r#"<path d="M6 3h12v18l-2-1.4-2 1.4-2-1.4-2 1.4-2-1.4L6 21z"/><path d="M9 8h6M9 12h6"/>"#
        }
        "reports" => {
            r#"<path d="M4 20V4M4 20h16"/><rect x="8" y="11" width="3" height="6"/><rect x="14" y="7" width="3" height="10"/>"#
        }
        "scan" => {
            r#"<path d="M4 8V6a2 2 0 0 1 2-2h2M16 4h2a2 2 0 0 1 2 2v2M20 16v2a2 2 0 0 1-2 2h-2M8 20H6a2 2 0 0 1-2-2v-2"/><path d="M4 12h16"/>"#
        }
        "search" => r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-3.2-3.2"/>"#,
        "chevdown" => r#"<path d="m6 9 6 6 6-6"/>"#,
        "chevright" => r#"<path d="m9 6 6 6-6 6"/>"#,
        "chevleft" => r#"<path d="m15 6-6 6 6 6"/>"#,
        "check" => r#"<path d="m5 12 5 5L20 6"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "x" => r#"<path d="M6 6l12 12M18 6 6 18"/>"#,
        "calendar" => {
            r#"<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M3 9h18M8 3v4M16 3v4"/>"#
        }
        "settings" => {
            r#"<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 0 0-.1-1l2-1.5-2-3.4-2.3 1a7 7 0 0 0-1.7-1l-.3-2.5h-4l-.3 2.5a7 7 0 0 0-1.7 1l-2.3-1-2 3.4 2 1.5a7 7 0 0 0 0 2l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 1.7 1l.3 2.5h4l.3-2.5a7 7 0 0 0 1.7-1l2.3 1 2-3.4-2-1.5a7 7 0 0 0 .1-1z"/>"#
        }
        "warn" => {
            r#"<path d="M12 9v4M12 17h.01"/><path d="M10.3 4.3 2.6 18a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 4.3a2 2 0 0 0-3.4 0z"/>"#
        }
        "logo" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v10M9 9.5c0-1.4 1.3-2 3-2s2.6.9 2.6 2.2c0 2.8-5.6 1.5-5.6 4.4 0 1.3 1.2 2.2 3 2.2s3-.8 3-2.2"/>"#
        }
        // theme toggle (not in the original set)
        "sun" => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M19.1 4.9l-1.4 1.4M6.3 17.7l-1.4 1.4"/>"#
        }
        "moon" => r#"<path d="M21 12.8A9 9 0 1 1 11.2 3 7 7 0 0 0 21 12.8z"/>"#,
        "logout" => {
            r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="M16 17l5-5-5-5M21 12H9"/>"#
        }
        _ => "",
    };
    format!(
        r#"<svg width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round">{inner}</svg>"#
    )
}
