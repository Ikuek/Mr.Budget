//! FE-04 line-item review (hero). Two panes (receipt image / editable table).
//! Click-to-edit category dropdowns, confidence indicators, live subtotals, and commit.
//! (1) Unit tests live in the same file (subtotal aggregation).

use std::collections::{BTreeMap, HashMap};

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::client;
use crate::models::LineItem;
use crate::services::budget_calc::{category_options, fmt};
use crate::state::{reload_budget, use_app_state};

/// Per-category subtotals (category name -> amount total). Used for live recomputation.
pub fn subtotals(items: &[LineItem], id_to_name: &HashMap<String, String>) -> Vec<(String, f64)> {
    let mut map: BTreeMap<String, f64> = BTreeMap::new();
    for it in items {
        let name = it
            .category_id
            .as_ref()
            .and_then(|id| id_to_name.get(id))
            .cloned()
            .or_else(|| it.category_guess.clone())
            .unwrap_or_else(|| "Uncategorized".to_string());
        *map.entry(name).or_default() += it.amount.abs();
    }
    map.into_iter()
        .map(|(k, v)| (k, (v * 100.0).round() / 100.0))
        .collect()
}

#[component]
pub fn LineItemReview(receipt_id: String, on_committed: Callback<()>) -> impl IntoView {
    let state = use_app_state();
    let options: Vec<(String, String)> = state
        .budget
        .get_untracked()
        .map(|b| category_options(&b))
        .unwrap_or_default();
    let id_to_name: HashMap<String, String> = options.iter().cloned().collect();

    let items = RwSignal::new(Vec::<LineItem>::new());

    // Fetch the parsed line items
    {
        let rid = receipt_id.clone();
        spawn_local(async move {
            if let Ok(list) = client::get_line_items(&rid).await {
                items.set(list);
            }
        });
    }

    let total = move || items.get().iter().map(|i| i.amount.abs()).sum::<f64>();
    let low_count = move || {
        items
            .get()
            .iter()
            .filter(|i| i.assigned_by == "ai" && i.confidence.unwrap_or(1.0) < 0.7)
            .count()
    };

    let opts_for_rows = options.clone();
    let id_to_name_subtotal = id_to_name.clone();

    let on_commit = {
        let rid = receipt_id.clone();
        move |_| {
            let rid = rid.clone();
            spawn_local(async move {
                if client::commit_receipt(&rid).await.is_ok() {
                    reload_budget(state);
                    on_committed.run(());
                }
            });
        }
    };

    view! {
        <section style="display:flex; flex-direction:column; gap:14px; padding:18px 26px 26px;">
            <div style="display:flex; align-items:flex-end; justify-content:space-between;">
                <div>
                    <h1 style="margin:0; font-size:20px; font-weight:800; letter-spacing:-.02em; color:var(--text);">"Review & correct splits"</h1>
                    <p style="margin:4px 0 0; font-size:12.5px; color:var(--text-2);">
                        "Review and correct the low-confidence rows."
                        {move || {
                            let n = low_count();
                            (n > 0).then(|| view! {
                                <span style="margin-left:8px; padding:2px 8px; border-radius:20px; font-size:11px; font-weight:700; background:var(--warn-soft); color:var(--warn);">
                                    {format!("{n} need review")}
                                </span>
                            })
                        }}
                    </p>
                </div>
                <button on:click=on_commit
                    style="height:38px; padding:0 18px; border:none; border-radius:9px; cursor:pointer; background:var(--accent); color:var(--accent-fg); font-weight:650; font-size:13.5px; font-family:var(--font);">
                    "Confirm & Save"
                </button>
            </div>

            <div style="display:grid; grid-template-columns:280px 1fr; gap:18px; align-items:start;">
                // Left: receipt image placeholder
                <div style="position:sticky; top:0; display:flex; flex-direction:column; gap:8px;">
                    <div style="height:360px; border-radius:12px; border:1px solid var(--border); background-image:repeating-linear-gradient(135deg, var(--surface-2) 0 10px, var(--surface-3) 10px 20px); display:grid; place-items:center; color:var(--text-3); font-size:12px;">
                        "receipt image"
                    </div>
                    <div class="num" style="font-size:12.5px; color:var(--text-2);">
                        {move || format!("{} items · total {}", items.get().len(), fmt(total()))}
                    </div>
                </div>

                // Right: editable table
                <div style="display:flex; flex-direction:column; gap:14px;">
                    <div style="border:1px solid var(--border); border-radius:10px; overflow:hidden;">
                        {move || {
                            let opts = opts_for_rows.clone();
                            items.get().into_iter().enumerate().map(|(idx, it)| {
                                let li_id = it.id.clone();
                                let low = it.assigned_by == "ai" && it.confidence.unwrap_or(1.0) < 0.7;
                                let row_bg = if low { "var(--warn-soft)" } else if idx % 2 == 1 { "var(--surface-2)" } else { "var(--surface)" };
                                let cur = it.category_id.clone().unwrap_or_default();
                                let opts2 = opts.clone();
                                let li_id_for_change = li_id.clone();
                                let on_change = move |ev: leptos::ev::Event| {
                                    let new_id = event_target_value(&ev);
                                    let li_id = li_id_for_change.clone();
                                    let new_id_async = new_id.clone();
                                    // Apply locally right away
                                    items.update(|list| {
                                        if let Some(row) = list.iter_mut().find(|r| r.id == li_id) {
                                            row.category_id = Some(new_id.clone());
                                            row.assigned_by = "user".to_string();
                                            row.confidence = Some(1.0);
                                        }
                                    });
                                    let li_id2 = li_id.clone();
                                    spawn_local(async move {
                                        let _ = client::patch_line_item(&li_id2, Some(new_id_async), None).await;
                                    });
                                };
                                view! {
                                    <div style=format!("display:grid; grid-template-columns:1fr 110px 200px; gap:12px; align-items:center; padding:8px 12px; background:{}; border-top:1px solid var(--border);", row_bg)>
                                        <div style="display:flex; align-items:center; gap:8px; min-width:0;">
                                            <span style=format!("width:8px; height:8px; border-radius:50%; flex:0 0 8px; background:{};", if low { "var(--warn)" } else { "var(--pos)" })></span>
                                            <span style="font-size:13px; color:var(--text); white-space:nowrap; overflow:hidden; text-overflow:ellipsis;">{it.raw_name.clone()}</span>
                                        </div>
                                        <span class="num" style="text-align:right; font-size:13px; color:var(--text);">{fmt(it.amount)}</span>
                                        <select on:change=on_change
                                            style="height:30px; padding:0 8px; border:1px solid var(--border-2); border-radius:7px; background:var(--surface); color:var(--text); font-family:var(--font); font-size:12.5px;">
                                            {opts2.into_iter().map(|(id, name)| {
                                                let sel = id == cur;
                                                view! { <option value=id selected=sel>{name}</option> }
                                            }).collect_view()}
                                        </select>
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>

                    // Live subtotals (per category)
                    <div style="display:flex; flex-wrap:wrap; gap:8px;">
                        {move || {
                            let map = id_to_name_subtotal.clone();
                            subtotals(&items.get(), &map).into_iter().map(|(name, amt)| view! {
                                <span class="num" style="padding:5px 10px; border-radius:20px; font-size:12px; background:var(--surface-2); border:1px solid var(--border); color:var(--text-2);">
                                    {format!("{name} {}", fmt(amt))}
                                </span>
                            }).collect_view()
                        }}
                    </div>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn li(id: &str, amount: f64, cat: Option<&str>) -> LineItem {
        LineItem {
            id: id.to_string(),
            raw_name: id.to_string(),
            amount,
            category_id: cat.map(|c| c.to_string()),
            category_guess: None,
            confidence: Some(0.9),
            assigned_by: "ai".to_string(),
        }
    }

    #[test]
    fn subtotals_group_by_category() {
        let mut names = HashMap::new();
        names.insert("c1".to_string(), "Groceries".to_string());
        names.insert("c2".to_string(), "Household".to_string());
        let items = vec![
            li("a", 21.99, Some("c1")),
            li("b", 4.99, Some("c1")),
            li("c", 24.99, Some("c2")),
        ];
        let st = subtotals(&items, &names);
        assert_eq!(
            st,
            vec![
                ("Groceries".to_string(), 26.98),
                ("Household".to_string(), 24.99)
            ]
        );
    }
}
