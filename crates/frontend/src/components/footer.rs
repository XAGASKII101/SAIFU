use crate::components::icons::IconInstall;
use leptos::*;

#[component]
pub fn Footer(on_open_install: Callback<Option<String>>) -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container footer-inner">
                <div style="display:flex;align-items:center;gap:14px;">
                    <img src="/assets/saifu-logo.png" alt="SAIFU" style="height:28px;" />
                    <span style="font-size:0.86rem;color:var(--ink-muted);">
                        "Custodial crypto wallet for iOS & Android"
                    </span>
                </div>

                <div style="display:flex;align-items:center;gap:20px;flex-wrap:wrap;">
                    <a href="#features" style="font-size:0.88rem;font-weight:600;color:var(--ink-secondary);text-decoration:none;">"Accounts"</a>
                    <a href="#security" style="font-size:0.88rem;font-weight:600;color:var(--ink-secondary);text-decoration:none;">"Security"</a>
                    <a href="#install" style="font-size:0.88rem;font-weight:600;color:var(--ink-secondary);text-decoration:none;">"Download"</a>
                    <button
                        class="btn-install"
                        on:click=move |_| on_open_install.call(None)
                    >
                        <IconInstall size=16 />
                        "Install"
                    </button>
                </div>
            </div>

            <div class="footer-wave-wrap" aria-hidden="true">
                <img class="footer-wave-img" src="/assets/footer-wave.png" alt="" />
            </div>
        </footer>
    }
}
