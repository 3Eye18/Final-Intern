# AGENTS.md — Classroom Management Web App

## Repository State
Planning complete. Ready to build. Old project at `/home/thirdeye18/Documents/Internship` has reusable backend code.

## Key Files
- `projectbrief.md` — overall goals and v1 scope
- `activeContext.md` — current task, open questions, next steps
- `progress.md` — feature completion tracker
- `systemPatterns.md` — architecture, data flow, DB schema

## Tech Stack
- **Rust** (Axum) — custom API server for class CRUD
- **React** (Vite) — SPA frontend
- **PocketBase** — database + built-in auth (register, login, sessions)
- **OpenAI GPT-4o-mini** — test file analysis
- **Docker Compose** — orchestrates all three services

## Reuse Strategy
Backend code is copied from old project at `/home/thirdeye18/Documents/Internship`:
- Keep: routes/handlers/services/repositories for auth + class + enrollment
- Strip: assignment, announcement, attendance, comment, grade
- Keep: infra (PocketBase client + JWT)
- Frontend: rewrite with Tailwind (old project uses MUI)

## Build Phases (22 coding days + 8 thesis days)
1. **Scaffold** (~2d) — Docker, stripped backend, Vite+Tailwind frontend
2. **Core Features** (~4d) — Auth + Class CRUD end-to-end
3. **AI Test Analysis** (~7d) — File upload → AI evaluation → review UI
4. **Online Test Taking** (~5d) — Take tests → auto-grade → tab detection
5. **Thesis Evaluation** (~4d) — Sample data, screenshots, polish

## Rules for Agents
1. **Read `activeContext.md` first** — it always reflects the current task and open questions.
2. **Update `progress.md`** when marking features complete.
3. **Update `activeContext.md`** when starting/ending a task, noting open questions and next steps.
4. **Explain each step** — the user is a beginner learning web development. Assume no prior knowledge of the stack being used.
5. **Commit after each working feature**, not after every file change.
6. **Old project PATH**: `/home/thirdeye18/Documents/Internship` — reference for reusable code
7. **Thesis focus**: system architecture & integration patterns (not AI research)
8. **Prefer editing existing files** over creating new ones — only create files when necessary.
9. **Always run the linter** after making changes (find the right command via README or `package.json`).
10. **Ask before deleting files** or making breaking changes.
11. **When unsure about scope, do less and confirm** — don't over-engineer.
12. **Security**: never log secrets, hardcode credentials, commit `.env` files, or disable SSL verification. Secrets go in environment variables only.
13. **Single source of truth**: Root `.env` is the only env file. Root `.gitignore` is the only gitignore. No subdirectory has its own `.env`, `.env.example`, or `.gitignore`.
14. **Add doc comments to every function** — every Rust function/struct/enum impl must have a `///` doc comment explaining its purpose. Every React component, hook, and helper function must have a `//` comment. Use Go-style brevity: one line describing what it does, not how.
