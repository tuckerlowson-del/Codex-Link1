# Codex Link

A lightweight, glass-style desktop companion for working with Codex on Linux. The first milestone targets Linux Mint and other Linux desktops; an Android companion is planned for a later release.

> **Status:** early development scaffold. The UI and project structure are being established first. The live Codex App Server connection, approvals, file operations, and ChatGPT bridge are not yet implemented.

## Goals

- Provide a focused desktop workspace for Codex sessions.
- Connect to the official `codex app-server` process over local standard input/output (stdio), rather than scraping terminal text.
- Stream session events and show task/activity state.
- Keep workspace access explicit and require approval for sensitive actions.
- Keep the app local-first; do not expose a network listener by default.
- Plan an Android companion after the Linux desktop foundation is stable.

## Important integration boundary

The Codex App Server can manage local Codex sessions. It does **not** automatically connect this app to a particular ChatGPT conversation. A separate, explicitly configured bridge or supported API integration will be needed for that capability. Codex Link must never claim that a ChatGPT chat can control a local CLI unless that bridge is actually configured and working.

## Planned milestones

1. **Foundation:** Tauri 2 + Vite UI, glass dashboard, project navigation, lightweight shell.
2. **Codex connection:** spawn `codex app-server`, perform the JSON-RPC initialization handshake, parse newline-delimited JSON messages, and surface notifications.
3. **Workspace:** project selection, file tree, read-only code viewer, diffs, and task history.
4. **Safe actions:** explicit approval UI, scoped workspace permissions, and clear command/action logs.
5. **ChatGPT bridge:** separate opt-in integration with documented authentication and clear limits.
6. **Android companion:** remote companion only after a secure pairing and transport design is reviewed.

## Tech stack

- Tauri 2 (desktop shell)
- Rust (native process and filesystem integration)
- Vite + vanilla JavaScript (frontend)
- CSS glassmorphism UI

## Linux development prerequisites

Install Node.js/npm, Rust/Cargo, and the Linux packages required by Tauri 2. On Debian/Ubuntu-based systems, the package list is documented in the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/#linux).

Check your tools:

```bash
node --version
npm --version
rustc --version
cargo --version
```

Install frontend dependencies and start the desktop development build:

```bash
npm install
npm run tauri dev
```

If you are using Linux Mint, open a terminal in the cloned repository directory before running these commands.

## Project layout

```text
codex-link/
├── index.html
├── package.json
├── vite.config.js
├── src/
│   ├── main.js
│   └── styles.css
└── src-tauri/
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    └── src/
        ├── lib.rs
        └── main.rs
```

## Current limitations

- The initial dashboard is a UI foundation, not a finished Codex client.
- The Connect control is not a working App Server connection until the Rust process manager and JSON-RPC client are implemented.
- No ChatGPT conversation bridge is included yet.
- No Android app is included in this Linux-first milestone.

## Security principles

- Spawn the Codex process locally over stdio; do not open a LAN port by default.
- Never place API keys or other secrets in frontend code, logs, or committed files.
- Restrict filesystem operations to a user-selected workspace.
- Ask for explicit approval before sensitive operations.
- Treat all model- and tool-provided content as untrusted input.

## License

License to be selected before the first public release.
