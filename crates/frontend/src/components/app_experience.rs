use crate::api::{login_user, passkey_sign_in, register_user};
use crate::components::icons::{IconArrowRight, IconCheck, IconClose, IconLock, IconPasskey};
use leptos::*;
use saifu_shared::{AuthRequest, AuthSession, RegisterRequest};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FlowStage {
    IntroSplash,
    Onboarding,
    Auth,
    Authenticated,
}

#[derive(Clone, Copy)]
struct OnboardingSlide {
    tag: &'static str,
    title: &'static str,
    body: &'static str,
    image: &'static str,
}

const SLIDES: [OnboardingSlide; 4] = [
    OnboardingSlide {
        tag: "ACCOUNTS",
        title: "Spot, Funding & Earn in one vault",
        body: "Keep trading balances, everyday card spending, and yield vaults cleanly organized inside your custodial account.",
        image: "/assets/icon-3d-wallet.png",
    },
    OnboardingSlide {
        tag: "CONVERSION",
        title: "Instant asset swaps",
        body: "Convert supported crypto assets inside your account with immediate settlement and clear previews.",
        image: "/assets/icon-3d-swap.png",
    },
    OnboardingSlide {
        tag: "SAIFU CARD",
        title: "Spend straight from Funding",
        body: "Use the contactless Saifu Card anywhere with instant Funding balance top-ups and in-app controls.",
        image: "/assets/saifu-card.png",
    },
    OnboardingSlide {
        tag: "SECURITY",
        title: "Passkey & biometric approval",
        body: "Protect sign-ins and withdrawals with Face ID, Touch ID, Android biometrics, and address allowlists.",
        image: "/assets/saifu-bot.png",
    },
];

