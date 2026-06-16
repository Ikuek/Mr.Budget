//! Household & Members (the sidebar "Settings"). Shows the shared household,
//! its members, and — for the owner — the invite code (rotatable) + member removal.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::client;
use crate::components::sidebar::Sidebar;
use crate::models::Household;
use crate::state::use_app_state;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let state = use_app_state();
    let household = RwSignal::new(None::<Household>);

    let refresh = move || {
        spawn_local(async move {
            if let Ok(h) = client::get_household().await {
                household.set(Some(h));
            }
        });
    };
    refresh();

    let rotate = move |_| {
        spawn_local(async move {
            let _ = client::rotate_invite().await;
            if let Ok(h) = client::get_household().await {
                household.set(Some(h));
            }
        });
    };

    view! {
        <div style="display:flex; height:100vh; overflow:hidden; color:var(--text);">
            <Sidebar active="Settings"/>
            <div class="app-scroll" style="flex:1; min-width:0; overflow-y:auto; background:var(--surface);">
                <div style="max-width:680px; margin:0 auto; padding:26px;">
                    <h1 style="margin:0 0 4px; font-size:22px; font-weight:800; letter-spacing:-.02em;">
                        "Household & Members"
                    </h1>
                    <p style="margin:0 0 22px; font-size:13px; color:var(--text-2);">
                        "Everyone in your household shares one budget."
                    </p>

                    {move || match household.get() {
                        None => view! {
                            <div style="color:var(--text-3); font-size:13px;">"Loading…"</div>
                        }.into_any(),
                        Some(h) => {
                            let is_owner = state.auth.get().map(|u| u.is_owner()).unwrap_or(false);
                            let invite = h.invite_code.clone();
                            let members = h.members.clone();
                            view! {
                                <div style="font-size:12px; font-weight:700; text-transform:uppercase; letter-spacing:.05em; color:var(--text-3); margin-bottom:8px;">
                                    "Household"
                                </div>
                                <div style="font-size:16px; font-weight:750; margin-bottom:22px;">{h.name.clone()}</div>

                                // invite code (owner only)
                                {invite.map(|code| view! {
                                    <div style="background:var(--surface-2); border:1px solid var(--border); border-radius:12px; padding:16px; margin-bottom:22px;">
                                        <div style="font-size:12px; font-weight:700; text-transform:uppercase; letter-spacing:.05em; color:var(--text-3); margin-bottom:8px;">
                                            "Invite code"
                                        </div>
                                        <div style="font-size:12.5px; color:var(--text-2); margin-bottom:10px;">
                                            "Share this code with family. They register with it to join this budget."
                                        </div>
                                        <div style="display:flex; align-items:center; gap:10px;">
                                            <input readonly=true prop:value=code class="num"
                                                style="flex:1; height:38px; padding:0 12px; border:1px solid var(--border-2); border-radius:8px; background:var(--surface); color:var(--text); font-size:15px; font-weight:700; letter-spacing:.04em;"/>
                                            <button on:click=rotate
                                                style="height:38px; padding:0 14px; border:1px solid var(--border-2); border-radius:8px; cursor:pointer; background:var(--surface); color:var(--text); font-family:var(--font); font-size:12.5px; font-weight:600;">
                                                "Regenerate"
                                            </button>
                                        </div>
                                    </div>
                                })}

                                // members
                                <div style="font-size:12px; font-weight:700; text-transform:uppercase; letter-spacing:.05em; color:var(--text-3); margin-bottom:8px;">
                                    {format!("Members ({})", members.len())}
                                </div>
                                <div style="border:1px solid var(--border); border-radius:12px; overflow:hidden;">
                                    {members.into_iter().enumerate().map(|(i, m)| {
                                        let row_bg = if i % 2 == 1 { "var(--surface-2)" } else { "var(--surface)" };
                                        let label = m.display_name.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| m.email.clone());
                                        let is_member = m.role == "member";
                                        let mid = m.id.clone();
                                        let remove = move |_| {
                                            let mid = mid.clone();
                                            spawn_local(async move {
                                                let _ = client::remove_member(&mid).await;
                                                if let Ok(h) = client::get_household().await {
                                                    household.set(Some(h));
                                                }
                                            });
                                        };
                                        view! {
                                            <div style=format!("display:flex; align-items:center; gap:12px; padding:11px 14px; background:{}; border-top:1px solid var(--border);", row_bg)>
                                                <span style="width:32px; height:32px; border-radius:50%; flex:0 0 32px; background:var(--surface-3); border:1px solid var(--border); display:grid; place-items:center; font-size:12px; font-weight:700; color:var(--text-2);">
                                                    {label.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default()}
                                                </span>
                                                <div style="flex:1; min-width:0;">
                                                    <div style="font-size:13.5px; font-weight:600;">{label}</div>
                                                    <div style="font-size:11.5px; color:var(--text-3);">{m.email.clone()}</div>
                                                </div>
                                                <span style=format!("font-size:10.5px; font-weight:700; text-transform:uppercase; letter-spacing:.04em; padding:3px 8px; border-radius:20px; background:{}; color:{};", if m.role == "owner" { "var(--accent-soft)" } else { "var(--surface-3)" }, if m.role == "owner" { "var(--accent)" } else { "var(--text-2)" })>
                                                    {m.role.clone()}
                                                </span>
                                                {(is_owner && is_member).then(move || view! {
                                                    <button on:click=remove title="Remove member"
                                                        style="height:30px; padding:0 10px; border:1px solid var(--border-2); border-radius:7px; cursor:pointer; background:var(--surface); color:var(--neg); font-family:var(--font); font-size:12px; font-weight:600;">
                                                        "Remove"
                                                    </button>
                                                })}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>

                                {(!is_owner).then(|| view! {
                                    <p style="margin-top:14px; font-size:12px; color:var(--text-3);">
                                        "Only the household owner can invite or remove members."
                                    </p>
                                })}
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
