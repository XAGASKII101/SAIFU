use crate::components::icons::IconCheck;
use leptos::*;

#[component]
pub fn FeaturesSection() -> impl IntoView {
    view! {
        <section id="features" class="section-pad features-section">
            <div class="container">
                <div class="section-head">
                    <h2 class="section-title">"Everything inside one mobile wallet."</h2>
                    <p class="section-desc">
                        "Dedicated custodial accounts structured for holding, converting, and everyday spending."
                    </p>
                </div>

                <div class="features-grid">
                    <article class="feature-card">
                        <div class="feature-icon-wrap">
                            <img src="/assets/icon-3d-wallet.png" alt="Spot & Funding Accounts" />
                        </div>
                        <h3 class="feature-title">"Spot, Funding & Earn"</h3>
                        <p class="feature-text">
                            "Keep trading liquidity, everyday spending balances, and yield-earning positions cleanly separated inside one app."
                        </p>
                        <ul class="feature-list">
                            <li><IconCheck size=15 /><span>"Spot account for fast asset conversion"</span></li>
                            <li><IconCheck size=15 /><span>"Funding account linked to your Saifu Card"</span></li>
                            <li><IconCheck size=15 /><span>"Flexible Earn vaults with transparent terms"</span></li>
                        </ul>
                    </article>

                    <article class="feature-card">
                        <div class="feature-icon-wrap">
                            <img src="/assets/icon-3d-swap.png" alt="Instant Asset Conversion" />
                        </div>
                        <h3 class="feature-title">"Instant Swaps"</h3>
                        <p class="feature-text">
                            "Convert supported digital assets inside your custodial vault in one tap without waiting for on-chain block confirmations."
                        </p>
                        <ul class="feature-list">
                            <li><IconCheck size=15 /><span>"Internal ledger settlement in one flow"</span></li>
                            <li><IconCheck size=15 /><span>"Clear quote preview before confirming"</span></li>
                            <li><IconCheck size=15 /><span>"Zero manual gas configuration"</span></li>
                        </ul>
                    </article>

                    <article class="feature-card">
                        <div class="feature-icon-wrap">
                            <img src="/assets/icon-3d-coins.png" alt="Multi-Network Deposits & Transfers" />
                        </div>
                        <h3 class="feature-title">"Multi-Network Transfers"</h3>
                        <p class="feature-text">
                            "Deposit and withdraw across major networks with guided address checks, memo validation, and instant internal sends."
                        </p>
                        <ul class="feature-list">
                            <li><IconCheck size=15 /><span>"QR address scanning and shareable links"</span></li>
                            <li><IconCheck size=15 /><span>"Whitelisted destination address protection"</span></li>
                            <li><IconCheck size=15 /><span>"Real-time deposit and withdrawal status"</span></li>
                        </ul>
                    </article>
                </div>
            </div>
        </section>
    }
}
