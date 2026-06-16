//! Login / Register screen (shown when logged out).
//! Register with an invite code -> join an existing family. Without a code ->
//! start a new family (you become the owner).

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::client;
use crate::components::icon::icon_svg;
use crate::state::{apply_auth, use_app_state};

#[component]
pub fn AuthScreen() -> impl IntoView {
    let state = use_app_state();
    let (is_register, set_is_register) = signal(false);
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (name, set_name) = signal(String::new());
    let (invite, set_invite) = signal(String::new());
    let (error, set_error) = signal(Option::<String>::None);
    let (busy, set_busy) = signal(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        set_error.set(None);
        let reg = is_register.get();
        let em = email.get().trim().to_string();
        let pw = password.get();
        let nm = name.get().trim().to_string();
        let inv = invite.get().trim().to_string();
        if em.is_empty() || pw.is_empty() {
            set_error.set(Some("Email and password are required.".into()));
            return;
        }
        set_busy.set(true);
        spawn_local(async move {
            let result = if reg {
                client::register(
                    &em,
                    &pw,
                    (!nm.is_empty()).then_some(nm.as_str()),
                    (!inv.is_empty()).then_some(inv.as_str()),
                )
                .await
            } else {
                client::login(&em, &pw).await
            };
            match result {
                Ok(resp) => apply_auth(state, resp),
                Err(e) => {
                    set_error.set(Some(e));
                    set_busy.set(false);
                }
            }
        });
    };

    let field = "width:100%; height:38px; padding:0 11px; border:1px solid var(--border-2); border-radius:8px; background:var(--surface); color:var(--text); font-family:var(--font); font-size:13.5px;";
    let label = "display:block; font-size:11px; font-weight:650; text-transform:uppercase; letter-spacing:.04em; color:var(--text-3); margin:0 0 5px;";

    view! {
        <div style="min-height:100vh; display:grid; place-items:center; padding:24px;">
            <div style="width:360px; background:var(--surface); border:1px solid var(--border); border-radius:16px; box-shadow:var(--shadow-win); padding:26px;">
                <div style="display:flex; align-items:center; gap:9px; margin-bottom:20px;">
                    <span style="width:30px; height:30px; border-radius:8px; background:var(--accent); color:var(--accent-fg); display:grid; place-items:center;"
                        inner_html=icon_svg("logo", 19.0, 1.9)></span>
                    <span style="font-size:18px; font-weight:800; letter-spacing:-.02em;">"Mr. Budget"</span>
                </div>

                <div style="font-size:14px; font-weight:700; color:var(--text); margin-bottom:14px;">
                    {move || if is_register.get() { "Create your account" } else { "Welcome back" }}
                </div>

                <form on:submit=on_submit style="display:flex; flex-direction:column; gap:13px;">
                    {move || is_register.get().then(|| view! {
                        <div>
                            <label style=label>"Name"</label>
                            <input type="text" placeholder="Your name" style=field
                                prop:value=name on:input=move |ev| set_name.set(event_target_value(&ev))/>
                        </div>
                    })}
                    <div>
                        <label style=label>"Email"</label>
                        <input type="email" placeholder="you@example.com" style=field
                            prop:value=email on:input=move |ev| set_email.set(event_target_value(&ev))/>
                    </div>
                    <div>
                        <label style=label>"Password"</label>
                        <input type="password" placeholder="••••••••" style=field
                            prop:value=password on:input=move |ev| set_password.set(event_target_value(&ev))/>
                    </div>
                    {move || is_register.get().then(|| view! {
                        <div>
                            <label style=label>"Invite code (optional)"</label>
                            <input type="text" placeholder="Leave blank to start a new family" style=field
                                prop:value=invite on:input=move |ev| set_invite.set(event_target_value(&ev))/>
                        </div>
                    })}

                    {move || error.get().map(|e| view! {
                        <div style="font-size:12.5px; color:var(--neg);">{e}</div>
                    })}

                    <button type="submit" disabled=move || busy.get()
                        style="height:40px; margin-top:4px; border:none; border-radius:9px; cursor:pointer; background:var(--accent); color:var(--accent-fg); font-weight:700; font-size:14px; font-family:var(--font);">
                        {move || if busy.get() { "Please wait…" } else if is_register.get() { "Create account" } else { "Log in" }}
                    </button>
                </form>

                <div style="margin-top:16px; text-align:center; font-size:12.5px; color:var(--text-2);">
                    {move || if is_register.get() { "Already have an account? " } else { "New here? " }}
                    <button on:click=move |_| { set_is_register.update(|v| *v = !*v); set_error.set(None); }
                        style="background:none; border:none; cursor:pointer; color:var(--accent); font-weight:650; font-family:var(--font); font-size:12.5px;">
                        {move || if is_register.get() { "Log in" } else { "Create one" }}
                    </button>
                </div>
            </div>
        </div>
    }
}
