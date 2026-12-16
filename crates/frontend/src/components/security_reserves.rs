use leptos::*;

#[component]
pub fn SecuritySection(on_open_install: Callback<Option<String>>) -> impl IntoView {
    view! {
        <section id="security" class="section-pad">
            <div class="container">
                <div class="section-head">
                    <h2 class="section-title">"Built for custody."</h2>
                    <p class="section-desc">
                        "Segregated storage, biometric passkeys, and hardware-backed key shards."
                    </p>
                </div>

                <div class="security-grid">
                    <div class="security-card">
                        <div class="security-3d-wrap">
                            <img class="security-3d-img" src="/assets/icon-3d-shield.png" alt="Passkey Protection" />
                        </div>
                        <h3 class="security-card-title">"Biometric Passkeys"</h3>
                        <p class="security-card-text">
                            "Sensitive actions and withdrawals require Face ID, Touch ID, or Android biometric verification."
                        </p>
                    </div>

                    <div class="security-card">
                        <div class="security-3d-wrap">
                            <img class="security-3d-img" src="/assets/icon-3d-wallet.png" alt="Segregated Vaults" />
                        </div>
                        <h3 class="security-card-title">"Segregated Custody"</h3>
                        <p class="security-card-text">
                            "Client holdings are stored in dedicated vaults isolated from operational accounts."
                        </p>
                    </div>

                    <div class="security-card">
                        <div class="security-3d-wrap">
                            <img class="security-3d-img" src="/assets/icon-3d-swap.png" alt="Allowlist Controls" />
                        </div>
                        <h3 class="security-card-title">"Allowlist Controls"</h3>
                        <p class="security-card-text">
                            "Lock withdrawals to pre-approved destination addresses with instant device alerts."
                        </p>
                    </div>
                </div>

                <div class="card-spotlight">
                    <div>
                        <div class="card-spotlight-tag">"SAIFU CARD"</div>
                        <h3 class="display-font card-spotlight-title">
                            "Spend from your custodial balance anywhere."
                        </h3>
                        <p class="card-spotlight-desc">
                            "Pair your Funding balance with the contactless Saifu Card and manage card controls right from iOS or Android."
                        </p>
                        <div class="card-spotlight-actions">
                            <button
                                class="btn-install"
                                on:click=move |_| on_open_install.call(None)
                            >
                                "Get the App"
                            </button>
                            <div class="card-pill-note">
                                <img src="/assets/icon-3d-coins.png" alt="" />
                                <span>"Instant Funding Top-Up"</span>
                            </div>
                        </div>
                    </div>

                    <div class="card-spotlight-media">
                        <img class="saifu-card-img" src="/assets/saifu-card.png" alt="Saifu Contactless Card" />
                    </div>
                </div>
            </div>
        </section>
    }
}
