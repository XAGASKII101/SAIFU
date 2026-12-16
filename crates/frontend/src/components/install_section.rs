use crate::api::copy_to_clipboard;
use crate::components::icons::{IconArrowRight, IconClose, IconCopy, PlatformIcon};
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
                                        "Get Saifu on Mobile"
                                    </h2>
                                    <p style="color:rgba(255,255,255,0.84);font-size:0.96rem;">
                                        "Available for iOS and Android."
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
                                    aria-label="Select iOS App Store"
                                    on:click=move |_| {
                                        set_copied_url.set(false);
                                        set_selected_platform.set("ios".into());
                                    }
                                >
                                    <img src="/assets/badge-appstore.png" alt="Download on the App Store" />
                                </button>
                                <button
                                    class="store-badge-btn"
                                    aria-label="Select Android Google Play"
                                    on:click=move |_| {
                                        set_copied_url.set(false);
                                        set_selected_platform.set("android".into());
                                    }
                                >
                                    <img src="/assets/badge-googleplay.png" alt="Get it on Google Play" />
                                </button>
                            </div>
                        </div>

                        <div class="install-detail-card">
                            {move || match active_plat.get() {
                                Some(p) => render_mobile_install_card(p, copied_url, set_copied_url, on_continue_to_app),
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
                            Some(p) => render_mobile_install_card(p, copied_url, set_copied_url, on_continue_to_app),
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
    on_continue_to_app: Callback<()>,
) -> View {
    let url_for_copy = p.download_url.clone();
    let qr_data = p.download_url.clone();
    view! {
        <div>
            <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;margin-bottom:8px;">
                <div style="display:flex;align-items:center;gap:10px;">
                    <PlatformIcon id=p.id.clone() size=22 />
                    <h3 class="display-font" style="font-size:1.35rem;color:var(--saifu-purple);">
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
                    <div style="font-weight:700;color:var(--saifu-purple);margin-bottom:4px;">
                        {format!("Scan with your {} camera", p.name)}
                    </div>
                    <p style="font-size:0.84rem;color:var(--ink-secondary);margin-bottom:10px;">
                        {format!("Opens Saifu directly in the {}.", p.store_name)}
                    </p>
                    <div class="cmd-box" style="margin:0;">
                        <code class="mono" style="color:var(--saifu-purple);font-weight:600;font-size:0.78rem;">{p.download_url.clone()}</code>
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

            <div class="install-badge-cta">
                <a
                    class="store-badge-link"
                    href=p.download_url
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    <img src=p.badge_path alt=format!("Get Saifu on {}", p.store_name) />
                </a>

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
