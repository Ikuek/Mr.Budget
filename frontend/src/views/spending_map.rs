//! View 2 — Spending Map (magnitude treemap). Group band height ∝ group spend;
//! within a band, tile width ∝ category spend; tint deepens with % of budget
//! used; overspent tiles are solid red. Ported from `impact.jsx` `SpendingMap`.

use leptos::prelude::*;

use crate::services::budget_calc::{fmt, pct_round, GroupImpact};

fn tint(pct: f64, over: bool) -> String {
    if over {
        return "var(--neg)".to_string();
    }
    let x = (14.0 + pct.min(1.0) * 50.0).min(64.0);
    format!(
        "color-mix(in oklab, var(--accent) {:.2}%, var(--surface))",
        x
    )
}

pub fn spending_map(groups: Vec<GroupImpact>, total_spent: f64) -> impl IntoView {
    let h = 540.0_f64;
    view! {
        <div style="padding:14px 26px 26px;">
            <div style=format!("display:flex; flex-direction:column; gap:6px; height:{}px;", h)>
                {groups.into_iter().map(|g| {
                    let g_spent: f64 = g.cats.iter().map(|c| c.spent).sum();
                    let band_h = (g_spent / total_spent * (h - 12.0)).max(46.0);
                    let mut cats: Vec<_> = g.cats.iter().filter(|c| c.spent > 0.0).cloned().collect();
                    cats.sort_by(|a, b| b.spent.partial_cmp(&a.spent).unwrap_or(std::cmp::Ordering::Equal));
                    view! {
                        <div style=format!("height:{:.3}px; display:flex; flex-direction:column;", band_h)>
                            <div style="display:flex; align-items:center; gap:8px; margin-bottom:4px;">
                                <span style="font-size:11px; font-weight:750; letter-spacing:.02em; color:var(--text-2);">
                                    {g.group.clone()}
                                </span>
                                <span class="num" style="font-size:10.5px; color:var(--text-3);">
                                    {fmt(g_spent)}
                                </span>
                            </div>
                            <div style="flex:1; display:flex; gap:4px; min-height:0;">
                                {cats.into_iter().map(|c| {
                                    let w = c.spent / g_spent * 100.0;
                                    let big = w > 11.0 && band_h > 64.0;
                                    let bg = tint(c.pct, c.over);
                                    let pad = if big { "9px 11px" } else { "0" };
                                    let title = format!("{} — {} of {} ({}%)", c.name, fmt(c.spent), fmt(c.budgeted), pct_round(c.pct));
                                    let text_color = if c.over { "#fff" } else { "var(--text)" };
                                    let over = c.over;
                                    let name = c.name.clone();
                                    let spent = c.spent;
                                    view! {
                                        <div class="tm-tile" title=title
                                            style=format!("width:{:.4}%; min-width:5px; border-radius:8px; background:{}; border:1px solid color-mix(in oklab, var(--text) 7%, transparent); padding:{}; overflow:hidden; position:relative; cursor:default; display:flex; flex-direction:column; justify-content:space-between;", w, bg, pad)>
                                            {big.then(move || (
                                                view! {
                                                    <div style=format!("font-size:12px; font-weight:700; color:{}; line-height:1.2; white-space:nowrap; overflow:hidden; text-overflow:ellipsis;", text_color)>
                                                        {name}
                                                    </div>
                                                },
                                                view! {
                                                    <div class="num" style=format!("font-size:13.5px; font-weight:750; color:{};", text_color)>
                                                        {fmt(spent)}
                                                        {over.then(|| view! {
                                                            <span style="font-size:10.5px; font-weight:700; margin-left:6px; opacity:.92;">"OVER"</span>
                                                        })}
                                                    </div>
                                                },
                                            ))}
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>

            // legend
            <div style="margin-top:12px; display:flex; align-items:center; gap:16px; font-size:11px; color:var(--text-3);">
                <span style="display:flex; align-items:center; gap:6px;">"Tile area = dollars spent"</span>
                <span style="display:flex; align-items:center; gap:6px;">
                    <span style="width:26px; height:10px; border-radius:3px; background:linear-gradient(90deg, color-mix(in oklab, var(--accent) 16%, var(--surface)), var(--accent));"></span>
                    "fuller = more of budget used"
                </span>
                <span style="display:flex; align-items:center; gap:6px;">
                    <span style="width:12px; height:10px; border-radius:3px; background:var(--neg);"></span>
                    "overspent"
                </span>
            </div>
        </div>
    }
}
