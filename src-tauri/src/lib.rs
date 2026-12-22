use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, State};

type Pending = Arc<Mutex<HashMap<u64, mpsc::Sender<Value>>>>;

#[derive(Default)]
struct Runtime {
    child: Option<Child>,
    stdin: Option<Arc<Mutex<ChildStdin>>>,
    pending: Pending,
    workspace: Option<PathBuf>,
    next_id: Arc<AtomicU64>,
}

#[derive(Serialize)]
struct CodexStatus { installed: bool, version: String }

fn send_line(stdin: &Arc<Mutex<ChildStdin>>, value: &Value) -> Result<(), String> {
    let mut writer = stdin.lock().map_err(|_| "Codex input stream is unavailable")?;
    serde_json::to_writer(&mut *writer, value).map_err(|e| e.to_string())?;
    writer.write_all(b"\n").and_then(|_| writer.flush()).map_err(|e| format!("Could not write to Codex: {e}"))
}

fn rpc(stdin: &Arc<Mutex<ChildStdin>>, pending: &Pending, next: &AtomicU64, method: &str, params: Value) -> Result<Value, String> {
    let id = next.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel();
    pending.lock().map_err(|_| "RPC state unavailable")?.insert(id, tx);
    if let Err(error) = send_line(stdin, &json!({"id":id,"method":method,"params":params})) {
        pending.lock().ok().and_then(|mut p| p.remove(&id));
        return Err(error);
    }
    let response = rx.recv_timeout(Duration::from_secs(45)).map_err(|_| {
        pending.lock().ok().and_then(|mut p| p.remove(&id));
        format!("Codex request timed out: {method}")
    })?;
    if let Some(error) = response.get("error") {
        return Err(error.get("message").and_then(Value::as_str).unwrap_or("Codex RPC error").to_string());
    }
    Ok(response.get("result").cloned().unwrap_or(Value::Null))
}

#[tauri::command]
fn check_codex_cli() -> CodexStatus {
    match Command::new("codex").arg("--version").output() {
        Ok(output) if output.status.success() => CodexStatus {
            installed: true,
            version: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        },
        _ => CodexStatus { installed: false, version: String::new() },
    }
}

#[tauri::command]
fn start_codex_server(app: AppHandle, state: State<'_, Mutex<Runtime>>) -> Result<Value, String> {
    let mut runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    if let Some(child) = runtime.child.as_mut() {
        if child.try_wait().map_err(|e| e.to_string())?.is_none() {
            return Ok(json!({"running":true,"pid":child.id()}));
        }
        runtime.child = None;
        runtime.stdin = None;
    }

    let mut child = Command::new("codex")
        .args(["app-server", "--listen", "stdio://"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("Could not start Codex App Server: {e}"))?;
    let stdin = Arc::new(Mutex::new(child.stdin.take().ok_or("Could not open Codex input")?));
    let stdout = child.stdout.take().ok_or("Could not open Codex output")?;
    let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
    let reader_pending = pending.clone();
    let app_reader = app.clone();

    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                let _ = app_reader.emit("codex-protocol-warning", json!({"message":"Ignored malformed App Server output"}));
                continue;
            };
            if let Some(id) = message.get("id").and_then(Value::as_u64) {
                if message.get("method").is_some() {
                    let _ = app_reader.emit("codex-approval-request", message);
                } else if let Ok(mut map) = reader_pending.lock() {
                    if let Some(tx) = map.remove(&id) { let _ = tx.send(message); }
                }
            } else {
                let _ = app_reader.emit("codex-event", message);
            }
        }
        let _ = app_reader.emit("codex-server-exited", json!({"message":"Codex App Server stopped"}));
    });

    let next = Arc::new(AtomicU64::new(1));
    let init = rpc(&stdin, &pending, &next, "initialize", json!({
        "clientInfo":{"name":"codex_link","title":"Codex Link","version":"0.3.0"}
    }))?;
    send_line(&stdin, &json!({"method":"initialized","params":{}}))?;

    let pid = child.id();
    runtime.child = Some(child);
    runtime.stdin = Some(stdin);
    runtime.pending = pending;
    runtime.next_id = next;
    Ok(json!({"running":true,"pid":pid,"initialize":init}))
}

