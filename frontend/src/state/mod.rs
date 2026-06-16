//! Reactive global state (via context): the authenticated user, the shared
//! budget, and the theme. The auth token lives in `localStorage`.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::client;
use crate::models::{AuthResponse, Budget, Theme, User};

const THEME_KEY: &str = "anab_theme";
const TOKEN_KEY: &str = "anab_token";

#[derive(Clone, Copy)]
pub struct AppState {
    /// The household's shared budget (`None` while loading / logged out).
    pub budget: RwSignal<Option<Budget>>,
    pub theme: RwSignal<Theme>,
    /// Current user; `None` means logged out.
    pub auth: RwSignal<Option<User>>,
    /// `true` once the initial token check has completed (avoids a login flash).
    pub ready: RwSignal<bool>,
}

pub fn provide_app_state() {
    let state = AppState {
        budget: RwSignal::new(None::<Budget>),
        theme: RwSignal::new(load_theme()),
        auth: RwSignal::new(None::<User>),
        ready: RwSignal::new(false),
    };

    Effect::new(move |_| save_theme(state.theme.get()));

    provide_context(state);

    // Validate a stored token on startup.
    spawn_local(async move {
        if auth_token().is_some() {
            match client::me().await {
                Ok(user) => {
                    state.auth.set(Some(user));
                    reload_budget(state);
                }
                Err(_) => set_token(None), // invalid / expired
            }
        }
        state.ready.set(true);
    });
}

pub fn use_app_state() -> AppState {
    use_context::<AppState>().expect("AppState must be provided via provide_app_state()")
}

/// Apply a successful login/register: store the token, set the user, load the budget.
pub fn apply_auth(state: AppState, resp: AuthResponse) {
    set_token(Some(&resp.token));
    state.auth.set(Some(resp.user));
    reload_budget(state);
}

/// Clear the session locally (and best-effort on the server).
pub fn logout(state: AppState) {
    spawn_local(async move {
        let _ = client::logout().await;
    });
    set_token(None);
    state.auth.set(None);
    state.budget.set(None);
}

/// Fetch the household budget. On 401 (token revoked, e.g. removed from the
/// household) the user is logged out so the login screen shows.
pub fn reload_budget(state: AppState) {
    spawn_local(async move {
        match client::get_budget().await {
            Ok(b) => state.budget.set(Some(b)),
            Err(err) if err == client::UNAUTHORIZED => {
                set_token(None);
                state.auth.set(None);
                state.budget.set(None);
            }
            Err(err) => leptos::logging::error!("Failed to load budget: {err}"),
        }
    });
}

// ---- token (localStorage) ----
pub fn auth_token() -> Option<String> {
    local_storage().and_then(|s| s.get_item(TOKEN_KEY).ok().flatten())
}

fn set_token(token: Option<&str>) {
    if let Some(storage) = local_storage() {
        match token {
            Some(t) => {
                let _ = storage.set_item(TOKEN_KEY, t);
            }
            None => {
                let _ = storage.remove_item(TOKEN_KEY);
            }
        }
    }
}

// ---- theme (localStorage) ----
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn load_theme() -> Theme {
    match local_storage().and_then(|s| s.get_item(THEME_KEY).ok().flatten()) {
        Some(v) if v == "dark" => Theme::Dark,
        _ => Theme::Light,
    }
}

fn save_theme(theme: Theme) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(THEME_KEY, theme.slug());
    }
}
