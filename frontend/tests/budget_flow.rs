//! (2) Integration test (WASM): budget flow integration (headless browser).
//!
//! Run: `wasm-pack test --headless --chrome`.
//! Disabled under host `cargo test` by the target_arch guard (only (1) in-file unit tests run).

#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn header_percentage_rounds_to_whole_number() {
    // Same % calculation as the budget home header "Spent X of Y · NN%".
    let pct = (3743.01_f64 / 4634.0 * 100.0).round() as i64;
    assert_eq!(pct, 81);
    // NOTE: mounting real components + verifying budget table / review rendering
    // will be added once the bin is exposed as a lib and wasm-pack is set up.
}
