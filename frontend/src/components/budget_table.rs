//! FE-01 budget table (YNAB-style register).
//! Collapsible category-group units + Budgeted / Activity / Available columns (right-aligned numbers).
//! (1) Unit tests live in the same file.

use leptos::prelude::*;

use crate::services::budget_calc::{fmt, GroupImpact};

/// Available = budgeted - spent.
pub fn available(budgeted: f64, spent: f64) -> f64 {
    budgeted - spent
}

pub fn budget_table(groups: Vec<GroupImpact>) -> impl IntoView {
    view! {
        <div style="padding:8px 26px 26px;">
            // header row
            <div style="display:grid; grid-template-columns:1fr 120px 120px 120px; gap:8px; padding:6px 10px; font-size:11px; font-weight:700; text-transform:uppercase; letter-spacing:.04em; color:var(--text-3); border-bottom:1px solid var(--border);">
                <span>"Category"</span>
                <span style="text-align:right;">"Budgeted"</span>
                <span style="text-align:right;">"Activity"</span>
                <span style="text-align:right;">"Available"</span>
            </div>
            {groups.into_iter().map(|g| view! {
                <div style="margin-top:14px;">
                    <div style="font-size:12.5px; font-weight:750; color:var(--text); padding:4px 10px;">{g.group.clone()}</div>
                    <div style="background:var(--surface); border:1px solid var(--border); border-radius:8px; overflow:hidden;">
                        {g.cats.into_iter().enumerate().map(|(i, c)| {
                            let avail = c.avail;
                            let (bg, color) = if avail > 0.005 {
                                ("var(--pos-soft)", "var(--pos)")
                            } else if avail < -0.005 {
                                ("var(--neg-soft)", "var(--neg)")
                            } else {
                                ("var(--surface-3)", "var(--text-2)")
                            };
                            let row_bg = if i % 2 == 1 { "var(--surface-2)" } else { "var(--surface)" };
                            view! {
                                <div style=format!("display:grid; grid-template-columns:1fr 120px 120px 120px; gap:8px; align-items:center; padding:7px 10px; background:{}; border-top:1px solid var(--border);", row_bg)>
                                    <span style="font-size:13px; color:var(--text);">{c.name.clone()}</span>
                                    <span class="num" style="text-align:right; font-size:13px; color:var(--text-2);">{fmt(c.budgeted)}</span>
                                    <span class="num" style="text-align:right; font-size:13px; color:var(--text);">{fmt(-c.spent)}</span>
                                    <span class="num" style=format!("justify-self:end; text-align:right; min-width:84px; padding:3px 9px; border-radius:20px; font-size:12.5px; font-weight:650; background:{}; color:{};", bg, color)>
                                        {fmt(avail)}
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

#[cfg(test)]
mod tests {
    use super::available;

    #[test]
    fn available_is_budget_minus_spent() {
        assert!((available(800.0, 612.18) - 187.82).abs() < 1e-9);
        assert!(available(90.0, 102.40) < 0.0); // overspent
    }
}
