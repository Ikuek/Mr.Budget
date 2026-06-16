//! SSE (EventSource) subscription. Used by FE-03 parsing state to receive parse progress.
//! Passes each message (a JSON string) to the callback. Keep the returned `EventSource`,
//! and call `.close()` on completion (the caller must keep it so it is not dropped).

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{EventSource, MessageEvent};

use crate::api::client::API_BASE_URL;

/// Subscribe to `/api/receipts/{id}/events`. Passes each message's `data` (string) to `on_message`.
pub fn subscribe_events(
    receipt_id: &str,
    on_message: impl Fn(String) + 'static,
) -> Result<EventSource, String> {
    let url = format!("{API_BASE_URL}/receipts/{receipt_id}/events");
    let es = EventSource::new(&url).map_err(|e| format!("EventSource error: {e:?}"))?;

    let cb = Closure::wrap(Box::new(move |ev: MessageEvent| {
        if let Some(text) = ev.data().as_string() {
            on_message(text);
        }
    }) as Box<dyn FnMut(MessageEvent)>);
    es.set_onmessage(Some(cb.as_ref().unchecked_ref()));
    // Keep the handler alive for the page lifetime (leaking is acceptable in CSR).
    cb.forget();

    Ok(es)
}
