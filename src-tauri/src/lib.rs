use serde::Serialize;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::State;

#[derive(Serialize)]
struct CodexStatus {
    installed: bool,
    version: String,
}

#[derive(Default)]
struct ServerState {
    child: Mutex<Option<Child>>,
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

#[tauri::command]
fn start_codex_server(state: State<'_, ServerState>) -> Result<String, String> {
    let mut guard = state.child.lock().map_err(|_| "Could not access runtime state")?;
    if let Some(child) = guard.as_mut() {
        match child.try_wait() {
            Ok(None) => return Ok(child.id().to_string()),
            Ok(Some(_)) => { *guard = None; }
            Err(error) => return Err(format!("Could not inspect existing App Server: {error}")),
        }
    }

    let child = Command::new("codex")
        .arg("app-server")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not start Codex App Server: {error}"))?;

    let pid = child.id();
    *guard = Some(child);
    Ok(pid.to_string())
}

#[tauri::command]
fn stop_codex_server(state: State<'_, ServerState>) -> Result<(), String> {
    let mut guard = state.child.lock().map_err(|_| "Could not access runtime state")?;
    if let Some(mut child) = guard.take() {
        match child.try_wait() {
            Ok(Some(_)) => Ok(()),
            Ok(None) => child.kill().and_then(|_| child.wait()).map(|_| ()).map_err(|error| format!("Could not stop App Server: {error}")),
            Err(error) => Err(format!("Could not inspect App Server: {error}")),
        }
    } else {
        Ok(())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ServerState::default())
        .invoke_handler(tauri::generate_handler![
            check_codex_cli,
            start_codex_server,
            stop_codex_server
        ])
        .run(tauri::generate_context!())
        .expect("error while running Codex Link");
}
