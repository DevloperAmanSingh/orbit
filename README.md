# Orbit

A local-first desktop workspace for AI bots. Create profiles, filter the sidebar,
and save a separate draft for each bot. The current build has no model provider
configured and cannot send messages.

## Run on macOS

Install Bun and Rust through rustup or your preferred package manager. Use
rustup's Cargo on your PATH so it picks up the pinned Rust 1.99.1 toolchain.
The desktop uses Rune and rune-kit from the same revision in the desktop manifest.

Start the local service from the repository root in one terminal.

```sh
bun install --frozen-lockfile
bun run daemon
```

Open the desktop from another terminal in the repository root.

```sh
cargo run --locked
```

Use **Save draft** to persist edits before quitting. Closing the window leaves
the daemon running. Use Ctrl+C in the first terminal to stop it. Both processes
use `~/.orbit` for local data and a Unix socket. Set `ORBIT_HOME` to the same
short, private directory in both terminals to isolate a test workspace.

## Verify

```sh
bun run typecheck
bun test
python3 scripts/smoke.py
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
ORBIT_PREVIEW=1 target/debug/orbit --script scripts/desktop.json --at mark:end --snap /tmp/orbit.png --scale 2
```

The preview uses temporary in-memory profiles. For the ignored Rust socket test,
start a daemon in a disposable `ORBIT_HOME` and run
`cargo test --locked -- --ignored` with that same variable. It creates a test bot.
