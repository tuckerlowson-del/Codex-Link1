use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
struct CodexStatus {
    installed: bool,
    version: String,
}

#[tauri::command]
fn check_codex_cli() -> CodexStatus {
    match Command::new("codex").arg("--version").output() {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            CodexStatus {
                installed: true,
                version: if version.is_empty() { "Codex CLI detected".into() } else { version },
            }
        }
        _ => CodexStatus {
            installed: false,
            version: String::new(),
        },
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![check_codex_cli])
        .run(tauri::generate_context!())
        .expect("error while running Codex Link");
}