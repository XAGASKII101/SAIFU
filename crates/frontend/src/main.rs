mod api;
mod app;
mod components;

use app::App;
use leptos::*;

fn main() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(root) = doc.get_element_by_id("saifu-root") {
            if let Ok(html_root) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(root) {
                mount_to(html_root, App);
                return;
            }
        }
    }
    mount_to_body(App);
}
