pub mod app_experience;
pub mod dashboard;
pub mod features_section;
pub mod footer;
pub mod hero;
pub mod icons;
pub mod install_section;
pub mod navbar;
pub mod security_reserves;

use leptos::*;
use qrcode::{Color, QrCode};

/// Generates a real, ISO-compliant scannable QR code SVG for any URL or string.
#[component]
pub fn RealQrCode(data: String, #[prop(default = 128)] size: u32) -> impl IntoView {
    let (modules_count, dark_rects) = match QrCode::new(data.as_bytes()) {
        Ok(code) => {
            let width = code.width();
            let colors = code.to_colors();
            let mut rects = Vec::new();
            for y in 0..width {
                for x in 0..width {
                    if colors[y * width + x] == Color::Dark {
                        rects.push((x, y));
                    }
                }
            }
            (width, rects)
        }
        Err(_) => (21, Vec::new()),
    };

    let quiet = 2usize;
    let total = modules_count + quiet * 2;
    let vb = format!("0 0 {total} {total}");

    view! {
        <svg
            width=size
            height=size
            viewBox=vb
            role="img"
            aria-label=format!("QR code for {data}")
            style="display:block;background:#ffffff;border-radius:14px;border:1px solid rgba(29,78,216,0.18);flex-shrink:0;"
        >
            <rect width=total height=total fill="#ffffff" />
            {dark_rects
                .into_iter()
                .map(|(x, y)| {
                    view! {
                        <rect
                            x=x + quiet
                            y=y + quiet
                            width="1"
                            height="1"
                            fill="#1E3A8A"
                        />
                    }
                })
                .collect_view()}
        </svg>
    }
}
