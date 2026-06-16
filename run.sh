#!/usr/bin/env bash
set -e

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"

# Color config
CYAN='\033[36m'
GREEN='\033[32m'
YELLOW='\033[33m'
RED='\033[31m'
RESET='\033[0m'

# Label a service's output with a colored tag
label() {
  local tag="$1" color="$2"
  awk -v tag="$tag" -v col="$color" -v rst="$RESET" \
    '{ print col "[" tag "]" rst " " $0; fflush() }'
}

# Track all background PIDs so cleanup can kill them
ALL_PIDS=()

cleanup() {
  echo ""
  echo "Shutting down all services..."
  # Stop DB container
  docker compose -f "$ROOT_DIR/backend/docker-compose.yml" down 2>/dev/null || true
  # Kill background processes
  for pid in "${ALL_PIDS[@]}"; do
    kill "$pid" 2>/dev/null || true
  done
  wait "${ALL_PIDS[@]}" 2>/dev/null || true
  echo "All services stopped."
}
trap cleanup EXIT INT TERM

# Helper: launch a service with labeled output and track its PID
launch() {
  local tag="$1" color="$2"
  shift 2
  # Run the command, pipe through label, and capture the awk PID
  ("$@" 2>&1 | label "$tag" "$color") &
  ALL_PIDS+=($!)
}

# 1. Database — stream logs with a cyan [DB] prefix
echo "Starting PocketBase..."
launch "DB" "$CYAN" \
  docker compose -f "$ROOT_DIR/backend/docker-compose.yml" up --no-color

# 2. Backend
echo "Starting backend..."
launch "API" "$GREEN" \
  cargo run --manifest-path "$ROOT_DIR/backend/Cargo.toml"

# Wait a moment for backend to start
sleep 3

# 3. Frontend
echo "Starting frontend..."
launch "UI" "$YELLOW" \
  npm --prefix "$ROOT_DIR/frontend" run dev

echo ""
echo "  • PocketBase → http://localhost:3253"
echo "  • Backend    → http://localhost:3000"
echo "  • Frontend   → http://localhost:5173"
echo ""

# Health check — pings each service until ready
(
  DB_OK=false; API_OK=false; UI_OK=false
  while ! ($DB_OK && $API_OK && $UI_OK); do
    if ! $DB_OK && curl -sf http://localhost:3253/_/ >/dev/null 2>&1; then
      printf "${CYAN}[DB]${RESET} PocketBase ready at http://localhost:3253\n"
      DB_OK=true
    fi
    if ! $API_OK && curl -sf http://localhost:3000 >/dev/null 2>&1; then
      printf "${GREEN}[API]${RESET} Backend ready at http://localhost:3000\n"
      API_OK=true
    fi
    if ! $UI_OK && curl -sf http://localhost:5173 >/dev/null 2>&1; then
      printf "${YELLOW}[UI]${RESET} Frontend ready at http://localhost:5173\n"
      UI_OK=true
    fi
    sleep 2
  done
  printf "\n${GREEN}All services are up. Press Ctrl+C to stop.${RESET}\n"
) &
ALL_PIDS+=($!)

wait
