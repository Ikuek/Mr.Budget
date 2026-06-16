//! FE-05 reports/dashboard. Per-category spending progress bars and budget comparison.
//! (A simple %-progress view, distinct from magnitude/treemap/rings.)

use leptos::prelude::*;

use crate::services::budget_calc::{fmt, pct_round, GroupImpact};

pub fn reports(groups: Vec<GroupImpact>) -> impl IntoView {
    view! {
        <div style="padding:14px 26px 26px; display:flex; flex-direction:column; gap:18px;">
            {groups.into_iter().map(|g| view! {
                <div>
                    <div style="display:flex; align-items:center; gap:10px; margin-bottom:10px;">
                        <span style="font-size:12.5px; font-weight:750; color:var(--text);">{g.group.clone()}</span>
                        <span style="flex:1; height:1px; background:var(--border);"></span>
                    </div>
                    <div style="display:flex; flex-direction:column; gap:10px;">
                        {g.cats.into_iter().map(|c| {
                            let pct = pct_round(c.pct);
                            let fill = (c.pct.min(1.0) * 100.0).max(0.0);
                            let color = if c.over { "var(--neg)" } else { "var(--accent)" };
                            view! {
                                <div style="display:grid; grid-template-columns:160px 1fr 150px; align-items:center; gap:14px;">
                                    <span style="font-size:13px; color:var(--text); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">{c.name.clone()}</span>
                                    <div style="height:10px; border-radius:5px; background:var(--surface-3); overflow:hidden;">
                                        <div style=format!("width:{:.2}%; height:100%; background:{}; border-radius:5px;", fill, color)></div>
                                    </div>
                                    <span class="num" style=format!("text-align:right; font-size:12.5px; color:{};", if c.over { "var(--neg)" } else { "var(--text-2)" })>
                                        {format!("{} / {} · {}%", fmt(c.spent), fmt(c.budgeted), pct)}
                                    </span>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}
