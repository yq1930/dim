# Local development and managed provider boundary

The repository root `./dev` builds the native CLI and App Server with locked Cargo dependencies and uses a separate, stable development home. Use `--model-config PATH` to supply an API-key configuration. See the root [README](../../README.md) for complete setup and run commands.

## Entry points

| Entry | Behavior |
| --- | --- |
| `./dev --model-config PATH [CLI arguments]` | Incrementally build the Rust executable, normally stop the development daemon, then run the new CLI with the configured provider |
| `./dev [CLI arguments]` | Use the model configuration selected in `.env.dev` or the inherited environment |
| `./dev restart [CLI arguments]` | Perform the same build and restart flow explicitly |
| `./dev stop` | Stop an existing development daemon without building or starting one |
| `./dev check` | Run explicit formatting and compilation checks; tests do not run on startup |

Caller arguments and exit status reach the native CLI. Diagnostics and build output go to stderr; stdout remains available for model output. The working directory remains the caller's workspace. On Unix the launcher replaces itself with the CLI so terminal signals are not duplicated.

Optional `.env.dev` is trusted local shell configuration and is ignored by Git. Inherited `LACUS_ACCOUNT_URL`, `DIMCODE_HOME`, `DIMCODE_MODEL_CONFIG`, `DIMCODE_PROVIDER`, `DIMCODE_MODEL`, `DIMCODE_WEB_ASSETS` and `DIMCODE_DEFAULT_PLUGINS` take precedence over this file. Explicit `--model-config` and `--home` arguments select the model configuration and home for that invocation. Relative model configuration paths follow the caller's working directory.

`DIMCODE_DEFAULT_PLUGINS` can name a default plugin configuration file for a run. Commands that cannot start a daemon (`./dev check`, `./dev stop`, `./dev help`, `./dev daemon stop`, `--help` and `--version`) stage nothing; every other run stages the default plugins into the checkout's ignored `staging/dev-plugins` and passes that copy, so the plugin code resolves the runtime's single copy of `@deepseek-ai/cordis` instead of one installed in the checkout. Staging copies every listed plugin's sources on every run, runs `npm ci` only for a plugin whose package files changed since the previous stage, and removes a plugin that is no longer listed; each plugin is built beside the live copy, whose dependencies it copies when they are reused, and the live copy is untouched until the replacement is complete and swapped in, so a failure names the plugin, prints one line in the launcher, and the run continues without the default plugins. A recorded directory is removed only when no current plugin uses it, and a directory that resolves outside the stage is refused before anything changes. One lock per stage serializes concurrent runs: a second run waits up to three minutes for the first, and a lock or temporary directory left by a killed run is taken over and recovered by the next run. Without Node or npm the run also continues without them.

`DIMCODE_PROVIDER` and `DIMCODE_MODEL` supply a paired default only for new chat sessions; explicit caller selection and resumed sessions retain native CLI behavior. Leave both unset to use the model configuration's default. `DIMCODE_HOME` can select a development home; the default is a short path under `~/.dimcode-dev` scoped by repository. `./dev stop` uses the same home without creating it; an existing native home requires an already built CLI for authenticated shutdown.

## Managed provider boundary

Set `LACUS_ACCOUNT_URL` in the environment or in the local `.env.dev` before building to enable the [Lacus account](../../crates/lacus-account/README.md). The executable reads this HTTP(S) base URL at compile time and installs `lacus-account` through [`cli::run_with`](../../crates/dim-app-server/README.md#managed-provider-plugins). Without the variable, the CLI runs without a managed account. An invalid URL stops startup. Keep deployment addresses and credentials out of the repository.

Sign in with the code sent to your email address. A development login uses the development home. The account reports usage, while model access comes from separately configured Providers.

## CLI and daemon lifecycle

`dimcode models PROVIDER [--refresh]` uses the catalog/refresh RPCs and prints model IDs and availability without credential information; its `enable`, `disable`, `edit`, `set`, `add`, `remove` and `inspect` verbs manage the same Provider's models through `provider.management` and the `provider.models.*` writes. `--provider` and `--model` select a model for a new session.

`dimcode daemon stop` connects only to an existing authenticated endpoint for the selected home. No endpoint means successful completion without creating a daemon. Shutdown uses the normal server settlement path, waits for process/endpoint closure with a bounded timeout and never force-kills a process. The developer launcher uses this command before loading a new build. Account and session files are retained across restart.

## Verification

The developer flow covers staging the default plugins from the checkout and updating them incrementally, running without Node or npm, argument forwarding including spaces, isolated home permissions and missing-daemon stop. `transport_flow` injects a managed provider through the same hook. See the [account acceptance record](../../crates/lacus-account/docs/design.md#appendix-d-acceptance). Tests, release packaging and publication are explicit operations.
