use leptos::*;

#[component]
pub fn IconInstall(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M12 3v12" />
            <path d="m7 11 5 5 5-5" />
            <path d="M5 20h14" />
        </svg>
    }
}

#[component]
pub fn IconArrowRight(#[prop(default = 17)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M5 12h14" />
            <path d="m13 6 6 6-6 6" />
        </svg>
    }
}

#[component]
pub fn IconArrowDownLeft(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M17 7 7 17" />
            <path d="M16 17H7V8" />
        </svg>
    }
}

#[component]
pub fn IconArrowUpRight(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M7 17 17 7" />
            <path d="M8 7h9v9" />
        </svg>
    }
}

#[component]
pub fn IconSwap(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m17 3 4 4-4 4" />
            <path d="M3 7h18" />
            <path d="m7 21-4-4 4-4" />
            <path d="M21 17H3" />
        </svg>
    }
}

#[component]
pub fn IconTransfer(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M4 9h14l-3.5-3.5" />
            <path d="M20 15H6l3.5 3.5" />
        </svg>
    }
}

#[component]
pub fn IconEye(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M2 12s3.8-6.5 10-6.5S22 12 22 12s-3.8 6.5-10 6.5S2 12 2 12Z" />
            <circle cx="12" cy="12" r="2.8" />
        </svg>
    }
}

#[component]
pub fn IconCopy(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="9" y="9" width="11" height="11" rx="2" />
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
        </svg>
    }
}

#[component]
pub fn IconClose(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M18 6 6 18M6 6l12 12" />
        </svg>
    }
}

#[component]
pub fn IconMenu(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M4 7h16M4 12h16M4 17h16" />
        </svg>
    }
}

#[component]
pub fn IconCheck(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="m5 12.5 4.5 4.5L19 7.5" />
        </svg>
    }
}

#[component]
pub fn IconPasskey(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="8.5" cy="11.5" r="4" />
            <path d="M12.5 11.5H21v3M17.5 11.5v2.5" />
        </svg>
    }
}

#[component]
pub fn IconLock(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="4" y="11" width="16" height="10" rx="2.5" />
            <path d="M8 11V7.5a4 4 0 0 1 8 0V11" />
        </svg>
    }
}

#[component]
pub fn PlatformIcon(id: String, #[prop(default = 18)] size: u32) -> impl IntoView {
    if id == "ios" {
        view! {
            <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="6.5" y="2.5" width="11" height="19" rx="2.6" />
                <path d="M10.5 5.2h3" />
                <path d="M10 18.5h4" />
            </svg>
        }
        .into_view()
    } else {
        view! {
            <svg width=size height=size viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M5 10.5a7 7 0 0 1 14 0v6.5a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6.5Z" />
                <path d="m8 4.5 1.4 2.2M16 4.5l-1.4 2.2" />
                <circle cx="9.5" cy="9.5" r="0.8" fill="currentColor" />
                <circle cx="14.5" cy="9.5" r="0.8" fill="currentColor" />
            </svg>
        }
        .into_view()
    }
}

#[component]
pub fn TokenEmblem(symbol: String, #[prop(default = 34)] size: u32) -> impl IntoView {
    match symbol.as_str() {
        "BTC" => view! {
            <svg width=size height=size viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="15" fill="#FEF3C7" stroke="#F59E0B" stroke-width="1.5" />
                <path d="M13 10v12M17 10v12M11 12h6.5a2.5 2.5 0 0 1 0 5H11h7a2.5 2.5 0 0 1 0 5H11" stroke="#B45309" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        }.into_view(),
        "ETH" => view! {
            <svg width=size height=size viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="15" fill="#EFF6FF" stroke="#2563EB" stroke-width="1.5" />
                <path d="m16 7-5.5 9L16 19.2 21.5 16 16 7Z" stroke="#1E3A8A" stroke-width="1.7" stroke-linejoin="round" />
                <path d="m10.5 18.2 5.5 6.8 5.5-6.8-5.5 3.1-5.5-3.1Z" stroke="#1E3A8A" stroke-width="1.7" stroke-linejoin="round" />
            </svg>
        }.into_view(),
        "SOL" => view! {
            <svg width=size height=size viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="15" fill="#ECFDF5" stroke="#10B981" stroke-width="1.5" />
                <path d="M10 11.5h10.5l1.5-1.8H11.5L10 11.5ZM10 16h12M11.5 22.3H22l-1.5-1.8H10l1.5 1.8Z" stroke="#047857" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
        }.into_view(),
        "BNB" => view! {
            <svg width=size height=size viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="15" fill="#FFFBEB" stroke="#F59E0B" stroke-width="1.5" />
                <path d="m16 9 4.5 4.5L16 18l-4.5-4.5L16 9ZM10 16l2 2-2 2-2-2 2-2Zm12 0 2 2-2 2-2-2 2-2Zm-6 4 2.5 2.5L16 25l-2.5-2.5L16 20Z" stroke="#B45309" stroke-width="1.5" stroke-linejoin="round" />
            </svg>
        }.into_view(),
        _ => view! {
            <svg width=size height=size viewBox="0 0 32 32" fill="none" aria-hidden="true">
                <circle cx="16" cy="16" r="15" fill="#DBEAFE" stroke="#1D4ED8" stroke-width="1.5" />
                <path d="M16 9v14M19.2 12.2c0-1.3-1.4-2.2-3.2-2.2s-3.2.9-3.2 2.2c0 1.4 1.3 2 3.2 2.4 1.9.4 3.2 1 3.2 2.4 0 1.3-1.4 2.2-3.2 2.2s-3.2-.9-3.2-2.2" stroke="#1E3A8A" stroke-width="1.7" stroke-linecap="round" />
            </svg>
        }.into_view(),
    }
}
