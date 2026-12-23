// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::Command;
use tauri::Builder;

fn main() {
  Builder::default()
    .setup(|_app| {
      // Start the PeDitX-AI Python HTTP server as a background process.
      // It serves the web UI on http://127.0.0.1:8765/ which the Tauri window loads.
      let _ = Command::new("python3")
        .arg("src/peditx_ai.py")
        .spawn();
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
