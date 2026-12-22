# Codex Link — Dev Build V3

## Included in this build

- Tauri 2 + Vite desktop foundation and Liquid Glass UI
- Codex CLI detection
- Local Codex App Server process manager over stdio
- JSON-RPC initialize handshake and request/response correlation
- Thread creation, resume, listing and turn start
- App Server notification streaming to the frontend
- ChatGPT task handoff through explicit copy/paste
- Explicit workspace selection and scoped file browsing
- Read-only UTF-8 file previews with a 1 MB limit
- Tracked Git working-tree diff viewer
- Server-initiated command, file-change and permission approval UI
- Local-only transport; no default LAN listener
- Version 0.3.0

## Boundaries

The app cannot read the active ChatGPT account conversation automatically. Automatic account-level handoff requires a separate supported integration and authentication; this build intentionally uses explicit paste/copy.

Workspace browsing is read-only. Codex file and command operations are governed by the App Server sandbox and approval policy. The approval UI does not replace Codex's own security controls.

## Verification

GitHub Actions is the Linux build check for this commit. Test on Linux Mint with a locally installed Codex CLI before calling the release fully verified.
