// Scaffold: some API/model surface is defined ahead of UI wiring (for completeness against the design doc).
#![allow(dead_code)]

mod api;
mod app;
mod components;
mod models;
mod pages;
mod services;
mod state;
mod views;

use app::App;

fn main() {
    // Print a readable message to the browser console on panic
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
