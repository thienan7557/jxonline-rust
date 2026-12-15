#!/usr/bin/env bash
set -u

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT" || exit 1

cargo build -p gameserver || exit 1

TMP_DIR="$(mktemp -d)"
SERVER_PID=""
cleanup() {
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

DB_PATH="$TMP_DIR/playtest.sqlite"
LOG_PATH="$TMP_DIR/server.stdout"
ERR_PATH="$TMP_DIR/server.stderr"

JX_DEV=1 JX_DB_PATH="$DB_PATH" ./target/debug/gameserver data/server 0 >"$LOG_PATH" 2>"$ERR_PATH" &
SERVER_PID=$!

PORT=""
for _ in $(seq 1 600); do
  if ! kill -0 "$SERVER_PID" 2>/dev/null; then
    echo "playtest: gameserver exited before listening" >&2
    cat "$LOG_PATH" >&2
    cat "$ERR_PATH" >&2
    exit 1
  fi
  if [ -s "$LOG_PATH" ]; then
    LINE="$(grep -m1 '^listening ' "$LOG_PATH" || true)"
    if [ -n "$LINE" ]; then
      PORT="${LINE##*:}"
      break
    fi
  fi
  sleep 0.1
done

if [ -z "$PORT" ]; then
  echo "playtest: gameserver did not report its listening port" >&2
  cat "$LOG_PATH" >&2
  cat "$ERR_PATH" >&2
  exit 1
fi

python3 scripts/playtest/smoke.py 127.0.0.1 "$PORT" "$ROOT"
RC=$?
exit "$RC"
