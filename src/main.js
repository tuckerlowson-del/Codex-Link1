import "./styles.css";
import { invoke } from "@tauri-apps/api/core";

const $ = (id) => document.getElementById(id);
const storageKey = "codex-link-workspace-v2";
const defaults = { tasks: [], projects: [], activity: [], reduceMotion: false, reduceGlass: false };
let state = loadState();
let toastTimer;

function loadState() {
  try { return { ...defaults, ...JSON.parse(localStorage.getItem(storageKey) || "{}") }; }
  catch { return { ...defaults }; }
}
function save() {
  localStorage.setItem(storageKey, JSON.stringify(state));
  render();
}
function log(message, kind = "info") {
  state.activity.unshift({ id: crypto.randomUUID(), message, kind, time: new Date().toISOString() });
  state.activity = state.activity.slice(0, 80);
  localStorage.setItem(storageKey, JSON.stringify(state));
}
function toast(message) {
  const el = $("toast");
  el.textContent = message;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 2800);
}
const escapeHtml = (value) => String(value).replace(/[&<>"']/g, (c) => ({ "&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;" }[c]));
const dateLabel = (value) => new Date(value).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });

function setView(view) {
  const titles = { overview:"Overview", tasks:"Task inbox", projects:"Projects", sessions:"Sessions", activity:"Activity", approvals:"Approvals", changes:"File changes", settings:"Settings" };
  document.querySelectorAll(".view").forEach((el) => el.classList.toggle("active", el.id === "view-" + view));
  document.querySelectorAll(".nav-item[data-view]").forEach((el) => el.classList.toggle("active", el.dataset.view === view));
  $("page-title").textContent = titles[view] || "Overview";
}
document.querySelectorAll("[data-view]").forEach((el) => el.addEventListener("click", () => setView(el.dataset.view)));
document.querySelectorAll("[data-goto]").forEach((el) => el.addEventListener("click", () => setView(el.dataset.goto)));
document.querySelectorAll("[data-close]").forEach((el) => el.addEventListener("click", () => $(el.dataset.close).close()));

function render() {
  const open = state.tasks.filter((t) => !t.done);
  $("task-count").textContent = open.length;
  $("approval-count").textContent = "0";
  $("open-task-stat").textContent = open.length;
  $("project-stat").textContent = state.projects.length;
  $("recent-tasks").innerHTML = state.tasks.length ? state.tasks.slice(0, 4).map(taskRow).join("") : "No tasks yet. Create one to start organising your work.";
  $("task-list").innerHTML = state.tasks.length ? state.tasks.map(taskRow).join("") : '<div class="empty-state liquid">Your inbox is clear. Add a task to start planning.</div>';
  $("project-list").innerHTML = state.projects.length ? state.projects.map((p) => `<article class="project-card liquid"><div class="project-symbol">▦</div><div class="project-copy"><b>${escapeHtml(p.name)}</b><small title="${escapeHtml(p.path)}">${escapeHtml(p.path)}</small></div><button class="icon-button remove-project" data-id="${p.id}" title="Remove project">×</button></article>`).join("") : '<div class="empty-state liquid">No projects saved yet. Add a local folder path to get started.</div>';
  $("activity-list").innerHTML = state.activity.length ? state.activity.map((a) => `<article class="activity-row liquid"><span class="activity-mark">${a.kind === "success" ? "✓" : "·"}</span><div><b>${escapeHtml(a.message)}</b><small>${dateLabel(a.time)}</small></div></article>`).join("") : '<div class="empty-state liquid">Activity will appear here as you use Codex Link.</div>';
  document.querySelectorAll(".task-toggle").forEach((el) => el.addEventListener("click", () => {
    const task = state.tasks.find((t) => t.id === el.dataset.id);
    if (!task) return;
    task.done = !task.done; log((task.done ? "Completed: " : "Reopened: ") + task.title, task.done ? "success" : "info"); save();
  }));
  document.querySelectorAll(".task-delete").forEach((el) => el.addEventListener("click", () => {
    state.tasks = state.tasks.filter((t) => t.id !== el.dataset.id); log("Removed a task from the inbox."); save();
  }));
  document.querySelectorAll(".remove-project").forEach((el) => el.addEventListener("click", () => {
    state.projects = state.projects.filter((p) => p.id !== el.dataset.id); log("Removed a saved project."); save();
  }));
}
function taskRow(t) {
  return `<article class="task-row liquid ${t.done ? "is-done" : ""}"><button class="task-toggle" data-id="${t.id}" aria-label="Toggle task">${t.done ? "✓" : ""}</button><div class="task-copy"><b>${escapeHtml(t.title)}</b>${t.details ? `<p>${escapeHtml(t.details)}</p>` : ""}<small>Added ${dateLabel(t.created)}</small></div><span class="task-state">${t.done ? "DONE" : "INBOX"}</span><button class="icon-button task-delete" data-id="${t.id}" title="Delete task">×</button></article>`;
}
function openDialog(id) { $(id).showModal(); }
$("new-task-btn").addEventListener("click", () => openDialog("task-dialog"));
$("add-task").addEventListener("click", () => openDialog("task-dialog"));
$("add-project").addEventListener("click", () => openDialog("project-dialog"));
$("task-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const title = $("task-title").value.trim();
  if (!title) return;
  state.tasks.unshift({ id: crypto.randomUUID(), title, details: $("task-details").value.trim(), created: new Date().toISOString(), done: false });
  log("Added task: " + title, "success"); save(); $("task-form").reset(); $("task-dialog").close(); toast("Task added to your inbox.");
});
$("project-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const name = $("project-name").value.trim(), path = $("project-path").value.trim();
  if (!name || !path.startsWith("/")) { toast("Enter a project name and an absolute Linux folder path."); return; }
  if (state.projects.some((p) => p.path === path)) { toast("That folder is already saved."); return; }
  state.projects.push({ id: crypto.randomUUID(), name, path });
  log("Saved project: " + name, "success"); save(); $("project-form").reset(); $("project-dialog").close(); toast("Project saved.");
});
$("clear-activity").addEventListener("click", () => { state.activity = []; save(); toast("Activity history cleared."); });

