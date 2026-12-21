# Codex Link — agent guidance

- Keep the Linux desktop build lightweight and local-first.
- Use Tauri 2 and Rust for native functionality; keep UI logic in the Vite frontend.
- Integrate Codex through the documented `codex app-server` JSONL-over-stdio protocol. Do not scrape terminal output.
- Do not start a LAN listener by default.
- Never commit API keys, tokens, passwords, or private user data.
- Scope file operations to a workspace explicitly selected by the user.
- Require clear user approval before sensitive actions.
- Do not claim this app can control a particular ChatGPT conversation unless a separate bridge is implemented, configured, and verified.
- Update README.md when setup, architecture, or user-facing capabilities materially change.
- Run `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml` after code changes when the environment supports them.