# jxonline-rust

[![CI](https://github.com/thienan7557/jxonline-rewrite/actions/workflows/ci.yml/badge.svg)](https://github.com/thienan7557/jxonline-rewrite/actions/workflows/ci.yml)

A Rust reimplementation of **JX Online (Sword Heroes Fate / Võ Lâm Truyền Kỳ)** — including archive/asset decoders, a TCP game server with embedded Lua scripting, and a Bevy-based client.

## Workspace Layout

### Libraries (`crates/`)
- **`jx-pak`** — Reads Kingsoft XPack (`.pak`) archives, virtual path ID hashing, and UCL decompression.
- **`jx-data`** — Loads loose-disk JX data trees (INI, TAB tables, GBK text decoding, region obstacles, and VFS lookups).
- **`jx-spr`** — Decodes Kingsoft `.spr` sprite files into RGBA frames.

### Binaries (`bins/`)
- **`gameserver`** — 18 Hz tick TCP game server loading world/region data, obstacle grids, player tables, NPCs, combat, and NPC dialog/formula scripts via Lua 5.4 (with a Lua 4 compatibility prelude).
- **`client`** — Bevy 0.20 client featuring an INI-driven login screen, multithreaded region streaming, click/hold movement with obstacle collision, layered player & NPC sprite animations, Wuxia-styled HUD and NPC dialogs, and BGM/SFX audio playback.
- **`pak-unpack`** — Extracts a single virtual path from JX `.pak` archives.
- **`pak-export`** — Bulk-exports required server/client tables, maps, sprites, ground tiles, NPC/player assets, and audio into `data/`.

## Prerequisites

- Rust toolchain (edition 2021)
- Extracted game data under `data/server` and `data/client`
- **Runtime shared libraries (Linux, loaded via `dlopen` — no dev headers / `pkg-config` needed):**
  - `gameserver`: `liblua5.4.so.0` (Linux) / `liblua.5.4.dylib` (macOS, Homebrew `lua@5.4`); override with env `JX_LUA_LIB`
  - `client`: `libwayland-client` and `libpulse-simple.so.0` (falls back to `libasound.so.2`)

> Note: The root `Cargo.toml` sets `[profile.dev.package."*"] opt-level = 2` so Bevy dependencies run at playable speeds during development while keeping workspace crates debuggable.

## Quick Start

### 1. Start the Game Server

```bash
cargo run -p gameserver -- [data/server] [port]
```

Defaults to `data/server` on port `6666`.

Accounts and characters persist in SQLite (`data/server.sqlite` by default; set `JX_DB_PATH` to override).
New accounts use `register <account> <password>`, then `login`, `createchar`, and `selectchar`.

Back up an existing database before upgrading. Startup migrates SQLite schema v1/v2 to v3 in a transaction.
Older characters start with an empty faction because the previous schema did not record membership.
If a character cannot be decoded, the server refuses to load it and preserves the stored data for recovery.

Only one session can play a character on an account at a time. `logout` ends authentication.
On `fail save_failed`, resolve the database error before retrying the action or disconnecting.
The server retries pending combat rewards and disconnected snapshots in memory while running.
Keep it running until storage has recovered. A restart discards unsaved retries.

### 2. Start the Client

```bash
cargo run -p client -- [data/client] [host:port]
```

Optional environment variables:
- `JX_AUTOLOGIN=acct:pass` — Automatically log in on startup.
- `JX_SHOT=file.png` — Capture a screenshot and exit.

### macOS app

```bash
./packaging/macos/build_app.sh              # release build + self-contained bundle in dist/JXOnline.app
LINK_DATA=1 ./packaging/macos/build_app.sh  # development: symlink data/client instead of copying it
SKIP_BUILD=1 ./packaging/macos/build_app.sh # reuse an existing target/{release,debug}/client binary
```

The bundle is ad-hoc signed for local use only (no Developer ID notarization yet). Built locally it carries no quarantine attribute, so it opens normally; only if the file gains a quarantine flag (for example downloaded or copied from another machine) will Gatekeeper require a right-click → **Open** on first launch. With `LINK_DATA=1` the data symlink is absolute, so the bundle only works in place on this machine — moving it breaks the link (rebuild in the default copy mode to take it elsewhere). There is no app icon yet.

On macOS, function keys F1–F12 need the **Fn** key held down (Mission Control claims F3/F4 by default). For development, `JX_WINDOW=1280x720` sets the window size at startup.

## Asset Tooling

Extract a single file from `.pak` archives:

```bash
cargo run -p pak-unpack -- --root /path/to/jx/Client [--list package.ini] [--out file] '\settings\...'
```

Export asset sets into `data/` (flags go before the subcommand):

```bash
cargo run -p pak-export -- --root /path/to/Client --out ./data [client|spr|ground|npc|player|audio|minimap]
cargo run -p pak-export -- --root=/path/to/Client [client|spr|ground|npc|player|audio|minimap]
```

Environment variables (used when the corresponding flag is absent):

- `JX_GAME_ROOT=/path/to/Client` — game client root; required if `--root` is not passed.
- `JX_OUT_ROOT=./data` — output root; defaults to `data` when neither flag nor env is set.

Running `pak-export` without a subcommand performs the default server/client export.

## Testing

```bash
cargo test
```

## License

MIT