#[component]
pub fn AppExperience(on_exit: Callback<()>) -> impl IntoView {
    let (stage, set_stage) = create_signal(FlowStage::IntroSplash);
    let (slide_idx, set_slide_idx) = create_signal(0usize);

    let (auth_mode, set_auth_mode) = create_signal("login".to_string());
    let (full_name, set_full_name) = create_signal(String::new());
    let (identifier, set_identifier) = create_signal("demo@saifu.app".to_string());
    let (password, set_password) = create_signal("saifu-password".to_string());
    let (busy, set_busy) = create_signal(false);
    let (auth_error, set_auth_error) = create_signal::<Option<String>>(None);
    let (session, set_session) = create_signal::<Option<AuthSession>>(None);

    let on_submit_auth = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get() {
            return;
        }
        set_busy.set(true);
        set_auth_error.set(None);

        let mode = auth_mode.get();
        let name = full_name.get();
        let ident = identifier.get();
        let pass = password.get();

        spawn_local(async move {
            let res = if mode == "register" {
                register_user(&RegisterRequest {
                    full_name: name,
                    identifier: ident,
                    password: pass,
                })
                .await
            } else {
                login_user(&AuthRequest {
                    identifier: ident,
                    password: pass,
                })
                .await
            };

            match res {
                Ok(s) => {
                    set_session.set(Some(s));
                    set_stage.set(FlowStage::Authenticated);
                }
                Err(e) => set_auth_error.set(Some(e)),
            }
            set_busy.set(false);
        });
    };

    let on_passkey = move |_| {
        if busy.get() {
            return;
        }
        set_busy.set(true);
        set_auth_error.set(None);
        spawn_local(async move {
            match passkey_sign_in().await {
                Ok(s) => {
                    set_session.set(Some(s));
                    set_stage.set(FlowStage::Authenticated);
                }
                Err(e) => set_auth_error.set(Some(e)),
            }
            set_busy.set(false);
        });
    };

    view! {
        {move || {
            if stage.get() == FlowStage::IntroSplash {
                return view! {
                    <div class="splash-launch-screen">
                        <video
                            class="splash-bg-video"
                            src="/assets/saifu-intro.mp4"
                            autoplay=true
                            muted=true
                            playsinline=true
                            on:ended=move |_| {
                                set_slide_idx.set(0);
                                set_stage.set(FlowStage::Onboarding);
                            }
                        />
                        <div class="splash-overlay-controls">
                            <button
                                class="splash-skip-btn"
                                on:click=move |_| {
                                    set_slide_idx.set(0);
                                    set_stage.set(FlowStage::Onboarding);
                                }
                            >
                                "Continue"
                                <IconArrowRight size=15 />
                            </button>
                        </div>
                    </div>
                }.into_view();
            }

            view! {
                <div class="app-flow-shell">
                    <header class="app-flow-topbar">
                        <img src="/assets/saifu-logo.png" alt="Saifu" style="height:28px;" />
                        <button
                            class="mini-action-btn"
                            style="display:inline-flex;align-items:center;gap:6px;"
                            on:click=move |_| on_exit.call(())
                        >
                            <IconClose size=14 />
                            "Back to Site"
                        </button>
                    </header>

                    <main class="app-flow-main">
                        {move || match stage.get() {
                            FlowStage::IntroSplash => ().into_view(),

                            FlowStage::Onboarding => {
                                let idx = slide_idx.get();
                                let slide = SLIDES[idx];
                                let is_last = idx + 1 >= SLIDES.len();
                                view! {
                                    <section class="app-stage-card onboarding-card">
                                        <div class="onboarding-media">
                                            <img src=slide.image alt=slide.title />
                                        </div>

                                        <span class="card-spotlight-tag">{slide.tag}</span>
                                        <h1 class="display-font onboarding-title">{slide.title}</h1>
                                        <p class="onboarding-body">{slide.body}</p>

                                        <div class="onboarding-dots">
                                            {(0..SLIDES.len())
                                                .map(|i| {
                                                    view! {
                                                        <button
                                                            aria-label=format!("Slide {}", i + 1)
                                                            class=move || if slide_idx.get() == i { "onboard-dot active" } else { "onboard-dot" }
                                                            on:click=move |_| set_slide_idx.set(i)
                                                        ></button>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>

                                        <div class="onboarding-actions">
                                            {if idx > 0 {
                                                view! {
                                                    <button
                                                        class="btn-secondary"
                                                        on:click=move |_| set_slide_idx.update(|v| *v = v.saturating_sub(1))
                                                    >
                                                        "Back"
                                                    </button>
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <button
                                                        class="btn-secondary"
                                                        on:click=move |_| set_stage.set(FlowStage::Auth)
                                                    >
                                                        "Skip"
                                                    </button>
                                                }.into_view()
                                            }}

                                            <button
                                                class="btn-install"
                                                on:click=move |_| {
                                                    if is_last {
                                                        set_stage.set(FlowStage::Auth);
                                                    } else {
                                                        set_slide_idx.update(|v| *v += 1);
                                                    }
                                                }
                                            >
                                                {if is_last { "Continue to Sign In" } else { "Next" }}
                                                <IconArrowRight size=16 />
                                            </button>
                                        </div>
                                    </section>
                                }.into_view()
                            }

                            FlowStage::Auth => view! {
                                <section class="app-stage-card auth-card">
                                    <div class="auth-header">
                                        <img src="/assets/icon-3d-shield.png" alt="" class="auth-shield-icon" />
                                        <h1 class="display-font auth-title">
                                            {move || if auth_mode.get() == "register" { "Create your Saifu account" } else { "Sign in to Saifu" }}
                                        </h1>
                                        <p class="auth-subtitle">
                                            "Access your custodial Spot, Funding, and Earn wallet."
                                        </p>
                                    </div>

                                    <div class="bucket-tabs auth-tabs">
                                        <button
                                            type="button"
                                            class=move || if auth_mode.get() == "login" { "tab-btn active" } else { "tab-btn" }
                                            on:click=move |_| {
                                                set_auth_error.set(None);
                                                set_auth_mode.set("login".into());
                                            }
                                        >
                                            "Sign In"
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if auth_mode.get() == "register" { "tab-btn active" } else { "tab-btn" }
                                            on:click=move |_| {
                                                set_auth_error.set(None);
                                                set_auth_mode.set("register".into());
                                            }
                                        >
                                            "Create Account"
                                        </button>
                                    </div>

                                    <form class="auth-form" on:submit=on_submit_auth>
                                        {move || if auth_mode.get() == "register" {
                                            view! {
                                                <label class="auth-field">
                                                    <span>"Full Name"</span>
                                                    <input
                                                        class="auth-input"
                                                        type="text"
                                                        placeholder="Alex Dubem"
                                                        prop:value=full_name
                                                        on:input=move |ev| set_full_name.set(event_target_value(&ev))
                                                    />
                                                </label>
                                            }.into_view()
                                        } else {
                                            ().into_view()
                                        }}

                                        <label class="auth-field">
                                            <span>"Email or Phone"</span>
                                            <input
                                                class="auth-input"
                                                type="text"
                                                placeholder="you@example.com"
                                                prop:value=identifier
                                                on:input=move |ev| set_identifier.set(event_target_value(&ev))
                                            />
                                        </label>

                                        <label class="auth-field">
                                            <span>"Password"</span>
                                            <input
                                                class="auth-input"
                                                type="password"
                                                placeholder="Minimum 8 characters"
                                                prop:value=password
                                                on:input=move |ev| set_password.set(event_target_value(&ev))
                                            />
                                        </label>

                                        {move || auth_error.get().map(|err| view! {
                                            <div class="auth-error">{err}</div>
                                        })}

                                        <button
                                            class="btn-install"
                                            style="width:100%;min-height:48px;"
                                            type="submit"
                                            disabled=busy
                                        >
                                            <IconLock size=16 />
                                            {move || {
                                                if busy.get() {
                                                    "Verifying..."
                                                } else if auth_mode.get() == "register" {
                                                    "Create Account"
                                                } else {
                                                    "Sign In"
                                                }
                                            }}
                                        </button>
                                    </form>

                                    <div class="auth-divider"><span>"or"</span></div>

                                    <button
                                        type="button"
                                        class="btn-secondary"
                                        style="width:100%;"
                                        disabled=busy
                                        on:click=on_passkey
                                    >
                                        <IconPasskey size=18 />
                                        "Continue with Passkey / Biometrics"
                                    </button>
                                </section>
                            }.into_view(),

                            FlowStage::Authenticated => {
                                let s = session.get();
                                view! {
                                    <section class="app-stage-card auth-card" style="text-align:center;">
                                        <div class="auth-success-badge">
                                            <IconCheck size=22 />
                                        </div>
                                        <h1 class="display-font auth-title">"You're signed in"</h1>
                                        <p class="auth-subtitle" style="margin-bottom:20px;">
                                            {s.as_ref().map(|u| format!("Welcome, {} ({})", u.display_name, u.account_id)).unwrap_or_default()}
                                        </p>

                                        <div class="auth-session-box">
                                            <div class="auth-session-row">
                                                <span>"Identifier"</span>
                                                <strong class="mono">{s.as_ref().map(|u| u.identifier.clone()).unwrap_or_default()}</strong>
                                            </div>
                                            <div class="auth-session-row">
                                                <span>"Verification"</span>
                                                <strong>{s.as_ref().map(|u| u.auth_method.clone()).unwrap_or_default()}</strong>
                                            </div>
                                            <div class="auth-session-row">
                                                <span>"Passkey Status"</span>
                                                <strong style="color:#059669;">"Active"</strong>
                                            </div>
                                        </div>

                                        <div class="onboarding-actions">
                                            <button
                                                class="btn-secondary"
                                                on:click=move |_| {
                                                    set_session.set(None);
                                                    set_stage.set(FlowStage::Auth);
                                                }
                                            >
                                                "Sign Out"
                                            </button>
                                            <button
                                                class="btn-install"
                                                on:click=move |_| on_exit.call(())
                                            >
                                                "Back to Landing Page"
                                            </button>
                                        </div>
                                    </section>
                                }.into_view()
                            }
                        }}
                    </main>
                </div>
            }.into_view()
        }}
    }
}
