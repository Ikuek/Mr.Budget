//! Persistent sidebar (atoms). Scan Receipt navigates to the receipt-splitting flow (/receipt).
//! Settings opens the household & members page. The user chip shows the current
//! user and a logout button.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::icon::icon_svg;
use crate::state::{logout, use_app_state};

#[component]
pub fn Sidebar(#[prop(default = "Budget")] active: &'static str) -> impl IntoView {
    let state = use_app_state();
    let navigate = use_navigate();
    let nav_to_receipt = {
        let navigate = navigate.clone();
        move |_| navigate("/receipt", Default::default())
    };
    let nav_to_settings = {
        let navigate = navigate.clone();
        move |_| navigate("/settings", Default::default())
    };

    // (label, icon, href)
    let nav_items: Vec<(&str, &str, &str)> = vec![
        ("Budget", "budget", "/"),
        ("Accounts", "accounts", "/"),
        ("Receipts", "receipts", "/receipt"),
        ("Reports", "reports", "/"),
    ];

    let settings_on = active == "Settings";
    let settings_style = format!(
        "display:flex; align-items:center; gap:10px; height:34px; padding:0 10px; border-radius:8px; font-size:13px; cursor:pointer; font-weight:{}; color:{}; background:{};",
        if settings_on { 650 } else { 500 },
        if settings_on { "var(--accent)" } else { "var(--text-3)" },
        if settings_on { "var(--accent-soft)" } else { "transparent" },
    );

    view! {
        <div style="width:220px; flex:0 0 220px; background:var(--surface-2); border-right:1px solid var(--border); display:flex; flex-direction:column; padding:16px 12px;">
            <div style="display:flex; align-items:center; gap:9px; padding:2px 8px 16px;">
                <span style="width:26px; height:26px; border-radius:7px; background:var(--accent); color:var(--accent-fg); display:grid; place-items:center; flex:0 0 26px;"
                    inner_html=icon_svg("logo", 17.0, 1.9)></span>
                <span style="font-size:14.5px; font-weight:700; letter-spacing:-.01em;">"Mr. Budget"</span>
            </div>

            <button class="scan-btn" on:click=nav_to_receipt
                style="display:flex; align-items:center; justify-content:center; gap:8px; height:38px; margin:0 0 16px; border:none; border-radius:9px; cursor:pointer; background:var(--accent); color:var(--accent-fg); font-weight:650; font-size:13.5px; font-family:var(--font); box-shadow:0 1px 2px rgba(0,0,0,.12);">
                <span style="display:flex;" inner_html=icon_svg("scan", 17.0, 1.9)></span>
                "Scan Receipt"
            </button>

            <nav style="display:flex; flex-direction:column; gap:2px;">
                {nav_items.into_iter().map(|(name, icon, href)| {
                    let on = name == active;
                    let navigate = navigate.clone();
                    let href_s = href.to_string();
                    let style = format!(
                        "display:flex; align-items:center; gap:10px; height:36px; padding:0 10px; border-radius:8px; font-size:13.5px; font-weight:{}; cursor:pointer; color:{}; background:{};",
                        if on { 650 } else { 500 },
                        if on { "var(--accent)" } else { "var(--text-2)" },
                        if on { "var(--accent-soft)" } else { "transparent" },
                    );
                    view! {
                        <div class="nav-item" style=style on:click=move |_| navigate(&href_s, Default::default())>
                            <span style="display:flex;" inner_html=icon_svg(icon, 18.0, 1.7)></span>
                            {name.to_string()}
                        </div>
                    }
                }).collect_view()}
            </nav>

            <div style="margin-top:auto; display:flex; flex-direction:column; gap:2px;">
                <div style="height:1px; background:var(--border); margin:10px 8px 12px;"></div>
                <div class="nav-item" style=settings_style on:click=nav_to_settings>
                    <span style="display:flex;" inner_html=icon_svg("settings", 17.0, 1.7)></span>
                    "Settings"
                </div>
                {move || state.auth.get().map(|user| {
                    let initial = user.label().chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
                    view! {
                        <div style="display:flex; align-items:center; gap:9px; padding:6px 10px; margin-top:4px;">
                            <span style="width:28px; height:28px; border-radius:50%; flex:0 0 28px; background:var(--surface-3); border:1px solid var(--border); display:grid; place-items:center; font-size:12px; font-weight:700; color:var(--text-2);">
                                {initial}
                            </span>
                            <div style="flex:1; min-width:0; line-height:1.25;">
                                <div style="font-size:12.5px; font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">{user.label()}</div>
                                <div style="font-size:11px; color:var(--text-3); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">{user.household_name.clone()}</div>
                            </div>
                            <button class="icon-btn" title="Log out" on:click=move |_| logout(state)
                                style="width:28px; height:28px; flex:0 0 28px; border:1px solid var(--border); border-radius:7px; background:var(--surface); color:var(--text-2); display:grid; place-items:center; cursor:pointer;"
                                inner_html=icon_svg("logout", 15.0, 1.7)></button>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}
