#!/usr/bin/env bash
set -euo pipefail

ACTION="${1:-status}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PID_DIR="$ROOT_DIR/.pids"
LOG_DIR="$ROOT_DIR/logs"
DATA_DIR="$ROOT_DIR/data"

[ -f "$ROOT_DIR/.env" ] && set -a && source "$ROOT_DIR/.env" && set +a
API_HOST="${API_HOST:-127.0.0.1}"
API_PORT="${API_PORT:-8100}"
FRONTEND_PORT="${FRONTEND_PORT:-3100}"

case "$ACTION" in
  setup)
    mkdir -p "$PID_DIR" "$LOG_DIR" "$DATA_DIR"
    [ -f "$ROOT_DIR/.env" ] || cp "$ROOT_DIR/.env.example" "$ROOT_DIR/.env"
    (cd "$ROOT_DIR" && cargo build --bin aegis-api)
    if [ -f "$ROOT_DIR/apps/dashboard/package.json" ]; then
      (cd "$ROOT_DIR/apps/dashboard" && npm install)
    fi
    echo "Setup complete."
    ;;
  start)
    mkdir -p "$PID_DIR" "$LOG_DIR" "$DATA_DIR"
    if [ ! -f "$PID_DIR/api.pid" ] || ! kill -0 "$(cat "$PID_DIR/api.pid")" 2>/dev/null; then
      (cd "$ROOT_DIR" && ./target/debug/aegis-api >"$LOG_DIR/api.out.log" 2>"$LOG_DIR/api.err.log" & echo $! >"$PID_DIR/api.pid")
      for _ in $(seq 1 30); do
        sleep 0.5
        if curl -fsS "http://${API_HOST}:${API_PORT}/ready" >/dev/null 2>&1; then
          echo "Rust API READY: http://${API_HOST}:${API_PORT}"
          break
        fi
      done
    fi
    if [ -f "$ROOT_DIR/apps/dashboard/package.json" ]; then
      if [ ! -f "$PID_DIR/dashboard.pid" ] || ! kill -0 "$(cat "$PID_DIR/dashboard.pid")" 2>/dev/null; then
        (cd "$ROOT_DIR/apps/dashboard" && npm run dev -- -p "$FRONTEND_PORT" -H 127.0.0.1 >"$LOG_DIR/dashboard.out.log" 2>"$LOG_DIR/dashboard.err.log" & echo $! >"$PID_DIR/dashboard.pid")
        echo "Dashboard started: http://127.0.0.1:${FRONTEND_PORT}"
      fi
    fi
    ;;
  stop)
    for svc in dashboard api; do
      if [ -f "$PID_DIR/$svc.pid" ]; then
        kill "$(cat "$PID_DIR/$svc.pid")" 2>/dev/null || true
        rm -f "$PID_DIR/$svc.pid"
      fi
    done
    echo "Stopped tracked services."
    ;;
  restart)
    "$0" stop && "$0" start
    ;;
  status)
    for svc in api dashboard; do
      if [ -f "$PID_DIR/$svc.pid" ] && kill -0 "$(cat "$PID_DIR/$svc.pid")" 2>/dev/null; then
        echo "$svc: RUNNING (PID $(cat "$PID_DIR/$svc.pid"))"
      else
        echo "$svc: STOPPED"
      fi
    done
    ;;
  logs)
    tail -n 30 "$LOG_DIR"/*.log 2>/dev/null || echo "No logs yet."
    ;;
  health-check)
    curl -fsS "http://${API_HOST}:${API_PORT}/api/v1/system/health"
    ;;
  *)
    echo "Usage: $0 {setup|start|stop|restart|status|logs|health-check}"
    exit 1
    ;;
esac