#[tauri::command]
fn stop_codex_server(state: State<'_, Mutex<Runtime>>) -> Result<(), String> {
    let mut runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    runtime.stdin = None;
    runtime.pending.lock().ok().map(|mut p| p.clear());
    if let Some(mut child) = runtime.child.take() {
        if child.try_wait().map_err(|e| e.to_string())?.is_none() {
            child.kill().and_then(|_| child.wait()).map_err(|e| format!("Could not stop Codex: {e}"))?;
        }
    }
    Ok(())
}

#[tauri::command]
fn codex_rpc(state: State<'_, Mutex<Runtime>>, method: String, params: Value) -> Result<Value, String> {
    let runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    let stdin = runtime.stdin.as_ref().ok_or("Codex App Server is not connected")?;
    rpc(stdin, &runtime.pending, &runtime.next_id, &method, params)
}

#[tauri::command]
fn respond_approval(state: State<'_, Mutex<Runtime>>, request_id: u64, decision: Value) -> Result<(), String> {
    let runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    let stdin = runtime.stdin.as_ref().ok_or("Codex App Server is not connected")?;
    send_line(stdin, &json!({"id":request_id,"result":decision}))
}

#[tauri::command]
fn choose_workspace(state: State<'_, Mutex<Runtime>>, path: String) -> Result<String, String> {
    let canonical = fs::canonicalize(&path).map_err(|e| format!("Cannot open workspace: {e}"))?;
    if !canonical.is_dir() { return Err("Choose a folder, not a file".into()); }
    state.lock().map_err(|_| "Runtime state unavailable")?.workspace = Some(canonical.clone());
    Ok(canonical.to_string_lossy().to_string())
}

fn workspace_path(runtime: &Runtime, relative: &str) -> Result<PathBuf, String> {
    let root = runtime.workspace.as_ref().ok_or("Select a workspace first")?;
    let candidate = fs::canonicalize(root.join(relative)).map_err(|e| format!("Path unavailable: {e}"))?;
    if !candidate.starts_with(root) { return Err("Access outside the selected workspace is blocked".into()); }
    Ok(candidate)
}

#[derive(Serialize)]
struct FileEntry { name: String, path: String, directory: bool, size: u64 }

#[tauri::command]
fn list_workspace(state: State<'_, Mutex<Runtime>>, relative: Option<String>) -> Result<Vec<FileEntry>, String> {
    let runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    let root = runtime.workspace.as_ref().ok_or("Select a workspace first")?;
    let folder = match relative.as_deref().filter(|s| !s.is_empty()) {
        Some(rel) => workspace_path(&runtime, rel)?,
        None => root.clone(),
    };
    if !folder.is_dir() { return Err("Selected path is not a directory".into()); }
    let mut entries = Vec::new();
    for item in fs::read_dir(&folder).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let path = item.path();
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if metadata.file_type().is_symlink() { continue; }
        let rel = path.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().to_string();
        entries.push(FileEntry {
            name: item.file_name().to_string_lossy().to_string(),
            path: rel,
            directory: metadata.is_dir(),
            size: metadata.len(),
        });
        if entries.len() >= 500 { break; }
    }
    entries.sort_by(|a,b| b.directory.cmp(&a.directory).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

#[tauri::command]
fn read_workspace_file(state: State<'_, Mutex<Runtime>>, relative: String) -> Result<String, String> {
    let runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    let path = workspace_path(&runtime, &relative)?;
    let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;
    if !metadata.is_file() { return Err("Choose a file".into()); }
    if metadata.len() > 1_000_000 { return Err("File is larger than the 1 MB preview limit".into()); }
    fs::read_to_string(path).map_err(|e| format!("File is not readable as UTF-8 text: {e}"))
}

#[tauri::command]
fn workspace_git_diff(state: State<'_, Mutex<Runtime>>) -> Result<String, String> {
    let runtime = state.lock().map_err(|_| "Runtime state unavailable")?;
    let root = runtime.workspace.as_ref().ok_or("Select a workspace first")?;
    let output = Command::new("git").args(["-C", root.to_str().ok_or("Invalid workspace path")?, "--no-pager", "diff", "--no-ext-diff", "--", "."])
        .output().map_err(|e| format!("Could not run git diff: {e}"))?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).to_string()); }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(Runtime::default()))
        .invoke_handler(tauri::generate_handler![
            check_codex_cli, start_codex_server, stop_codex_server, codex_rpc,
            respond_approval, choose_workspace, list_workspace, read_workspace_file,
            workspace_git_diff
        ])
        .run(tauri::generate_context!())
        .expect("error while running Codex Link");
}
