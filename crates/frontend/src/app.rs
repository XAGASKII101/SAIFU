use crate::api::{detect_mobile_platform, fetch_install_catalog};
use crate::components::{
    features_section::FeaturesSection,
    footer::Footer,
    hero::Hero,
    install_section::{InstallModal, InstallSection},
    navbar::Navbar,
    security_reserves::SecuritySection,
};
use leptos::*;
use saifu_shared::InstallCatalog;

#[component]
pub fn App() -> impl IntoView {
    let (catalog, set_catalog) = create_signal::<Option<InstallCatalog>>(None);
    let (install_modal_open, set_install_modal_open) = create_signal(false);
    let (selected_platform, set_selected_platform) =
        create_signal(detect_mobile_platform().to_string());

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(c) = fetch_install_catalog().await {
                set_catalog.set(Some(c));
            }
        });
    });

    let on_open_install = Callback::new(move |plat_opt: Option<String>| {
        if let Some(p) = plat_opt {
            set_selected_platform.set(p);
        }
        set_install_modal_open.set(true);
    });

    let on_close_install = Callback::new(move |_| {
        set_install_modal_open.set(false);
    });

    view! {
        <div class="app-shell">
            <div class="ambient-stage" aria-hidden="true">
                <div class="grid-backdrop"></div>
            </div>

            <Navbar on_open_install=on_open_install />

            <main>
                <Hero on_open_install=on_open_install />

                <FeaturesSection />

                <SecuritySection on_open_install=on_open_install />

                <InstallSection
                    catalog=catalog
                    selected_platform=selected_platform
                    set_selected_platform=set_selected_platform
                />
            </main>

            <Footer on_open_install=on_open_install />

            <InstallModal
                is_open=install_modal_open
                on_close=on_close_install
                catalog=catalog
                selected_platform=selected_platform
                set_selected_platform=set_selected_platform
            />
        </div>
    }
}
