# Build environment

Run commands at the workspace root. `rust-toolchain.toml` pins Rust 1.98.1, rustfmt and Clippy. Do not copy target directories between worktrees.

```sh
rustup show
unset RUSTC_WRAPPER
export CARGO_INCREMENTAL=0
cargo build --workspace --locked
```

A normal Cargo installation is sufficient; compiler caching is optional. Each worktree keeps its own target directory. Existing source caches can be reused without sharing build outputs.

The local `scripts/run-rust-test.mjs` helper can run recorded test executables two at a time with four test threads per executable. Each executable keeps its Cargo package working directory and streams output immediately, with target start/end markers and exit status. A target has a ten-minute deadline (`LACUS_TEST_TIMEOUT_MS` overrides it); timeout and cancellation terminate its process tree. Failures still allow the other targets to finish and fail the step. Cargo runs documentation tests separately with the same feature selection. Local `cargo test --workspace --locked` remains available without Node.

`xtask measure` records per-Session close samples immediately. After closing the Agent and its host, it allows up to 30 seconds for remaining Tokio tasks to settle; `cleanupSettleMs` reports that wait, and `tasksAfterAgentClose` and `allocationBytesAfterAgentClose` report the remaining tasks and Rust allocations. These final samples distinguish asynchronous disposal from retained state.

The root `./dev` entry performs incremental CLI/App Server builds without disabling Cargo incremental compilation and uses a separate development home. Use `./dev --model-config PATH` for API-key access. Set `LACUS_ACCOUNT_URL` before the build to enable the [Lacus account](development.md#managed-provider-boundary).

The [Web workspace](../design/web-workspace.md) ships with Lacus.app under `Contents/Resources/web`. A standard CLI and App Server build needs neither Node nor npm. For a self-contained executable, `cargo build -p lacus --features embedded-web` builds and embeds the frontend using npm. For frontend or TypeScript plugin development use the Node.js version in `.node-version`.

To build Lacus.app on Apple Silicon, run [`node scripts/build-macos-app.mjs`](../../scripts/build-macos-app.mjs) in a clean `master` checkout matching `origin/master`. The script requires `LACUS_ACCOUNT_URL`, installs the locked web and desktop dependencies, builds the macOS backend and two Linux backends, then packages and verifies `dist/macos/Lacus.app`. Use `--debug` for a debug build.

Public Node provider and MCP interoperability fixtures use development dependencies declared in `runtime/package.json`. Install them with `npm ci --prefix runtime --ignore-scripts`; distribution staging uses `--omit=dev` and does not ship those SDKs.

Evaluation-tool tests are opt-in: `cargo test --locked -p xtask --features eval-tests`. The real 30-second background handoff is also opt-in locally: `cargo test --locked -p lacus-agent-integration-tests --test local_execution a_long_foreground_command_moves_to_the_background_after_30_seconds -- --ignored --exact`. Ordinary workspace tests retain execution cancellation, cleanup and recovery flows.

`npm run build --prefix web` type-checks and bundles the frontend. Run its component and projection flows separately with `npm test --prefix web`.
