#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use tauri::Manager;
use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
struct Sound {
    file: String,
    shortcut: Option<String>,
}

#[derive(Serialize)]
struct Settings {
    devices: Vec<String>,
    mic: String,
    cable: String,
    phone: String,
    kill_switch: String,
    theme: String,
}

#[tauri::command]
fn toggle_engine(state: bool) {
    println!("Engine state: {}", state);
}

#[tauri::command]
fn get_sounds() -> Vec<Sound> {
    vec![
        Sound { file: "dummy.mp3".into(), shortcut: None }
    ]
}

#[tauri::command]
fn play_sound(file: String) {
    println!("Playing sound: {}", file);
}

#[tauri::command]
fn bind_hotkey(_file: String) -> Option<String> {
    Some("A".into())
}

#[tauri::command]
fn download_sound(url: String) -> bool {
    println!("Downloading: {}", url);
    true
}

#[tauri::command]
fn get_settings() -> Settings {
    Settings {
        devices: vec!["Default Device".into()],
        mic: "".into(),
        cable: "".into(),
        phone: "".into(),
        kill_switch: "f12".into(),
        theme: "Red".into(),
    }
}

#[tauri::command]
fn save_device(device_type: String, value: String) {
    println!("Saving {} -> {}", device_type, value);
}

#[tauri::command]
fn bind_killswitch() -> Option<String> {
    Some("f12".into())
}

#[tauri::command]
fn save_theme(theme: String) {
    println!("Saving theme: {}", theme);
}

#[tauri::command]
fn open_url(url: String) {
    let _ = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_window("main").unwrap();
            
            // Allow dragging the frameless window
            // The HTML needs a data-tauri-drag-region attribute on the header
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            toggle_engine,
            get_sounds,
            play_sound,
            bind_hotkey,
            download_sound,
            get_settings,
            save_device,
            bind_killswitch,
            save_theme,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
