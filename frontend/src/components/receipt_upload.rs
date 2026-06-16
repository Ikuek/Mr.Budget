//! FE-02 receipt upload. Drag&drop / file select -> obtain a signed URL (presign).
//! After that, `on_uploaded(receipt_id)` moves to the next step (parsing).
//! The real upload (PUT) is skipped in memory mode since the URL is a stub (in production, PUT to the presign URL).

use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::HtmlInputElement;

use crate::api::client;

#[component]
pub fn ReceiptUpload(on_uploaded: Callback<String>) -> impl IntoView {
    let (filename, set_filename) = signal(Option::<String>::None);
    let (error, set_error) = signal(Option::<String>::None);

    let begin = move |name: String| {
        set_filename.set(Some(name.clone()));
        set_error.set(None);
        spawn_local(async move {
            match client::presign(&name, "image/jpeg").await {
                Ok(p) => on_uploaded.run(p.receipt_id),
                Err(e) => set_error.set(Some(format!("Upload failed: {e}"))),
            }
        });
    };

    let on_change = move |ev: leptos::ev::Event| {
        let input: HtmlInputElement = event_target(&ev);
        if let Some(files) = input.files() {
            if let Some(file) = files.get(0) {
                begin(file.name());
            }
        }
    };

    let on_drop = move |ev: leptos::ev::DragEvent| {
        ev.prevent_default();
        if let Some(dt) = ev.data_transfer() {
            if let Some(files) = dt.files() {
                if let Some(file) = files.get(0) {
                    begin(file.name());
                }
            }
        }
    };

    view! {
        <section style="max-width:560px; margin:40px auto; display:flex; flex-direction:column; gap:18px;">
            <div>
                <h1 style="margin:0 0 4px; font-size:22px; font-weight:800; letter-spacing:-.02em; color:var(--text);">"Scan a receipt"</h1>
                <p style="margin:0; font-size:13px; color:var(--text-2);">"Upload a photo of one receipt and we'll split each line item into the right budget category."</p>
            </div>

            <label
                on:drop=on_drop
                on:dragover=move |ev: leptos::ev::DragEvent| ev.prevent_default()
                style="display:flex; flex-direction:column; align-items:center; justify-content:center; gap:10px; height:220px; border:2px dashed var(--border-2); border-radius:14px; background:var(--surface-2); cursor:pointer; color:var(--text-2);"
            >
                <span style="font-size:34px;">"🧾"</span>
                <div style="font-size:14px; font-weight:600; color:var(--text);">"Drag & drop here"</div>
                <div style="font-size:12px; color:var(--text-3);">"or click to choose an image / PDF"</div>
                <input type="file" accept="image/*,application/pdf" style="display:none;" on:change=on_change/>
            </label>

            {move || filename.get().map(|n| view! {
                <div style="display:flex; align-items:center; gap:10px; padding:10px 12px; background:var(--surface); border:1px solid var(--border); border-radius:10px;">
                    <span style="width:40px; height:40px; border-radius:8px; background:var(--surface-3); display:grid; place-items:center;">"📄"</span>
                    <div style="font-size:13px; color:var(--text);">{n}</div>
                </div>
            })}
            {move || error.get().map(|e| view! {
                <div style="font-size:12.5px; color:var(--neg);">{e}</div>
            })}
        </section>
    }
}
