//! View 1 — Magnitude Bars. Track width ∝ budget (relative to the largest
//! envelope); teal fill ∝ spent; overspend bleeds past the budget edge as a
//! red hatched segment. Ported from `impact.jsx` `MagnitudeBars`.

use leptos::prelude::*;

use crate::components::budget_cell::BudgetCell;
use crate::services::budget_calc::{fmt, pct_round, GroupImpact};

pub fn magnitude_bars(groups: Vec<GroupImpact>, max_budget: f64) -> impl IntoView {
    view! {
        <div style="padding:8px 26px 26px;">
            {groups.into_iter().map(|g| {
                let g_spent: f64 = g.cats.iter().map(|c| c.spent).sum();
                let g_bud: f64 = g.cats.iter().map(|c| c.budgeted).sum();
                let mut cats = g.cats.clone();
                cats.sort_by(|a, b| b.budgeted.partial_cmp(&a.budgeted).unwrap_or(std::cmp::Ordering::Equal));
                view! {
                    <div style="margin-top:22px;">
                        <div style="display:flex; align-items:baseline; gap:10px; margin-bottom:12px;">
                            <span style="font-size:12.5px; font-weight:750; letter-spacing:.01em; color:var(--text);">
                                {g.group.clone()}
                            </span>
                            <span class="num" style="font-size:11.5px; color:var(--text-3);">
                                {format!("{} of {}", fmt(g_spent), fmt(g_bud))}
                            </span>
                            <span style="flex:1; height:1px; background:var(--border);"></span>
                        </div>
                        <div style="display:flex; flex-direction:column; gap:11px;">
                            {cats.into_iter().map(|c| {
                                let bud_w = c.budgeted / max_budget * 100.0;
                                let spent_w = c.spent / max_budget * 100.0;
                                let teal_w = spent_w.min(bud_w);
                                let red_w = (spent_w - bud_w).max(0.0);
                                let over = c.over;
                                let teal_radius = if red_w > 0.0 { "7px 0 0 7px" } else { "7px" };
                                let teal_bg = if over { "var(--neg)" } else { "var(--accent)" };
                                let teal_op = if over { "0.5" } else { "1" };
                                view! {
                                    <div style="display:grid; grid-template-columns:150px 1fr 132px; align-items:center; gap:14px;">
                                        <div style="min-width:0;">
                                            <div style="font-size:13px; font-weight:600; color:var(--text); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">
                                                {c.name.clone()}
                                            </div>
                                            <div class="num" style=format!("font-size:10.5px; color:{}; font-weight:{};", if over { "var(--neg)" } else { "var(--text-3)" }, if over { 650 } else { 450 })>
                                                {format!("{}% used", pct_round(c.pct))}
                                            </div>
                                        </div>

                                        // magnitude track
                                        <div style="position:relative; height:26px; display:flex; align-items:center;">
                                            <div style="position:absolute; left:0; right:0; height:26px; border-radius:7px; background:var(--surface-2); border:1px solid var(--border);"></div>
                                            <div style=format!("position:absolute; left:0; top:0; height:26px; width:{:.4}%; min-width:6px; border-radius:7px; background:var(--surface-3); border:1px solid var(--border-2);", bud_w)></div>
                                            <div style=format!("position:absolute; left:0; top:0; height:26px; width:{:.4}%; border-radius:{}; background:{}; opacity:{};", teal_w, teal_radius, teal_bg, teal_op)></div>
                                            {(red_w > 0.0).then(|| view! {
                                                <div style=format!("position:absolute; left:{:.4}%; top:0; height:26px; width:{:.4}%; min-width:8px; border-radius:0 7px 7px 0; background:var(--neg); background-image:repeating-linear-gradient(45deg, rgba(255,255,255,.22) 0 4px, transparent 4px 8px);", bud_w, red_w)></div>
                                            })}
                                        </div>

                                        <div style="text-align:right;">
                                            <span class="num" style=format!("font-size:13.5px; font-weight:700; color:{};", if over { "var(--neg)" } else { "var(--text)" })>
                                                {fmt(c.spent)}
                                            </span>
                                            <BudgetCell category_id=c.id.clone() budgeted=c.budgeted/>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}
