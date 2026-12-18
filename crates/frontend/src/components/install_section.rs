use crate::api::{copy_to_clipboard, current_pwa_url, trigger_native_pwa_install};
use crate::components::icons::{IconArrowRight, IconClose, IconCopy, IconInstall, PlatformIcon};
use crate::components::RealQrCode;
use leptos::*;
use saifu_shared::{InstallCatalog, InstallPlatform};

#[component]
pub fn InstallSection(
    catalog: ReadSignal<Option<InstallCatalog>>,
    selected_platform: ReadSignal<String>,
    set_selected_platform: WriteSignal<String>,
    on_continue_to_app: Callback<()>,
) -> impl IntoView {
    let (copied_url, set_copied_url) = create_signal(false);
    let (install_hint, set_install_hint) = create_signal::<Option<String>>(None);

    let active_plat = create_memo(move |_| {
        let sel = selected_platform.get();
        catalog
            .get()
            .and_then(|c| c.platforms.into_iter().find(|p| p.id == sel))
    });

    view! {
        <section id="install" class="section-pad">
            <div class="container">
                <div class="install-hub">
                    <div class="install-grid">
                        <div>
                            <div class="install-bot-header">
                                <img class="saifu-bot-img" src="/assets/saifu-bot.png" alt="Saifu Mobile Assistant" />
                                <div>
                                    <h2 class="section-title" style="color:#ffffff;margin-bottom:6px;">
                                        "Install Saifu Web App"
                                    </h2>
                                    <p style="color:rgba(255,255,255,0.84);font-size:0.96rem;">
                                        "Works on iOS and Android right from your browser."
                                    </p>
                                </div>
                            </div>

                            <div class="platform-selector-grid">
                                {move || {
                                    catalog
                                        .get()
                                        .map(|c| c.platforms)
                                        .unwrap_or_default()
                                        .into_iter()
                                        .map(|p| {
                                            let pid = p.id.clone();
                                            let pid_cmp = p.id.clone();
                                            let icon_id = p.id.clone();
                                            view! {
                                                <button
                                                    class=move || {
                                                        if selected_platform.get() == pid_cmp {
                                                            "plat-btn active"
                                                        } else {
                                                            "plat-btn"
                                                        }
                                                    }
                                                    on:click=move |_| {
                                                        set_copied_url.set(false);
                                                        set_install_hint.set(None);
                                                        set_selected_platform.set(pid.clone());
                                                    }
                                                >
                                                    <div style="display:flex;align-items:center;gap:12px;">
                                                        <PlatformIcon id=icon_id size=20 />
                                                        <div>
                                                            <div style="font-size:0.74rem;opacity:0.78;font-weight:600;">{p.store_name}</div>
                                                            <div style="font-size:1rem;font-weight:700;">{p.name}</div>
                                                        </div>
                                                    </div>
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>

                            <div class="install-store-row">
                                <button
                                    class="store-badge-btn"
                                    aria-label="Select iOS"
                                    on:click=move |_| {
                                        set_copied_url.set(false);
                                        set_install_hint.set(None);
                                        set_selected_platform.set("ios".into());
                                    }
                                >
                                    <img src="/assets/badge-appstore.png" alt="iOS Install" />
                                </button>
                                <button
                                    class="store-badge-btn"
                                    aria-label="Select Android"
                                    on:click=move |_| {
                                        set_copied_url.set(false);
                                        set_install_hint.set(None);
                                        set_selected_platform.set("android".into());
                                    }
                                >
                                    <img src="/assets/badge-googleplay.png" alt="Android Install" />
                                </button>
                            </div>
                        </div>

                        <div class="install-detail-card">
                            {move || match active_plat.get() {
                                Some(p) => render_mobile_install_card(
                                    p,
                                    copied_url,
                                    set_copied_url,
                                    install_hint,
                                    set_install_hint,
                                    on_continue_to_app,
                                ),
                                None => view! { <div>"Loading..."</div> }.into_view(),
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
pub fn InstallModal(
    is_open: ReadSignal<bool>,
    on_close: Callback<()>,
    on_continue_to_app: Callback<()>,
    catalog: ReadSignal<Option<InstallCatalog>>,
    selected_platform: ReadSignal<String>,
    set_selected_platform: WriteSignal<String>,
) -> impl IntoView {
    let (copied_url, set_copied_url) = create_signal(false);
    let (install_hint, set_install_hint) = create_signal::<Option<String>>(None);

    let active_plat = create_memo(move |_| {
        let sel = selected_platform.get();
        catalog
            .get()
            .and_then(|c| c.platforms.into_iter().find(|p| p.id == sel))
    });

    view! {
        {move || {
            if !is_open.get() {
                return ().into_view();
            }
            view! {
                <div
                    class="modal-backdrop"
                    on:click=move |_| on_close.call(())
                >
                    <div
                        class="modal-card"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:16px;">
                            <img src="/assets/saifu-logo.png" alt="Saifu" style="height:28px;" />
                            <button
                                class="mini-action-btn"
                                style="display:inline-flex;align-items:center;gap:6px;"
                                on:click=move |_| on_close.call(())
                            >
                                <IconClose size=14 />
                                "Close"
                            </button>
                        </div>

                        <div class="bucket-tabs" style="margin-bottom:16px;">
                            {move || {
                                catalog
                                    .get()
                                    .map(|c| c.platforms)
                                    .unwrap_or_default()
                                    .into_iter()
                                    .map(|p| {
                                        let pid = p.id.clone();
                                        let pid_cmp = p.id.clone();
                                        let icon_id = p.id.clone();
                                        view! {
                                            <button
                                                class=move || {
                                                    if selected_platform.get() == pid_cmp {
                                                        "tab-btn active"
                                                    } else {
                                                        "tab-btn"
                                                    }
                                                }
                                                style="display:inline-flex;align-items:center;gap:6px;"
                                                on:click=move |_| {
                                                    set_copied_url.set(false);
                                                    set_install_hint.set(None);
                                                    set_selected_platform.set(pid.clone());
                                                }
                                            >
                                                <PlatformIcon id=icon_id size=15 />
                                                {p.name}
                                            </button>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>

                        {move || match active_plat.get() {
                            Some(p) => render_mobile_install_card(
                                p,
                                copied_url,
                                set_copied_url,
                                install_hint,
                                set_install_hint,
                                on_continue_to_app,
                            ),
                            None => view! { <div>"Loading..."</div> }.into_view(),
                        }}
                    </div>
                </div>
            }.into_view()
        }}
    }
}

fn render_mobile_install_card(
    p: InstallPlatform,
    copied_url: ReadSignal<bool>,
    set_copied_url: WriteSignal<bool>,
    install_hint: ReadSignal<Option<String>>,
    set_install_hint: WriteSignal<Option<String>>,
    on_continue_to_app: Callback<()>,
) -> View {
    let pwa_url = current_pwa_url();
    let url_for_copy = pwa_url.clone();
    let qr_data = pwa_url.clone();
    let plat_id = p.id.clone();

    let on_install_pwa = move |_| {
        let pid = plat_id.clone();
        spawn_local(async move {
            let outcome = trigger_native_pwa_install().await;
            match outcome.as_str() {
                "accepted" => {
                    set_install_hint.set(Some(
                        "Saifu added to your home screen! Click 'I've installed — Continue to App' below.".to_string(),
                    ));
                }
                "dismissed" => {
                    set_install_hint.set(Some(
                        "Install prompt dismissed. You can install anytime from your browser menu.".to_string(),
                    ));
                }
                _ => {
                    let msg = if pid == "ios" {
                        "On iPhone/iPad Safari: tap the Share button, then choose 'Add to Home Screen'."
                    } else {
                        "In your browser menu (⋮), tap 'Install App' or 'Add to Home Screen' — or launch the web app directly below."
                    };
                    set_install_hint.set(Some(msg.to_string()));
                }
            }
        });
    };

    view! {
        <div>
            <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;margin-bottom:8px;">
                <div style="display:flex;align-items:center;gap:10px;">
                    <PlatformIcon id=p.id.clone() size=22 />
                    <h3 class="display-font" style="font-size:1.35rem;color:var(--saifu-blue-dark);">
                        {format!("Saifu for {}", p.name)}
                    </h3>
                </div>
                <span class="bucket-pill">{p.requirements}</span>
            </div>

            <p style="font-size:0.92rem;color:var(--ink-secondary);margin-bottom:16px;">
                {p.summary}
            </p>

            <div class="qr-card-row">
                <RealQrCode data=qr_data size=128 />
                <div class="qr-card-info">
                    <div style="font-weight:700;color:var(--saifu-blue-dark);margin-bottom:4px;">
                        {format!("Scan with your {} camera", p.name)}
                    </div>
                    <p style="font-size:0.84rem;color:var(--ink-secondary);margin-bottom:10px;">
                        "Opens the Saifu Web App directly on your phone."
                    </p>
                    <div class="cmd-box" style="margin:0;">
                        <code class="mono" style="color:var(--saifu-blue-dark);font-weight:600;font-size:0.78rem;">{pwa_url}</code>
                        <button
                            class="preset-chip"
                            on:click=move |_| {
                                copy_to_clipboard(&url_for_copy);
                                set_copied_url.set(true);
                            }
                        >
                            <IconCopy size=13 />
                            {move || if copied_url.get() { "Copied" } else { "Copy" }}
                        </button>
                    </div>
                </div>
            </div>

            {move || install_hint.get().map(|msg| view! {
                <div class="pwa-install-hint">{msg}</div>
            })}

            <div class="install-badge-cta">
                <button
                    class="btn-secondary"
                    style="min-height:44px;padding:10px 18px;"
                    on:click=on_install_pwa
                >
                    <IconInstall size=17 />
                    "Install PWA"
                </button>

                <button
                    class="btn-install"
                    on:click=move |_| on_continue_to_app.call(())
                >
                    "I've installed — Continue to App"
                    <IconArrowRight size=16 />
                </button>
            </div>
        </div>
    }.into_view()
}
