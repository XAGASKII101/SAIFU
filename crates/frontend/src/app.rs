use crate::api::{detect_mobile_platform, fetch_install_catalog, is_launched_as_pwa};
use crate::components::{
    app_experience::AppExperience,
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
    // When launched as the installed PWA (/?app=1 or standalone mode), start directly at the Splash Screen -> Onboarding -> Auth
    let (in_app_flow, set_in_app_flow) = create_signal(is_launched_as_pwa());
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

    let on_continue_to_app = Callback::new(move |_| {
        set_install_modal_open.set(false);
        set_in_app_flow.set(true);
    });

    let on_exit_app = Callback::new(move |_| {
        set_in_app_flow.set(false);
    });

    view! {
        {move || {
            if in_app_flow.get() {
                return view! { <AppExperience on_exit=on_exit_app /> }.into_view();
            }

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
                            on_continue_to_app=on_continue_to_app
                        />
                    </main>

                    <Footer on_open_install=on_open_install />

                    <InstallModal
                        is_open=install_modal_open
                        on_close=on_close_install
                        on_continue_to_app=on_continue_to_app
                        catalog=catalog
                        selected_platform=selected_platform
                        set_selected_platform=set_selected_platform
                    />
                </div>
            }.into_view()
        }}
    }
}
