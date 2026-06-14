# Active Context

## Current Status
Planning complete. Ready to start building. Old project at `/home/thirdeye18/Documents/Internship` has reusable backend code.

## Recent Decisions
- **Tech stack**: Rust (Axum) + React (Vite) + Tailwind + PocketBase + Docker + OpenAI API
- **Thesis focus**: System architecture and integration patterns (Option 1 — programming focused)
- **AI feature**: Upload test file (PDF/txt) → AI parses questions, evaluates difficulty against target grade, suggests replacements
- **Online test taking**: Teacher creates test via file upload → students take it → auto-graded
- **Anti-cheat**: Tab switch detection via `visibilitychange` (warning then auto-submit)
- **Question shuffling**: per-student unique permutation of questions + options
- **No backtracking**: students cannot revise previous answers
- **Cut**: Face cam proctoring
- **Auth**: Custom JWT (jsonwebtoken crate), Rust API validates, PocketBase stores users
- **All API calls go through Rust** (not direct PocketBase from React)
- **Reuse**: old project's layered architecture (routes → handlers → services → repositories → PocketBase client), strip unneeded domains

## Open Questions
- Which specific file types for upload? (PDF + .txt confirmed; .docx maybe?)
- **Thesis title**: "Design and Implementation of a Classroom Management System with LLM-Based Test Quality Evaluation and Online Assessment"

## Build Phases

### Phase 1: Scaffold (~2 days)
- Copy backend from old project, strip to auth + class + enrollment only
- Create root `docker-compose.yml` (PocketBase + Rust API + Vite frontend)
- Create frontend with Vite + React + Tailwind
- Copy old frontend API service, auth context, router pattern

### Phase 2: Core Features (~4 days)
- Auth (register/login/logout/session) — endpoints copied from old project
- Class CRUD (create, join via code, list, delete) — endpoints copied from old project
- Dashboard UI (create dialog, join dialog, class list)

### Phase 3: AI Test Analysis (~7 days)
- PocketBase collections: `tests`, `questions`
- File upload endpoint (`POST /api/tests/upload`) — accepts PDF/txt
- Text extraction (direct read for txt, `pdf-extract` crate for PDF)
- OpenAI API integration (structured prompt → parse response)
- AI evaluation results UI (flags for too easy/hard, accept/replace flow)

### Phase 4: Online Test Taking (~5 days)
- PocketBase collections: `submissions`, `answers`
- Test start/question fetch/answer submit/submit & grade endpoints
- Tab switch detection (frontend, `visibilitychange` event)
- Results page (student sees score, teacher sees roster)

### Phase 5: Thesis Evaluation (~4 days)
- Create sample tests, run AI, collect screenshots
- Lightweight comparison: AI vs quick human review
- Polish loading/error/empty states

## Next Steps (immediate)
1. Set up Docker scaffolding (docker-compose.yml, .env)
2. Copy and strip backend code from old project
3. Scaffold React frontend (Vite + Tailwind)
4. Wire up auth flow end-to-end
5. Wire up class CRUD flow end-to-end

## Known Challenges
- Old project uses MUI (needs full Tailwind rewrite for frontend)
- OpenAI API key must be configured in `.env` for AI feature
- PDF text extraction quality varies with scanned/handwritten content
- Need to ensure Docker networking between three services works
- Old backend has its own `.git/` — avoid conflicts when copying
