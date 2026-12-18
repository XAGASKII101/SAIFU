use crate::api::{
    copy_to_clipboard, default_wallet_overview, fetch_wallet_overview, fmt_qty, fmt_usd,
    wallet_deposit, wallet_swap, wallet_transfer, wallet_withdraw,
};
use crate::components::icons::{
    IconArrowDownLeft, IconArrowUpRight, IconCopy, IconEye, IconSwap, IconTransfer, TokenEmblem,
};
use crate::components::RealQrCode;
use leptos::*;
use saifu_shared::{
    AuthSession, DepositRequest, SwapRequest, TransferRequest, WalletBucket, WalletOverview,
    WithdrawRequest,
};

#[component]
pub fn WalletDashboard(
    session: AuthSession,
    on_sign_out: Callback<()>,
    on_exit_to_site: Callback<()>,
) -> impl IntoView {
    let (overview, set_overview) = create_signal::<WalletOverview>(default_wallet_overview());
    let (hide_balances, set_hide_balances) = create_signal(false);
    let (bucket_filter, set_bucket_filter) = create_signal("all".to_string());
    let (active_action, set_active_action) = create_signal("deposit".to_string());

    // Action form states
    let (dep_symbol, set_dep_symbol) = create_signal("USDC".to_string());
    let (dep_network, set_dep_network) = create_signal("Arbitrum One".to_string());
    let (dep_amount, set_dep_amount) = create_signal("1000".to_string());
    let (deposit_addr, set_deposit_addr) =
        create_signal("0x5a1f8492e1a7c9b044d2e8b9c4d2".to_string());

    let (swap_from, set_swap_from) = create_signal("USDC".to_string());
    let (swap_to, set_swap_to) = create_signal("BTC".to_string());
    let (swap_amount, set_swap_amount) = create_signal("500".to_string());

    let (wdr_symbol, set_wdr_symbol) = create_signal("USDC".to_string());
    let (wdr_network, set_wdr_network) = create_signal("Arbitrum One".to_string());
    let (wdr_dest, set_wdr_dest) =
        create_signal("0x9934a1c8b0f214d7e39c10ab44e1d".to_string());
    let (wdr_amount, set_wdr_amount) = create_signal("100".to_string());

    let (trf_symbol, set_trf_symbol) = create_signal("USDC".to_string());
    let (trf_from, set_trf_from) = create_signal("Spot".to_string());
    let (trf_to, set_trf_to) = create_signal("Funding".to_string());
    let (trf_amount, set_trf_amount) = create_signal("150".to_string());

    let (busy, set_busy) = create_signal(false);
    let (feedback, set_feedback) = create_signal::<Option<(bool, String)>>(None);

    create_effect(move |_| {
        spawn_local(async move {
            let ov = fetch_wallet_overview().await;
            set_overview.set(ov);
        });
    });

    let spot_balance_for = move |sym: String| -> f64 {
        overview
            .get()
            .holdings
            .into_iter()
            .find(|h| h.symbol == sym && h.bucket == WalletBucket::Spot)
            .map(|h| h.balance)
            .unwrap_or(0.0)
    };

    let swap_quote = create_memo(move |_| {
        let amt = swap_amount.get().parse::<f64>().unwrap_or(0.0).max(0.0);
        let ov = overview.get();
        let p_from = ov
            .rates
            .iter()
            .find(|r| r.symbol == swap_from.get())
            .map(|r| r.unit_usd)
            .unwrap_or(1.0);
        let p_to = ov
            .rates
            .iter()
            .find(|r| r.symbol == swap_to.get())
            .map(|r| r.unit_usd)
            .unwrap_or(1.0);
        amt * (p_from / p_to)
    });

    let on_deposit = move |_| {
        if busy.get() {
            return;
        }
        let amount = dep_amount.get().parse::<f64>().unwrap_or(0.0);
        let req = DepositRequest {
            symbol: dep_symbol.get(),
            network: dep_network.get(),
            amount,
        };
        let cur = overview.get();
        set_busy.set(true);
        set_feedback.set(None);
        spawn_local(async move {
            match wallet_deposit(&req, &cur).await {
                Ok(res) => {
                    set_deposit_addr.set(res.deposit_address);
                    set_overview.set(res.overview);
                    set_feedback.set(Some((
                        true,
                        format!("Credited +{} {} to Spot", fmt_qty(res.credited_amount), req.symbol),
                    )));
                }
                Err(e) => set_feedback.set(Some((false, e))),
            }
            set_busy.set(false);
        });
    };

    let on_swap = move |_| {
        if busy.get() {
            return;
        }
        let amount = swap_amount.get().parse::<f64>().unwrap_or(0.0);
        let req = SwapRequest {
            from_symbol: swap_from.get(),
            to_symbol: swap_to.get(),
            amount,
        };
        let cur = overview.get();
        set_busy.set(true);
        set_feedback.set(None);
        spawn_local(async move {
            match wallet_swap(&req, &cur).await {
                Ok(res) => {
                    set_overview.set(res.overview);
                    set_feedback.set(Some((
                        true,
                        format!(
                            "Swapped {} · Received {} {}",
                            res.receipt_id,
                            fmt_qty(res.received_amount),
                            req.to_symbol
                        ),
                    )));
                }
                Err(e) => set_feedback.set(Some((false, e))),
            }
            set_busy.set(false);
        });
    };

    let on_withdraw = move |_| {
        if busy.get() {
            return;
        }
        let amount = wdr_amount.get().parse::<f64>().unwrap_or(0.0);
        let req = WithdrawRequest {
            symbol: wdr_symbol.get(),
            network: wdr_network.get(),
            destination: wdr_dest.get(),
            amount,
        };
        let cur = overview.get();
        set_busy.set(true);
        set_feedback.set(None);
        spawn_local(async move {
            match wallet_withdraw(&req, &cur).await {
                Ok(res) => {
                    set_overview.set(res.overview);
                    set_feedback.set(Some((true, format!("Sent {}", res.tx_id))));
                }
                Err(e) => set_feedback.set(Some((false, e))),
            }
            set_busy.set(false);
        });
    };

    let on_transfer = move |_| {
        if busy.get() {
            return;
        }
        let amount = trf_amount.get().parse::<f64>().unwrap_or(0.0);
        let Some(from_b) = WalletBucket::from_str_name(&trf_from.get()) else {
            return;
        };
        let Some(to_b) = WalletBucket::from_str_name(&trf_to.get()) else {
            return;
        };
        let req = TransferRequest {
            symbol: trf_symbol.get(),
            from_bucket: from_b,
            to_bucket: to_b,
            amount,
        };
        let cur = overview.get();
        set_busy.set(true);
        set_feedback.set(None);
        spawn_local(async move {
            match wallet_transfer(&req, &cur).await {
                Ok(ov) => {
                    set_overview.set(ov);
                    set_feedback.set(Some((
                        true,
                        format!(
                            "Moved {} {} from {} to {}",
                            fmt_qty(req.amount),
                            req.symbol,
                            from_b.label(),
                            to_b.label()
                        ),
                    )));
                }
                Err(e) => set_feedback.set(Some((false, e))),
            }
            set_busy.set(false);
        });
    };

    let user_name = session.display_name.clone();
    let user_id = session.account_id.clone();

    view! {
        <div class="dash-shell">
            <header class="dash-topbar">
                <div class="dash-topbar-inner">
                    <div class="dash-brand-group">
                        <img src="/assets/saifu-logo.png" alt="Saifu" style="height:28px;" />
                        <span class="dash-account-pill">
                            {format!("{user_name} · {user_id}")}
                        </span>
                    </div>

                    <div class="dash-top-actions">
                        <button class="mini-action-btn" on:click=move |_| on_exit_to_site.call(())>
                            "Website"
                        </button>
                        <button class="mini-action-btn" on:click=move |_| on_sign_out.call(())>
                            "Sign Out"
                        </button>
                    </div>
                </div>
            </header>

            <main class="dash-main">
                // Total Balance Banner + Quick Actions
                <section class="dash-hero-card">
                    <div class="dash-balance-col">
                        <div class="dash-balance-label-row">
                            <span>"Total Custodial Balance"</span>
                            <button
                                class="dash-eye-btn"
                                aria-label="Toggle balance visibility"
                                on:click=move |_| set_hide_balances.update(|v| *v = !*v)
                            >
                                <IconEye size=16 />
                            </button>
                        </div>

                        <div class="dash-total-amount mono">
                            {move || {
                                if hide_balances.get() {
                                    "••••••••".to_string()
                                } else {
                                    fmt_usd(overview.get().total_usd)
                                }
                            }}
                        </div>

                        <div class="dash-bucket-summary">
                            {move || {
                                let ov = overview.get();
                                let sum_bucket = |b: WalletBucket| -> f64 {
                                    ov.holdings
                                        .iter()
                                        .filter(|h| h.bucket == b)
                                        .map(|h| h.usd_value)
                                        .sum()
                                };
                                [
                                    ("Spot", sum_bucket(WalletBucket::Spot)),
                                    ("Funding", sum_bucket(WalletBucket::Funding)),
                                    ("Earn", sum_bucket(WalletBucket::Earn)),
                                ]
                                .into_iter()
                                .map(|(lbl, val)| {
                                    view! {
                                        <div class="dash-bucket-chip">
                                            <span>{lbl}</span>
                                            <strong class="mono">
                                                {if hide_balances.get() { "••••".to_string() } else { fmt_usd(val) }}
                                            </strong>
                                        </div>
                                    }
                                })
                                .collect_view()
                            }}
                        </div>
                    </div>

                    <div class="dash-quick-grid">
                        <button
                            class=move || if active_action.get() == "deposit" { "dash-quick-btn active" } else { "dash-quick-btn" }
                            on:click=move |_| { set_feedback.set(None); set_active_action.set("deposit".into()); }
                        >
                            <IconArrowDownLeft size=18 />
                            <span>"Deposit"</span>
                        </button>
                        <button
                            class=move || if active_action.get() == "swap" { "dash-quick-btn active" } else { "dash-quick-btn" }
                            on:click=move |_| { set_feedback.set(None); set_active_action.set("swap".into()); }
                        >
                            <IconSwap size=18 />
                            <span>"Swap"</span>
                        </button>
                        <button
                            class=move || if active_action.get() == "withdraw" { "dash-quick-btn active" } else { "dash-quick-btn" }
                            on:click=move |_| { set_feedback.set(None); set_active_action.set("withdraw".into()); }
                        >
                            <IconArrowUpRight size=18 />
                            <span>"Send"</span>
                        </button>
                        <button
                            class=move || if active_action.get() == "transfer" { "dash-quick-btn active" } else { "dash-quick-btn" }
                            on:click=move |_| { set_feedback.set(None); set_active_action.set("transfer".into()); }
                        >
                            <IconTransfer size=18 />
                            <span>"Transfer"</span>
                        </button>
                    </div>
                </section>

                <div class="dash-grid">
                    // Left: Holdings & Activity
                    <div class="dash-column">
                        <section class="dash-panel">
                            <div class="dash-panel-head">
                                <h2 class="display-font" style="font-size:1.2rem;">"Accounts & Assets"</h2>
                                <div class="bucket-tabs">
                                    {["all", "Spot", "Funding", "Earn"]
                                        .into_iter()
                                        .map(|tab| {
                                            let tv = tab.to_string();
                                            let lbl = if tab == "all" { "All" } else { tab };
                                            view! {
                                                <button
                                                    class=move || if bucket_filter.get() == tv { "tab-btn active" } else { "tab-btn" }
                                                    on:click=move |_| set_bucket_filter.set(tab.to_string())
                                                >
                                                    {lbl}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>

                            <div class="dash-holdings-list">
                                {move || {
                                    let filter = bucket_filter.get();
                                    let hidden = hide_balances.get();
                                    overview
                                        .get()
                                        .holdings
                                        .into_iter()
                                        .filter(|h| filter == "all" || h.bucket.label() == filter)
                                        .map(|h| {
                                            let sym_icon = h.symbol.clone();
                                            let sym_qty = h.symbol.clone();
                                            let sym_btn = h.symbol.clone();
                                            view! {
                                                <div class="dash-holding-row">
                                                    <div class="asset-left">
                                                        <TokenEmblem symbol=sym_icon size=34 />
                                                        <div>
                                                            <div style="display:flex;align-items:center;gap:7px;">
                                                                <strong>{h.symbol}</strong>
                                                                <span class="bucket-pill">{h.bucket.label()}</span>
                                                            </div>
                                                            <div style="font-size:0.76rem;color:var(--ink-muted);">{h.name}</div>
                                                        </div>
                                                    </div>

                                                    <div class="dash-holding-values">
                                                        <div class="mono" style="font-weight:700;font-size:0.9rem;">
                                                            {if hidden { "••••".to_string() } else { format!("{} {}", fmt_qty(h.balance), sym_qty) }}
                                                        </div>
                                                        <div class="mono" style="font-size:0.77rem;color:var(--ink-muted);">
                                                            {if hidden { "••••".to_string() } else { fmt_usd(h.usd_value) }}
                                                        </div>
                                                    </div>

                                                    <button
                                                        class="mini-action-btn"
                                                        on:click=move |_| {
                                                            set_swap_from.set(sym_btn.clone());
                                                            set_active_action.set("swap".into());
                                                        }
                                                    >
                                                        "Swap"
                                                    </button>
                                                </div>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </div>
                        </section>

                        <section class="dash-panel">
                            <h2 class="display-font" style="font-size:1.15rem;margin-bottom:12px;">"Recent Activity"</h2>
                            {move || {
                                let acts = overview.get().activities;
                                if acts.is_empty() {
                                    return view! {
                                        <p style="font-size:0.88rem;color:var(--ink-muted);">
                                            "No transactions yet. Use Deposit, Swap, or Transfer on the right to start."
                                        </p>
                                    }.into_view();
                                }
                                acts.into_iter()
                                    .map(|act| {
                                        view! {
                                            <div class="activity-item">
                                                <div>
                                                    <div style="font-weight:700;">{act.kind}" · "<span style="color:var(--ink-secondary);font-weight:500;">{act.summary}</span></div>
                                                    <div class="mono" style="font-size:0.72rem;color:var(--ink-muted);">{act.id}</div>
                                                </div>
                                                <div style="text-align:right;">
                                                    <div class="mono" style="font-weight:700;color:var(--saifu-blue-dark);">{act.amount_display}</div>
                                                    <span class="status-pill">{act.status}</span>
                                                </div>
                                            </div>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </section>
                    </div>

                    // Right: Action Desk + Saifu Card
                    <div class="dash-column">
                        <section class="dash-panel">
                            <div class="action-tabs">
                                {[
                                    ("deposit", "Deposit"),
                                    ("swap", "Swap"),
                                    ("withdraw", "Send"),
                                    ("transfer", "Transfer"),
                                ]
                                .into_iter()
                                .map(|(id, lbl)| {
                                    let id_s = id.to_string();
                                    view! {
                                        <button
                                            class=move || if active_action.get() == id_s { "action-tab active" } else { "action-tab" }
                                            on:click=move |_| {
                                                set_feedback.set(None);
                                                set_active_action.set(id.to_string());
                                            }
                                        >
                                            {lbl}
                                        </button>
                                    }
                                })
                                .collect_view()}
                            </div>

                            {move || match active_action.get().as_str() {
                                "swap" => view! {
                                    <div>
                                        <div class="field-card">
                                            <div class="field-label-row">
                                                <span>"From (Spot)"</span>
                                                <span class="mono">{move || format!("Avail: {} {}", fmt_qty(spot_balance_for(swap_from.get())), swap_from.get())}</span>
                                            </div>
                                            <div class="field-input-row">
                                                <input
                                                    class="clean-input mono"
                                                    type="number"
                                                    step="any"
                                                    prop:value=swap_amount
                                                    on:input=move |ev| set_swap_amount.set(event_target_value(&ev))
                                                />
                                                <select
                                                    class="clean-select"
                                                    prop:value=swap_from
                                                    on:change=move |ev| set_swap_from.set(event_target_value(&ev))
                                                >
                                                    <option value="USDC">"USDC"</option>
                                                    <option value="BTC">"BTC"</option>
                                                    <option value="ETH">"ETH"</option>
                                                    <option value="SOL">"SOL"</option>
                                                    <option value="BNB">"BNB"</option>
                                                </select>
                                            </div>
                                        </div>

                                        <div class="preset-row">
                                            <button class="preset-chip" on:click=move |_| {
                                                let bal = spot_balance_for(swap_from.get());
                                                set_swap_amount.set(format!("{bal:.4}"));
                                            }>"Max"</button>
                                            <button class="preset-chip" style="margin-left:auto;" on:click=move |_| {
                                                let a = swap_from.get();
                                                let b = swap_to.get();
                                                set_swap_from.set(b);
                                                set_swap_to.set(a);
                                            }>"Flip"</button>
                                        </div>

                                        <div class="field-card">
                                            <div class="field-label-row">
                                                <span>"To (Spot)"</span>
                                                <span class="mono">{move || format!("Avail: {} {}", fmt_qty(spot_balance_for(swap_to.get())), swap_to.get())}</span>
                                            </div>
                                            <div class="field-input-row">
                                                <div class="clean-input mono" style="background:#ffffff;">{move || fmt_qty(swap_quote.get())}</div>
                                                <select
                                                    class="clean-select"
                                                    prop:value=swap_to
                                                    on:change=move |ev| set_swap_to.set(event_target_value(&ev))
                                                >
                                                    <option value="BTC">"BTC"</option>
                                                    <option value="ETH">"ETH"</option>
                                                    <option value="SOL">"SOL"</option>
                                                    <option value="USDC">"USDC"</option>
                                                    <option value="BNB">"BNB"</option>
                                                </select>
                                            </div>
                                        </div>

                                        <button class="btn-install" style="width:100%;" disabled=busy on:click=on_swap>
                                            {move || if busy.get() { "Swapping..." } else { "Swap Assets" }}
                                        </button>
                                    </div>
                                }.into_view(),

                                "withdraw" => view! {
                                    <div>
                                        <div class="field-card">
                                            <div class="field-label-row">
                                                <span>"Asset"</span>
                                                <span class="mono">{move || format!("Spot: {} {}", fmt_qty(spot_balance_for(wdr_symbol.get())), wdr_symbol.get())}</span>
                                            </div>
                                            <div class="field-input-row">
                                                <select
                                                    class="clean-select"
                                                    prop:value=wdr_symbol
                                                    on:change=move |ev| set_wdr_symbol.set(event_target_value(&ev))
                                                >
                                                    <option value="USDC">"USDC"</option>
                                                    <option value="BTC">"BTC"</option>
                                                    <option value="ETH">"ETH"</option>
                                                    <option value="SOL">"SOL"</option>
                                                </select>
                                                <input
                                                    class="clean-input mono"
                                                    type="number"
                                                    step="any"
                                                    prop:value=wdr_amount
                                                    on:input=move |ev| set_wdr_amount.set(event_target_value(&ev))
                                                />
                                            </div>
                                        </div>

                                        <div class="field-card">
                                            <div class="field-label-row"><span>"Recipient & Network"</span></div>
                                            <input
                                                class="clean-input mono"
                                                type="text"
                                                style="font-size:0.82rem;margin-bottom:8px;"
                                                prop:value=wdr_dest
                                                on:input=move |ev| set_wdr_dest.set(event_target_value(&ev))
                                            />
                                            <select
                                                class="clean-select"
                                                style="max-width:none;"
                                                prop:value=wdr_network
                                                on:change=move |ev| set_wdr_network.set(event_target_value(&ev))
                                            >
                                                <option value="Arbitrum One">"Arbitrum One"</option>
                                                <option value="Ethereum">"Ethereum"</option>
                                                <option value="Bitcoin">"Bitcoin"</option>
                                                <option value="Solana">"Solana"</option>
                                            </select>
                                        </div>

                                        <button class="btn-install" style="width:100%;" disabled=busy on:click=on_withdraw>
                                            {move || if busy.get() { "Sending..." } else { "Send with Passkey" }}
                                        </button>
                                    </div>
                                }.into_view(),

                                "transfer" => view! {
                                    <div>
                                        <div class="field-card">
                                            <div class="field-label-row"><span>"From / To Account"</span></div>
                                            <div class="field-input-row">
                                                <select
                                                    class="clean-select"
                                                    style="max-width:none;"
                                                    prop:value=trf_from
                                                    on:change=move |ev| set_trf_from.set(event_target_value(&ev))
                                                >
                                                    <option value="Spot">"Spot"</option>
                                                    <option value="Funding">"Funding"</option>
                                                    <option value="Earn">"Earn"</option>
                                                </select>
                                                <select
                                                    class="clean-select"
                                                    style="max-width:none;"
                                                    prop:value=trf_to
                                                    on:change=move |ev| set_trf_to.set(event_target_value(&ev))
                                                >
                                                    <option value="Funding">"Funding"</option>
                                                    <option value="Earn">"Earn"</option>
                                                    <option value="Spot">"Spot"</option>
                                                </select>
                                            </div>
                                        </div>

                                        <div class="field-card">
                                            <div class="field-label-row"><span>"Asset & Amount"</span></div>
                                            <div class="field-input-row">
                                                <select
                                                    class="clean-select"
                                                    prop:value=trf_symbol
                                                    on:change=move |ev| set_trf_symbol.set(event_target_value(&ev))
                                                >
                                                    <option value="USDC">"USDC"</option>
                                                    <option value="BTC">"BTC"</option>
                                                    <option value="ETH">"ETH"</option>
                                                    <option value="SOL">"SOL"</option>
                                                </select>
                                                <input
                                                    class="clean-input mono"
                                                    type="number"
                                                    step="any"
                                                    prop:value=trf_amount
                                                    on:input=move |ev| set_trf_amount.set(event_target_value(&ev))
                                                />
                                            </div>
                                        </div>

                                        <button class="btn-install" style="width:100%;" disabled=busy on:click=on_transfer>
                                            {move || if busy.get() { "Moving..." } else { "Confirm Transfer" }}
                                        </button>
                                    </div>
                                }.into_view(),

                                _ => view! {
                                    <div>
                                        <div class="field-card">
                                            <div class="field-label-row"><span>"Asset & Network"</span></div>
                                            <div class="field-input-row">
                                                <select
                                                    class="clean-select"
                                                    prop:value=dep_symbol
                                                    on:change=move |ev| set_dep_symbol.set(event_target_value(&ev))
                                                >
                                                    <option value="USDC">"USDC"</option>
                                                    <option value="BTC">"BTC"</option>
                                                    <option value="ETH">"ETH"</option>
                                                    <option value="SOL">"SOL"</option>
                                                    <option value="BNB">"BNB"</option>
                                                </select>
                                                <select
                                                    class="clean-select"
                                                    style="max-width:none;"
                                                    prop:value=dep_network
                                                    on:change=move |ev| set_dep_network.set(event_target_value(&ev))
                                                >
                                                    <option value="Arbitrum One">"Arbitrum One"</option>
                                                    <option value="Ethereum">"Ethereum"</option>
                                                    <option value="Bitcoin">"Bitcoin"</option>
                                                    <option value="Solana">"Solana"</option>
                                                </select>
                                            </div>
                                        </div>

                                        <div class="address-box">
                                            {move || view! { <RealQrCode data=deposit_addr.get() size=84 /> }}
                                            <div style="min-width:0;flex:1;">
                                                <div class="field-label-row" style="margin-bottom:4px;">"Deposit Address"</div>
                                                <div class="mono" style="font-size:0.75rem;word-break:break-all;font-weight:600;margin-bottom:8px;">
                                                    {move || deposit_addr.get()}
                                                </div>
                                                <button class="preset-chip" on:click=move |_| copy_to_clipboard(&deposit_addr.get())>
                                                    <IconCopy size=13 />
                                                    "Copy"
                                                </button>
                                            </div>
                                        </div>

                                        <div class="field-card">
                                            <div class="field-label-row"><span>"Deposit Amount"</span></div>
                                            <input
                                                class="clean-input mono"
                                                type="number"
                                                step="any"
                                                prop:value=dep_amount
                                                on:input=move |ev| set_dep_amount.set(event_target_value(&ev))
                                            />
                                        </div>

                                        <button class="btn-install" style="width:100%;" disabled=busy on:click=on_deposit>
                                            {move || if busy.get() { "Crediting..." } else { "Deposit to Spot" }}
                                        </button>
                                    </div>
                                }.into_view(),
                            }}

                            {move || feedback.get().map(|(ok, msg)| {
                                let cls = if ok { "feedback-banner feedback-ok" } else { "feedback-banner feedback-err" };
                                view! { <div class=cls>{msg}</div> }
                            })}
                        </section>

                        <section class="dash-panel dash-card-widget">
                            <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;">
                                <div>
                                    <span class="card-spotlight-tag">"SAIFU CARD"</span>
                                    <h3 class="display-font" style="font-size:1.1rem;margin-bottom:4px;">"Linked to Funding"</h3>
                                    <p style="font-size:0.84rem;color:var(--ink-secondary);">
                                        "Transfer assets to Funding to spend directly with your card."
                                    </p>
                                </div>
                                <img src="/assets/saifu-card.png" alt="Saifu Card" style="width:108px;height:auto;flex-shrink:0;" />
                            </div>
                        </section>
                    </div>
                </div>
            </main>
        </div>
    }
}
