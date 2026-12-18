# Samarium Browser — Workspace Guide (Gemini / Antigravity)

Follow all project rules and architecture conventions in [AGENTS.md](AGENTS.md) and consult [PROJECT_INDEX.md](PROJECT_INDEX.md) before modifying code.

Key reminders for every session:
- **Build fast on local SSD:** `.cargo/config.toml` directs Cargo artifacts to `C:/Users/Farid/AppData/Local/aether-target`.
- **Verify before releasing:** Always run `cargo test --workspace` (12+ unit tests, 0 warnings) and `cargo build --release -p browser-app`.
- **Keep releases incremental & push only on explicit request:** Bump semantic version (`v1.x.y`), preserve all older `dist/*` folders and GitHub Releases, log technical changes in `WORKLOG.md`, and **only push to GitHub when the user explicitly says "push"**.
- **No chat logs in Git:** Never upload conversation transcripts or user messages to GitHub.
- **Use workspace skills:** Load the matching skill in `.agents/skills/` (`aether-build-release`, `aether-ui-development`, `aether-mcp-integration`, `aether-engine-debugging`) when working in those areas.
