# Progress

## Completed
- [x] Initialize project directory and git repo
- [x] Create project documentation files
- [x] Choose tech stack (Rust + React + PocketBase + Docker + OpenAI)

## Phase 1: Scaffold (~2 days) — ✅ Complete
- [x] Copy backend code from old project to `api/`
- [x] Strip extra domains: delete assignment, announcement, attendance, comment, grade, submission handlers/services/repos/models (27 files deleted)
- [x] Keep only: auth + class + enrollment + infra (PocketBase client, JWT)
- [x] Trim `main.rs` router to auth + class routes only
- [x] Trim `config.rs` AppState to only kept services/repos
- [x] Create root `.env` from old project (adjust paths)
- [x] Scaffold `frontend/` with Vite + React + TypeScript + **MUI** (not Tailwind — decided to keep MUI from old project)
- [x] Copy and adapt `services/api.tsx`, `context/AuthContext.tsx`, `router.tsx`, `Header.tsx`, `ClassCard.tsx`, pages (Login, Register, Dashboard) from old project
- [x] Verify backend compiles (`cargo check` — zero errors)
- [x] Verify frontend compiles (`tsc --noEmit` — zero errors)
- [~] No Docker for frontend/backend — only PocketBase runs in Docker (via `api/docker-compose.yml`)
## Phase 2: Core Features (~4 days)
### Backend
- [ ] Confirm auth endpoints work (register, login, GET /api/auth/me)
- [ ] Confirm class endpoints work (create, join, list, delete)
- [ ] Add class update endpoint (edit name/description)
- [ ] Add cascading delete (removing class removes members)

### Frontend
- [ ] Login page (Tailwind rewrite)
- [ ] Register page (Tailwind rewrite)
- [ ] Dashboard page with Create Class dialog + Join Class dialog + class grid
- [ ] ClassCard component (Tailwind rewrite)
- [ ] Header component with user info + logout (Tailwind rewrite)
- [ ] End-to-end test: register → login → create class → join class → delete class

## Phase 3: AI Test Analysis (~7 days)
### Backend
- [ ] Create PocketBase collections: `tests`, `questions`
- [ ] Add Rust models for test and question
- [ ] Add Rust repositories for tests and questions
- [ ] `POST /api/tests/upload` — file upload endpoint (multipart)
- [ ] Text extraction: `.txt` direct read, `.pdf` via `pdf-extract` crate
- [ ] OpenAI integration: HTTP call to GPT-4o-mini with structured prompt
- [ ] Parse OpenAI JSON response into questions
- [ ] Save parsed questions + AI evaluations to PocketBase
- [ ] `GET /api/tests/:id` — fetch test with questions and AI results
- [ ] `PATCH /api/tests/:id/questions/:qid` — accept/dismiss/replace AI suggestion
- [ ] `PATCH /api/tests/:id` — edit test metadata, edit question text

### Frontend
- [ ] File upload page (drag-drop or select file, set target grade/subject)
- [ ] Loading state while AI analyzes
- [ ] AI results page: per-question cards with difficulty badge, reason, suggestion
- [ ] Accept / Dismiss buttons on flagged questions
- [ ] Manual question editing (text, options, correct answer)
- [ ] Test detail page with list of questions

## Phase 4: Online Test Taking (~5 days)
### Backend
- [ ] Create PocketBase collections: `submissions`, `answers`
- [ ] Add Rust models and repositories for submissions and answers
- [ ] `POST /api/tests/:id/start` — create submission, generate per-student shuffle
- [ ] `GET /api/submissions/:id/questions` — fetch questions (shuffled order, shuffled options)
- [ ] `POST /api/submissions/:id/answer` — save answer (reject if already answered)
- [ ] `POST /api/submissions/:id/submit` — grade, set status to submitted, tab-triggered submit
- [ ] Grading logic: map shuffled options back to original correct_answer by value
- [ ] `GET /api/tests/:id/results` — teacher sees student scores
- [ ] `GET /api/submissions/:id/result` — student sees score + correct answers
- [ ] `PATCH /api/tests/:id` — teacher opens/closes test (draft → open → closed)

### Frontend
- [ ] Student test-taking page (one question at a time, next-only navigation)
- [ ] Shuffled question order + shuffled option order display
- [ ] Tab switch detection (warning on first switch, auto-submit on second)
- [ ] Student results page (score, correct/incorrect per question)
- [ ] Teacher test dashboard (publish, view scores per student)
- [ ] End-to-end test: upload → publish → shuffle → answer → grade → results

## Phase 5: Thesis Evaluation (~4 days)
- [ ] Create 2-3 sample test files (mix of easy/appropriate/hard questions)
- [ ] Upload through app, capture screenshots of AI analysis flow
- [ ] Lightweight comparison: manually rate questions, compare with AI ratings
- [ ] Capture screenshots of: upload page, AI results, test taking, results
- [ ] Polish loading states, error handling, empty states
- [ ] Write README with setup instructions
- [ ] Final end-to-end walkthrough

## Blockers
None.

## Evolving Decisions

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-05-29 | Rust (Axum) + React (Vite) + PocketBase + Docker | User is familiar with this stack from a previous project |
| 2026-05-29 | PocketBase manages auth | Built-in register/login/sessions — saves building auth from scratch |
| 2026-05-29 | Join codes: 6-char alphanumeric | Easy to share verbally or write on a board |
| 2026-05-29 | Role system: creator→teacher, joiner→student | Clear ownership model; teachers can promote/demote |
| 2026-05-29 | Custom JWT auth (Rust), all API through Rust | Consistent auth, no direct PocketBase from frontend |
| 2026-05-29 | Tailwind CSS | Quick styling, utility-first, pairs well with React |
| 2026-05-29 | cargo-watch for Rust hot-reload | Faster iteration during development |
| 2026-05-29 | Delete cascades to class_members | No orphan records; matches expected behavior |
| 2026-05-29 | Teachers can edit class details | Needed for real classroom management |
| 2026-06-10 | Thesis focus: architecture & integration (not AI research) | User's strength is full-stack dev, not ML |
| 2026-06-10 | AI feature: file upload → parse → evaluate → suggest replacements | Covers test quality analysis + practical teacher workflow |
| 2026-06-10 | Anti-cheat: tab switch detection, no face cam | Tab detection is ~2 days; face cam breaks timeline |
| 2026-06-10 | Reuse old project backend code (strip extra domains) | Already has auth + class CRUD + layered architecture |
| 2026-06-10 | OpenAI GPT-4o-mini for AI analysis | Cheap ($0.15/1M tokens), handles vision + text |
| 2026-06-10 | Per-student question + option shuffling | Prevents answer-copying, strong anti-cheat for thesis |
| 2026-06-10 | No backtracking in tests | Forces careful answering, simple to implement |
| 2026-06-14 | No Docker for frontend/backend services | Simpler dev workflow; only PocketBase in Docker |
| 2026-06-14 | Keep MUI instead of switching to Tailwind | User prefers MUI; saves rewrite effort |
| 2026-06-14 | No root docker-compose.yml | Only PocketBase needs Docker; frontend/backend run natively |

## Notes
- 30 day deadline: ~22 days coding, ~8 days thesis writing
- Old project at `/home/thirdeye18/Documents/Internship` — reuse backend architecture and code
- Each feature will be built, explained, and verified before moving to the next
