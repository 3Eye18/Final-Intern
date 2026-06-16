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
- [x] No Docker for frontend/backend — only PocketBase runs in Docker (via `backend/docker-compose.yml`)

## Phase 2: Core Features (~4 days)
### Day 1 Progress (Database & Backend Verification — started, not complete)

**Infrastructure:**
- [x] Root `.env` now has single-source-of-truth env vars
- [x] `backend/docker-compose.yml` uses `env_file: ../.env` to read root `.env`
- [x] Env vars renamed: `POCKETBASE_ADMIN_*` → `PB_ADMIN_*`; PocketBase-native `EMAIL`/`ADMIN_PASSWORD` added
- [x] PocketBase v0.39.3 running on port 3253
- [x] Superuser created: ngvu182002@gmail.com
- [x] `classes` PocketBase collection created (fields: name, description, subject, classCode)

**Backend Auth:**
- [x] Rust backend compiles and starts on port 3000
- [x] Fixed `POST /api/auth/register` — create response parsing (PocketBase v0.39 returns record directly, not wrapped in `record`)
- [x] `POST /api/auth/login` — working
- [x] `GET /api/auth/me` — working

**Backend Class CRUD:**
- [x] Recreated `enrollments` collection with `text`/`bool` types (was `relation`/`select` with broken refs)
- [x] Fixed `created`/`updated` deserialization (made `Option<String>` for PocketBase v0.39 compat)
- [x] Class creation verified (creates class + enrollment atomically)
- [x] Class join/list/get/update/delete/leave all verified via API
- [x] Cascading delete verified (class deletion removes all enrollments)

**Frontend:**
- [x] Added `deleteClass` / `updateClass` / `getClassById` to `api.tsx`
- [x] Created `ClassDetail.tsx` page with class info, members list, edit dialog, delete confirmation
- [x] Updated `ClassCard.tsx` to navigate to `/classes/:id` on click
- [x] Updated `router.tsx` with `/classes/:id` route (protected)
- [x] Frontend compiles with zero TS errors (`tsc --noEmit`)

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

## Current Blockers
- Enrollments collection schema in PocketBase has malformed select field values and broken relation constraints — needs to be recreated with correct JSON schema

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
| 2026-06-15 | PocketBase v0.39 uses `fields` not `schema` for collection creation | API change in newer PocketBase |
| 2026-06-15 | Relation/select field creation requires SQLite injection | PocketBase v0.39 admin API rejects relation/select field definitions via JSON |
| 2026-06-15 | Base collections need `listRule`/`viewRule` set to `""` | Superuser auth still requires permissive rules in v0.39 for full record data |

## Notes
- 30 day deadline: ~22 days coding, ~8 days thesis writing
- Old project at `/home/thirdeye18/Documents/Internship` — reuse backend architecture and code
- Each feature will be built, explained, and verified before moving to the next