let serverRunning = false;
async function checkCodex() {
  try {
    const result = await invoke("check_codex_cli");
    $("codex-status").textContent = result.installed ? "Installed" : "Not found";
    $("codex-version").textContent = result.version || "Install Codex CLI and retry";
    $("runtime-label").textContent = result.installed ? "CLI detected" : "CLI not detected";
    $("health-cli").textContent = result.installed ? "Detected" : "Not found";
    $("settings-cli").textContent = result.version || "Codex CLI not detected.";
    $("runtime-dot").classList.toggle("online", result.installed);
    $("last-check").textContent = "Checked " + new Date().toLocaleTimeString([], { hour:"2-digit", minute:"2-digit" });
  } catch (error) {
    $("codex-status").textContent = "Unavailable";
    $("codex-version").textContent = String(error);
    $("runtime-label").textContent = "Runtime unavailable";
    $("health-cli").textContent = "Unavailable";
  }
}
async function toggleServer() {
  const button = $("server-toggle");
  button.disabled = true;
  try {
    if (!serverRunning) {
      const result = await invoke("start_codex_server");
      serverRunning = true;
      $("server-status").textContent = "Running";
      $("health-server").textContent = "Process running";
      $("session-title").textContent = "App Server process started";
      $("session-description").textContent = "Codex App Server is running locally. Session protocol support is still being integrated.";
      $("session-process").textContent = result;
      $("session-icon").classList.add("running");
      button.textContent = "Stop App Server";
      log("Started local Codex App Server process.", "success");
      toast("Codex App Server started.");
    } else {
      await invoke("stop_codex_server");
      serverRunning = false;
      $("server-status").textContent = "Not started";
      $("health-server").textContent = "Not connected";
      $("session-title").textContent = "App Server is stopped";
      $("session-description").textContent = "Start the local process to prepare for session management.";
      $("session-process").textContent = "Not running";
      $("session-icon").classList.remove("running");
      button.textContent = "Start App Server";
      log("Stopped local Codex App Server process.", "success");
      toast("Codex App Server stopped.");
    }
    render();
  } catch (error) { toast("App Server error: " + error); }
  finally { button.disabled = false; }
}
$("server-toggle").addEventListener("click", toggleServer);
$("recheck-cli").addEventListener("click", async () => { await checkCodex(); toast("Codex CLI check complete."); });
$("reduce-motion").checked = state.reduceMotion;
$("reduce-glass").checked = state.reduceGlass;
function applyPreferences() {
  document.body.classList.toggle("reduce-motion", state.reduceMotion);
  document.body.classList.toggle("reduce-glass", state.reduceGlass);
}
$("reduce-motion").addEventListener("change", (e) => { state.reduceMotion = e.target.checked; save(); applyPreferences(); });
$("reduce-glass").addEventListener("change", (e) => { state.reduceGlass = e.target.checked; save(); applyPreferences(); });

render();
applyPreferences();
checkCodex();
