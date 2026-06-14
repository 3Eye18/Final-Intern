# Tech Context

## Technologies

### Backend
- **Rust** with Axum 0.7 — HTTP API server
- PocketBase handles auth and database; Rust serves custom API endpoints
- Reuses layered architecture from old project: routes → handlers → services → repositories → PocketBase client

### Frontend
- **React** with Vite — single-page application
- **Tailwind CSS** — utility-first styling
- React Router v6 — client-side navigation
- Tab switch detection via `visibilitychange` event (anti-cheat)

### Database & Auth
- **PocketBase** — SQLite database, auto-generated REST API, built-in auth (register/login/sessions)
- Custom JWT generation (jsonwebtoken crate) for Rust API auth

### AI Integration
- **OpenAI GPT-4o-mini** — test file analysis (text extraction + LLM evaluation)
- Rust calls OpenAI REST API via `reqwest` with a structured prompt
- File parsing: text files (direct), PDFs (`pdf-extract` crate)

### Containerization
- **Docker** + Docker Compose — three services: Rust API, Vite dev server (frontend), PocketBase

## Development Setup
- Rust toolchain (rustup, cargo)
- Node.js 18+ and npm/pnpm
- Docker and Docker Compose
- Git for version control
- OpenAI API key (set in `.env`)

## Constraints
- No cloud services required beyond optional OpenAI API
- OpenAI API key needed for AI feature (free $5 credit on signup)
- Must run locally with `docker compose up`
- PocketBase runs embedded in a container — no separate database server needed
