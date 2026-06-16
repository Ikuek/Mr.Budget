//! Root component. Theme + auth gate + routing (leptos_router).
//! Logged out -> AuthScreen; logged in -> the app routes.

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::pages::auth::AuthScreen;
use crate::pages::budget::BudgetPage;
use crate::pages::receipt::ReceiptPage;
use crate::pages::settings::SettingsPage;
use crate::state::{provide_app_state, use_app_state};

#[component]
pub fn App() -> impl IntoView {
    provide_app_state();
    let state = use_app_state();
    let root_class = move || format!("theme-{}", state.theme.get().slug());

    view! {
        <div class=root_class style="min-height:100vh; background:var(--bg); color:var(--text); font-family:var(--font);">
            {move || {
                if !state.ready.get() {
                    view! {
                        <div style="height:100vh; display:grid; place-items:center; color:var(--text-3);">"Loading…"</div>
                    }.into_any()
                } else if state.auth.get().is_some() {
                    view! {
                        <Router>
                            <Routes fallback=|| view! { <p style="padding:40px; color:var(--text-3);">"Page not found"</p> }>
                                <Route path=path!("/") view=BudgetPage/>
                                <Route path=path!("/receipt") view=ReceiptPage/>
                                <Route path=path!("/settings") view=SettingsPage/>
                            </Routes>
                        </Router>
                    }.into_any()
                } else {
                    view! { <AuthScreen/> }.into_any()
                }
            }}
        </div>
    }
}
