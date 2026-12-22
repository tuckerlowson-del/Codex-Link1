# Codex Link

Codex Link is a local-first Linux desktop companion for Codex, built with Tauri 2, Rust, Vite and vanilla JavaScript. Dev Build V3 adds a real local Codex App Server connection, JSON-RPC initialization, live session events, explicit task handoff, scoped workspace browsing, file previews, Git diff viewing and server-initiated approvals.

## Dev Build V3

- Launches codex app-server --listen stdio:// and performs the JSON-RPC initialize handshake.
- Creates and resumes threads, starts turns, lists sessions and streams App Server notifications.
- Accepts a task brief pasted from ChatGPT and sends it to the active Codex thread.
- Lets the user select a local workspace, browse files and inspect UTF-8 text previews (1 MB limit).
- Displays tracked Git working-tree changes.
- Displays command execution, file-change and permission approval requests and sends decisions back to Codex.
- Uses local stdio and does not open a LAN listener by default.

## ChatGPT integration boundary

Codex Link cannot automatically read a user's active ChatGPT conversation or account session. Dev Build V3 provides an explicit copy/paste handoff from ChatGPT into Codex Link. Automatic account-level handoff requires a separate supported integration, authentication and appropriate product access. The app must not imply that this automatic bridge exists.

## Safety and filesystem scope

- The user selects the workspace folder explicitly.
- File browsing and previews are read-only.
- Canonical path checks block traversal and symlink escapes outside the selected workspace.
- File previews are limited to 1 MB and directory listings to 500 entries.
- Codex command and file-change approvals are forwarded from App Server to the approval centre.
- Codex's own sandbox and approval policy remain authoritative.
- No network listener is exposed by default.

## Technology

- Tauri 2 / Rust native process integration
- Codex App Server JSON-RPC over newline-delimited JSON on stdio
- Vite + vanilla JavaScript
- CSS Liquid Glass interface

## Linux build

Install Node.js/npm, Rust/Cargo and the Linux dependencies required by Tauri 2. See the Tauri Linux prerequisites at https://v2.tauri.app/start/prerequisites/#linux.

Run npm install, then npm run tauri dev.

Create Linux packages with npm run tauri build -- --bundles appimage,deb.

GitHub Actions publishes AppImage and Debian packages to the rolling Latest release:
https://github.com/tuckerlowson-del/Codex-Link1/releases/tag/latest

## Current limitations

- ChatGPT handoff is explicit copy/paste, not automatic account integration.
- Workspace previews are read-only. Codex performs edits through its own App Server tools and approval/sandbox rules.
- Git diff currently displays tracked changes; untracked files are visible in the explorer but are not included in the diff.
- This build targets Linux desktop. Android companion support is not included.

## Project

GitHub: https://github.com/tuckerlowson-del/Codex-Link1
