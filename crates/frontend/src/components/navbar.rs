use crate::components::icons::{IconClose, IconInstall, IconMenu};
use leptos::*;

#[component]
pub fn Navbar(on_open_install: Callback<Option<String>>) -> impl IntoView {
    let (menu_open, set_menu_open) = create_signal(false);

    view! {
        <header class="navbar-wrap">
            <div class="container">
                <nav class="navbar">
                    <a class="brand-link" href="#top" aria-label="SAIFU Home">
                        <img class="brand-logo-img" src="/assets/saifu-logo.png" alt="Saifu Logo" />
                    </a>

                    <div class="nav-links">
                        <a href="#features">"Accounts"</a>
                        <a href="#security">"Security"</a>
                        <a href="#install">"Download"</a>
                    </div>

                    <div class="nav-actions">
                        <button
                            class="btn-install"
                            on:click=move |_| {
                                set_menu_open.set(false);
                                on_open_install.call(None);
                            }
                        >
                            <IconInstall size=17 />
                            "Install"
                        </button>
                        <button
                            class="mobile-menu-btn"
                            aria-label="Toggle navigation"
                            on:click=move |_| set_menu_open.update(|v| *v = !*v)
                        >
                            {move || if menu_open.get() {
                                view! { <IconClose size=20 /> }.into_view()
                            } else {
                                view! { <IconMenu size=20 /> }.into_view()
                            }}
                        </button>
                    </div>
                </nav>

                {move || {
                    if !menu_open.get() {
                        return ().into_view();
                    }
                    view! {
                        <div class="mobile-nav-drawer">
                            <a href="#features" on:click=move |_| set_menu_open.set(false)>"Accounts"</a>
                            <a href="#security" on:click=move |_| set_menu_open.set(false)>"Security"</a>
                            <a href="#install" on:click=move |_| set_menu_open.set(false)>"Download"</a>
                        </div>
                    }.into_view()
                }}
            </div>
        </header>
    }
}
