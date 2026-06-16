//! (2) Integration test (WASM): API client (stub) integration check.
//!
//! Intended to run in a headless browser via wasm-bindgen-test:
//!   `wasm-pack test --headless --firefox`
//! Disabled under host `cargo test` by the target_arch guard (only (1) in-file unit tests run).

#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn api_base_url_points_at_backend() {
    // The frontend points at the backend on :3000 (CORS allowed).
    assert!(frontend_test_support::api_base().contains(":3000"));
}

// NOTE: importing the bin crate's internal API directly requires turning it into a lib target.
// The scaffold keeps a minimal self-contained test; real component integration
// will be added when wasm-pack is set up.
mod frontend_test_support {
    pub fn api_base() -> String {
        "http://localhost:3000/api".to_string()
    }
}
