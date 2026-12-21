import "./styles.css";
import { invoke } from "@tauri-apps/api/core";

const $ = (id) => document.getElementById(id);
let toastTimer;
function toast(message) {
  const el = $("toast");
  el.textContent = message;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 3200);
}
function setView(view) {
  const names = { overview: "Overview", projects: "Projects", sessions: "Sessions", activity: "Activity", settings: "Settings" };
  document.querySelectorAll(".nav-item[data-view]").forEach((el) => el.classList.toggle("active", el.dataset.view === view));
  $("page-title").textContent = names[view] || "Overview";
  if (view !== "overview") toast(names[view] + " is on the roadmap for the next milestone.");
}
document.querySelectorAll(".nav-item[data-view]").forEach((el) => el.addEventListener("click", () => setView(el.dataset.view)));
$("projects-btn").addEventListener("click", () => setView("projects"));

async function checkCodex() {
  $("connect-btn").disabled = true;
  $("connect-btn").textContent = "Checking…";
  try {
    const result = await invoke("check_codex_cli");
    $("codex-status").textContent = result.installed ? "Installed" : "Not found";
    $("codex-version").textContent = result.version || "Install Codex CLI and retry";
    $("runtime-label").textContent = result.installed ? "Codex CLI detected" : "CLI not detected";
    $("last-check").textContent = "Checked just now";
    toast(result.installed ? "Codex CLI detected. App Server integration is the next step." : "Codex CLI was not found in PATH.");
  } catch (error) {
    $("codex-status").textContent = "Unavailable";
    $("codex-version").textContent = String(error);
    toast("Could not check Codex CLI: " + error);
  } finally {
    $("connect-btn").disabled = false;
    $("connect-btn").innerHTML = 'Check Codex CLI <span>↗</span>';
  }
}
$("connect-btn").addEventListener("click", checkCodex);
checkCodex();
