//! FE-03 parsing state. Subscribes to parse progress via SSE (EventSource) and shows a reassuring UI.
//! Calls `on_done(receipt_id)` on completion.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

use crate::api::{client, sse};

#[derive(Deserialize, Default)]
struct Progress {
    #[serde(default)]
    status: String,
    #[serde(default)]
    progress: i32,
    #[serde(default)]
    message: String,
}

#[component]
pub fn ParsingState(receipt_id: String, on_done: Callback<String>) -> impl IntoView {
    let (progress, set_progress) = signal(5_i32);
    let (message, set_message) = signal("Preparing…".to_string());
    let es_store = StoredValue::new_local(None::<web_sys::EventSource>);

    let rid = receipt_id.clone();
    Effect::new(move |_| {
        let rid_for_done = rid.clone();
        let handler = move |txt: String| {
            let p: Progress = serde_json::from_str(&txt).unwrap_or_default();
            if p.progress > 0 {
                set_progress.set(p.progress);
            }
            if !p.message.is_empty() {
                set_message.set(p.message.clone());
            }
            match p.status.as_str() {
                "done" | "committed" => {
                    set_progress.set(100);
                    es_store.with_value(|o| {
                        if let Some(es) = o {
                            es.close();
                        }
                    });
                    on_done.run(rid_for_done.clone());
                }
                "error" => set_message.set("Parsing failed".to_string()),
                _ => {}
            }
        };
        match sse::subscribe_events(&rid, handler) {
            Ok(es) => es_store.set_value(Some(es)),
            Err(e) => leptos::logging::error!("SSE subscription failed: {e}"),
        }
        // Start parsing after subscribing (to avoid missing early events)
        let rid2 = rid.clone();
        spawn_local(async move {
            let _ = client::start_parse(&rid2).await;
        });
    });

    view! {
        <section style="max-width:520px; margin:60px auto; display:flex; flex-direction:column; align-items:center; gap:18px; text-align:center;">
            <div style="width:120px; height:150px; border-radius:12px; border:1px solid var(--border); background-image:repeating-linear-gradient(135deg, var(--surface-2) 0 8px, var(--surface-3) 8px 16px); position:relative; overflow:hidden;">
                <div class="spin" style="position:absolute; inset:0; margin:auto; width:34px; height:34px; border:3px solid var(--accent-soft); border-top-color:var(--accent); border-radius:50%;"></div>
            </div>
            <div>
                <div style="font-size:16px; font-weight:750; color:var(--text);">"Reading your receipt"</div>
                <div style="font-size:13px; color:var(--text-2); margin-top:4px;">{move || message.get()}</div>
            </div>
            <div style="width:320px; height:8px; border-radius:5px; background:var(--surface-3); overflow:hidden;">
                <div style=move || format!("width:{}%; height:100%; background:var(--accent); border-radius:5px; transition:width .3s ease;", progress.get())></div>
            </div>
        </section>
    }
}
