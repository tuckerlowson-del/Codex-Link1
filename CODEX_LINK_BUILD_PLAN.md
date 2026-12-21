# Codex Link — implementation plan

## Current milestone: Linux desktop foundation

- [x] Public GitHub repository
- [x] Project README and architecture boundaries
- [x] Tauri 2 + Vite scaffold
- [x] Glass-style overview dashboard
- [x] Native command to detect the Codex CLI
- [ ] Build and test on Linux Mint
- [ ] Add workspace folder selection with explicit scope

## Next: Codex App Server

Use the official app-server interface. The default transport is stdio with newline-delimited JSON messages. The Rust side should own the child process and its stdin/stdout pipes; the frontend should receive typed events through Tauri events.

1. Start `codex app-server --listen stdio://` as a child process.
2. Send the documented initialization request and then the initialized notification.
3. Maintain request IDs and correlate responses.
4. Parse each stdout line as a protocol message; keep stderr separate for diagnostics.
5. Stream notifications to the frontend.
6. Handle process exit, restart, cancellation, and malformed messages without hanging the UI.

Reference: https://learn.chatgpt.com/docs/app-server

## Safety and privacy

- Keep the process local; do not expose network ports by default.
- Do not put secrets in frontend code or logs.
- Limit filesystem access to the chosen workspace.
- Present approvals clearly before sensitive operations.
- Treat tool output and workspace files as untrusted data.

## Later milestones

- Project browser and read-only code viewer
- Session list, event timeline, and diffs
- Approval center and task controls
- Opt-in ChatGPT bridge with explicit authentication and documented limitations
- Android companion after secure pairing design and Linux desktop stability
