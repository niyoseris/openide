//! OpenIDE Agentic Desktop Application (Tauri)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use tokio::sync::Mutex;

mod commands;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();
    
    let agent_state = Arc::new(Mutex::new(commands::AgentState::new()));
    
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(agent_state)
        .invoke_handler(tauri::generate_handler![
            commands::agent_chat,
            commands::agent_test_api,
            commands::agent_get_state,
            commands::agent_set_phase,
            commands::agent_set_project,
            commands::agent_set_plan,
            commands::agent_update_step,
            commands::agent_reset,
            commands::agent_create_file,
            commands::agent_read_file,
            commands::agent_list_files,
            commands::agent_run_command,
            commands::agent_create_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
