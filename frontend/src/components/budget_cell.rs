//! Inline-editable budgeted amount (the "/ $X" shown to the right of a Magnitude bar).
//! Click to edit -> blur to save (persists via the backend) -> reverts to text.
//! The monthly budget changes, so each envelope's budget must be editable here.

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::client;
use crate::services::budget_calc::fmt;
use crate::state::use_app_state;

#[component]
pub fn BudgetCell(category_id: String, budgeted: f64) -> impl IntoView {
    let state = use_app_state();
    let editing = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let input_ref = NodeRef::<html::Input>::new();

    // Focus the input when entering edit mode (select-all happens in the `focus` handler,
    // which runs after the value is in the DOM).
    Effect::new(move |_| {
        if editing.get() {
            if let Some(el) = input_ref.get() {
                let _ = el.focus();
            }
        }
    });

    let start_edit = move |_| {
        text.set(edit_string(budgeted));
        editing.set(true);
    };

    view! {
        {move || {
            if editing.get() {
                let cid = category_id.clone();
                let on_blur = move |_| {
                    editing.set(false);
                    if let Some(v) = parse_amount(&text.get()) {
                        if (v - budgeted).abs() > 0.001 {
                            let cid = cid.clone();
                            spawn_local(async move {
                                if let Ok(budget) = client::update_budget(&cid, v).await {
                                    state.budget.set(Some(budget));
                                }
                            });
                        }
                    }
                };
                // Enter saves (by blurring -> reuses on_blur), Escape cancels.
                let on_keydown = move |ev: leptos::ev::KeyboardEvent| match ev.key().as_str() {
                    "Enter" => {
                        if let Some(el) = input_ref.get() {
                            let _ = el.blur();
                        }
                    }
                    "Escape" => {
                        text.set(edit_string(budgeted)); // discard edits
                        editing.set(false);
                    }
                    _ => {}
                };
                view! {
                    <input
                        node_ref=input_ref
                        type="text"
                        inputmode="decimal"
                        class="num"
                        // Initial value as a plain attribute (set synchronously at element
                        // creation) so the text is present when focus/select fire. The user's
                        // typing is the source of truth thereafter (tracked via on:input).
                        value=text.get_untracked()
                        on:focus=move |_| {
                            if let Some(el) = input_ref.get() {
                                el.select();
                            }
                        }
                        on:input=move |ev| text.set(event_target_value(&ev))
                        on:keydown=on_keydown
                        on:blur=on_blur
                        style="width:88px; margin-left:5px; padding:1px 6px; text-align:right; font-size:11px; border:1px solid var(--accent); border-radius:6px; background:var(--surface); color:var(--text); font-family:var(--font); font-variant-numeric:tabular-nums;"
                    />
                }
                .into_any()
            } else {
                view! {
                    <span
                        class="num"
                        title="Click to edit budget"
                        on:click=start_edit
                        style="font-size:11px; color:var(--text-3); margin-left:5px; cursor:text; padding:0 2px; border-radius:4px;"
                    >
                        {format!("/ {}", fmt(budgeted))}
                    </span>
                }
                .into_any()
            }
        }}
    }
}

/// Editable representation of the amount (no `$`/commas; drop a trailing `.00`).
fn edit_string(v: f64) -> String {
    if v.fract().abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.2}", v)
    }
}

/// Parse a user-entered amount, tolerating `$`, commas and spaces. Rejects negatives.
fn parse_amount(s: &str) -> Option<f64> {
    let cleaned: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| *v >= 0.0)
}
