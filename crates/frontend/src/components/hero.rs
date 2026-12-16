use crate::components::icons::IconInstall;
use leptos::*;

#[component]
pub fn Hero(on_open_install: Callback<Option<String>>) -> impl IntoView {
    view! {
        <section id="top" class="hero">
            <div class="container hero-grid">
                <div class="hero-copy">
                    <div class="hero-eyebrow">
                        <img class="eyebrow-3d-icon" src="/assets/icon-3d-shield.png" alt="" />
                        <span>"Custodial Crypto Wallet for iOS & Android"</span>
                    </div>

                    <h1 class="hero-title">
                        "Custodial crypto, "
                        <span class="gradient-word">"built for speed"</span>
                        <span class="amber-dot-accent">"."</span>
                    </h1>

                    <p class="hero-subtitle">
                        "One mobile app to hold, convert, earn, and spend across Spot, Funding, and Earn accounts."
                    </p>

                    <div class="hero-cta-row">
                        <button
                            class="btn-install btn-install-lg"
                            on:click=move |_| on_open_install.call(None)
                        >
                            <IconInstall size=19 />
                            "Install Saifu"
                        </button>
                        <a class="btn-secondary" href="#features">
                            "Explore Features"
                        </a>
                    </div>

                    <div class="hero-store-badges">
                        <button
                            class="store-badge-btn"
                            aria-label="Download on the App Store"
                            on:click=move |_| on_open_install.call(Some("ios".into()))
                        >
                            <img src="/assets/badge-appstore.png" alt="Download on the App Store" />
                        </button>
                        <button
                            class="store-badge-btn"
                            aria-label="Get it on Google Play"
                            on:click=move |_| on_open_install.call(Some("android".into()))
                        >
                            <img src="/assets/badge-googleplay.png" alt="Get it on Google Play" />
                        </button>
                    </div>
                </div>

                <div class="hero-stage">
                    <div class="hero-illustration-backdrop">
                        <img
                            class="hero-character-img"
                            src="/assets/hero-person.png"
                            alt="Saifu Custodial Wallet Mobile App"
                        />
                    </div>
                </div>
            </div>
        </section>
    }
}
