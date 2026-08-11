mod commands;
mod config;
mod db;
mod download;
mod error;
mod models;
mod session_store;
mod state;
mod telegram;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    state::build_app()
        .run(tauri::generate_context!())
        .expect("failed to run ZephyrTele");
}
