//! Budget home screen. Sidebar + header (month/Spent/To Budget/theme toggle) + switchable views
//! (Magnitude bars / Spending map / Envelope rings / Register=FE-01 / Reports=FE-05).

use leptos::prelude::*;

use crate::components::budget_table::budget_table;
use crate::components::icon::icon_svg;
use crate::components::reports::reports;
use crate::components::sidebar::Sidebar;
use crate::models::Theme;
use crate::services::budget_calc::{
    fmt, impact, max_budget, pct_of_budget, total_budget, total_spent,
};
use crate::state::use_app_state;
use crate::views::envelope_rings::envelope_rings;
use crate::views::magnitude_bars::magnitude_bars;
use crate::views::spending_map::spending_map;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewKind {
    Bars,
    Map,
    Rings,
    Register,
    Reports,
}

#[component]
pub fn BudgetPage() -> impl IntoView {
    let view = RwSignal::new(ViewKind::Bars);
    let state = use_app_state();

    view! {
        <div style="display:flex; height:100vh; overflow:hidden; color:var(--text);">
            <Sidebar active="Budget"/>
            <div style="flex:1; min-width:0; display:flex; flex-direction:column; background:var(--surface);">
                {move || match state.budget.get() {
                    None => view! {
                        <div style="flex:1; display:grid; place-items:center; color:var(--text-3); font-size:13px;">
                            "Loading…"
                        </div>
                    }.into_any(),
                    Some(budget) => {
                        let groups = impact(&budget);
                        let mb = max_budget(&budget);
                        let ts = total_spent(&budget);
                        let tb = total_budget(&budget);
                        let pct = pct_of_budget(&budget);
                        let month = budget.month.clone();
                        view! {
                            <Header month=month total_spent=ts total_budget=tb pct=pct view=view/>
                            <div class="app-scroll" style="flex:1; min-height:0; overflow-y:auto;">
                                {move || {
                                    let g = groups.clone();
                                    match view.get() {
                                        ViewKind::Bars => magnitude_bars(g, mb).into_any(),
                                        ViewKind::Map => spending_map(g, ts).into_any(),
                                        ViewKind::Rings => envelope_rings(g, mb).into_any(),
                                        ViewKind::Register => budget_table(g).into_any(),
                                        ViewKind::Reports => reports(g).into_any(),
                                    }
                                }}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn Header(
    month: String,
    total_spent: f64,
    total_budget: f64,
    pct: i64,
    view: RwSignal<ViewKind>,
) -> impl IntoView {
    let state = use_app_state();
    let h_icon = "width:30px; height:30px; border-radius:7px; border:1px solid var(--border); background:var(--surface); color:var(--text-2); display:grid; place-items:center; cursor:pointer;";

    let views: Vec<(ViewKind, &str, &str)> = vec![
        (ViewKind::Bars, "Magnitude bars", "reports"),
        (ViewKind::Map, "Spending map", "budget"),
        (ViewKind::Rings, "Envelope rings", "scan"),
        (ViewKind::Register, "Register", "accounts"),
        (ViewKind::Reports, "Reports", "receipts"),
    ];

    view! {
        <div style="padding:16px 26px 14px; border-bottom:1px solid var(--border);">
            <div style="display:flex; align-items:flex-end; gap:16px;">
                <div style="display:flex; align-items:center; gap:8px;">
                    <button class="icon-btn" style=h_icon inner_html=icon_svg("chevleft", 16.0, 1.7)></button>
                    <div style="font-size:17px; font-weight:750; letter-spacing:-.02em;">{month}</div>
                    <button class="icon-btn" style=h_icon inner_html=icon_svg("chevright", 16.0, 1.7)></button>
                </div>

                <div style="margin-left:6px;">
                    <div style="font-size:12.5px; color:var(--text-2);">
                        "Spent "
                        <b class="num" style="color:var(--text);">{fmt(total_spent)}</b>
                        " of "
                        <span class="num">{fmt(total_budget)}</span>
                        " budgeted"
                    </div>
                    <div style="margin-top:6px; width:320px; height:8px; border-radius:5px; background:var(--surface-3); overflow:hidden; position:relative;">
                        <div style=format!("width:{}%; height:100%; background:var(--accent); border-radius:5px;", pct)></div>
                    </div>
                </div>
                <div class="num" style="font-size:26px; font-weight:800; letter-spacing:-.03em; color:var(--accent); margin-bottom:-2px;">
                    {format!("{}%", pct)}
                </div>

                <div style="margin-left:auto; display:flex; align-items:center; gap:10px;">
                    <button class="icon-btn" title="Toggle theme" style=h_icon
                        on:click=move |_| state.theme.update(|t| *t = t.toggled())
                        inner_html=move || icon_svg(if state.theme.get() == Theme::Dark { "sun" } else { "moon" }, 16.0, 1.7)
                    ></button>
                    <div style="display:flex; align-items:center; gap:8px; height:36px; padding:0 14px; border-radius:9px; background:var(--pos-soft);">
                        <span style="font-size:10px; font-weight:700; text-transform:uppercase; letter-spacing:.05em; color:var(--pos);">"To Budget"</span>
                        <span class="num" style="font-size:15px; font-weight:750; color:var(--pos);">"$0.00"</span>
                    </div>
                </div>
            </div>

            <div style="margin-top:14px; display:inline-flex; gap:3px; padding:3px; background:var(--surface-2); border:1px solid var(--border); border-radius:10px;">
                {views.into_iter().map(|(kind, label, icon)| {
                    let active = Signal::derive(move || view.get() == kind);
                    let style = move || format!(
                        "display:inline-flex; align-items:center; gap:7px; height:32px; padding:0 14px; border:none; border-radius:7px; cursor:pointer; font-family:var(--font); font-size:12.5px; font-weight:{}; color:{}; background:{};",
                        if active.get() { 650 } else { 550 },
                        if active.get() { "var(--accent-fg)" } else { "var(--text-2)" },
                        if active.get() { "var(--accent)" } else { "transparent" },
                    );
                    view! {
                        <button class="seg-btn" on:click=move |_| view.set(kind) style=style>
                            <span style="display:flex;" inner_html=icon_svg(icon, 15.0, 1.8)></span>
                            {label.to_string()}
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
