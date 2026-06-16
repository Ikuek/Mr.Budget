//! View 3 — Envelope Rings. Ring diameter ∝ √(budget / maxBudget) (60–116px);
//! arc ∝ % spent (conic-gradient); center shows %, below shows spent/budgeted
//! and "$X left" / "$X over". Ported from `impact.jsx` `EnvelopeRings`.

use leptos::prelude::*;

use crate::components::icon::icon_svg;
use crate::services::budget_calc::{fmt, pct_round, CatImpact, GroupImpact};

fn ring(c: &CatImpact, max_budget: f64) -> impl IntoView {
    let d = (60.0 + (c.budgeted / max_budget).sqrt() * 56.0).round();
    let deg = c.pct.min(1.0) * 360.0;
    let color = if c.over {
        "var(--neg)"
    } else {
        "var(--accent)"
    };
    let hole = d - 18.0;
    let pct_font = if d > 90.0 { 15.0 } else { 12.5 };
    let pct_color = if c.over { "var(--neg)" } else { "var(--text)" };
    let avail_color = if c.over { "var(--neg)" } else { "var(--pos)" };
    let avail_text = if c.over {
        format!("{} over", fmt(c.avail))
    } else {
        format!("{} left", fmt(c.avail))
    };
    let ring_shadow = if c.over {
        "0 0 0 3px var(--neg-soft)"
    } else {
        "none"
    };

    view! {
        <div style="background:var(--surface); border:1px solid var(--border); border-radius:12px; padding:16px 14px 14px; display:flex; flex-direction:column; align-items:center; gap:10px;">
            <div style="position:relative; width:116px; height:116px; display:grid; place-items:center;">
                <div style=format!("width:{d}px; height:{d}px; border-radius:50%; background:conic-gradient({color} {deg:.2}deg, var(--surface-3) {deg:.2}deg); display:grid; place-items:center; box-shadow:{ring_shadow};")>
                    <div style=format!("width:{hole}px; height:{hole}px; border-radius:50%; background:var(--surface); display:grid; place-items:center; text-align:center;")>
                        <div class="num" style=format!("font-size:{pct_font}px; font-weight:750; color:{pct_color}; line-height:1;")>
                            {format!("{}%", pct_round(c.pct))}
                        </div>
                    </div>
                </div>
                {c.over.then(|| view! {
                    <span style="position:absolute; top:-2px; right:6px; width:20px; height:20px; border-radius:50%; background:var(--neg); color:#fff; display:grid; place-items:center;"
                        inner_html=icon_svg("warn", 12.0, 2.2)></span>
                })}
            </div>
            <div style="text-align:center;">
                <div style="font-size:12.5px; font-weight:650; color:var(--text);">{c.name.clone()}</div>
                <div class="num" style="font-size:11.5px; color:var(--text-2); margin-top:2px;">
                    {fmt(c.spent)}" "<span style="color:var(--text-3);">{format!("/ {}", fmt(c.budgeted))}</span>
                </div>
                <div class="num" style=format!("font-size:11px; font-weight:650; margin-top:3px; color:{};", avail_color)>
                    {avail_text}
                </div>
            </div>
        </div>
    }
}

pub fn envelope_rings(groups: Vec<GroupImpact>, max_budget: f64) -> impl IntoView {
    view! {
        <div style="padding:14px 26px 26px;">
            {groups.into_iter().map(|g| view! {
                <div style="margin-bottom:20px;">
                    <div style="display:flex; align-items:center; gap:10px; margin-bottom:12px;">
                        <span style="font-size:12.5px; font-weight:750; color:var(--text);">{g.group.clone()}</span>
                        <span style="flex:1; height:1px; background:var(--border);"></span>
                    </div>
                    <div style="display:grid; grid-template-columns:repeat(auto-fill, minmax(150px, 1fr)); gap:12px;">
                        {g.cats.into_iter().map(|c| ring(&c, max_budget)).collect_view()}
                    </div>
                </div>
            }).collect_view()}
        </div>
    }
}
