# maplibre-rust-ui-slint-window

A Rust desktop application scaffold with a [Slint](https://slint.dev) user interface,
initialized from the official [slint-rust-template](https://github.com/slint-ui/slint-rust-template).
It is the starting point for a MapLibre-oriented desktop UI; the current window is the
template's counter demo that wires a `.slint` callback to Rust state.

## Requirements

- Rust (stable, edition 2024)
- GNU Make (`make`; on Windows, `mingw32-make` if `make` is not on PATH)
- Slint 1.19 (fetched automatically by Cargo)

## Build and run

Common commands are wrapped in the root [Makefile](Makefile):

```sh
make build
make run
```

Run `make help` to list every target, including `check`, `test`, `fmt`,
`fmt-check`, `clippy`, `preview`, `viewer`, `screenshot`, `submodules`,
`submodules-remote` and `clean`. On Windows, use `mingw32-make` wherever `make`
is shown if your installation only provides that name. Direct `cargo build` and
`cargo run` still work.

The compiled UI is embedded in the binary at build time.

## Workspace

The repository is a Cargo workspace. The root package is the Slint desktop app in
`src/`; the submodule updater is the `update-submodules` package in
`crates/update-submodules/`. Both are members of the workspace declared in the
root `Cargo.toml`.

Shared dependency versions and features are declared once under
`[workspace.dependencies]` in the root `Cargo.toml`; member manifests inherit
them with `workspace = true`. A single `Cargo.lock` at the repository root locks
the whole workspace. `make check`, `make test`, `make fmt-check` and `make clippy`
cover every workspace member.

## Live preview

`make preview` enables live preview for you in any shell (PowerShell, cmd or
sh). To run it manually:

```sh
SLINT_LIVE_PREVIEW=1 cargo run --features slint/live-preview
```

In PowerShell:

```powershell
$env:SLINT_LIVE_PREVIEW = "1"; cargo run --features slint/live-preview
```

The running app reloads `.slint` files on save without restarting.

### Standalone viewer and screenshots

For a quick UI-only check without building or running the Rust app, use the
official `slint-viewer` command:

```sh
# 只打开一次预览（不监听文件变化，也不启动 Rust 应用）
make viewer
slint-viewer ui/app-window.slint

# 渲染截图以便检查视觉效果（默认输出 preview.png）
make screenshot
slint-viewer --screenshot preview.png ui/app-window.slint
```

`make viewer` and `make screenshot` use `SLINT_VIEWER`, `SLINT_UI` and
`SCREENSHOT` variables, which you can override on the command line (for example,
`make screenshot SCREENSHOT=target/ui.png`).

## Configuration

The desktop app keeps its runtime settings in [`src/config.rs`](src/config.rs)
(`Config::load`). At startup it loads `.env` files found in the working directory
or one of its parents, then reads environment variables. Variables already set
in the process environment take precedence over values from `.env`.

The root [`.env`](.env) sets `BIZ_WORKSPACE` to this project's `.maplibre-ui`
directory. That directory holds runtime data such as logs and is ignored by git;
adjust the path when running from a different checkout. On Windows, always use
forward slashes (`/`) for paths in `.env`; backslashes are escape characters in
dotenv files.

| Environment variable | `Config` field | Default | Purpose |
| --- | --- | --- | --- |
| `BIZ_WORKSPACE` | `workspace_dir` | `<current-dir>/.maplibre-ui` | Workspace root for runtime data |
| `MAPLIBRE_UI_LOG_DIR` | `log_dir` | `<workspace>/logs` | Directory of the rolling log files |
| `MAPLIBRE_UI_LOG_FILE_PREFIX` | `log_file_prefix` | `app.log` | Log file prefix, producing `app.log.<date>` |
| `MAPLIBRE_UI_LOG_LEVEL` | `log_filter` | `maplibre_rust_ui_slint_window=debug,info` | `tracing` filter directives; `RUST_LOG` takes precedence |
| `MAPLIBRE_UI_LOG_MAX_FILES` | `log_max_files` | `7` | Maximum number of daily log files to keep (positive integer) |

Blank values are treated as unset. An invalid or non-positive
`MAPLIBRE_UI_LOG_MAX_FILES` falls back to `7`.

## Logging

The desktop app and the submodule updater both use
[`tracing`](https://docs.rs/tracing) for diagnostics.

- `src/logging.rs` builds the subscriber from the `Config` passed by `main`; it
  reads no environment variables itself. Logs go to stderr and to daily rolling
  files at `<workspace>/logs/app.log.<date>` (for this checkout,
  `.maplibre-ui/logs/`). The newest 7 files are kept by default.
- The desktop app accepts `RUST_LOG` or `MAPLIBRE_UI_LOG_LEVEL` with the usual
  `EnvFilter` syntax; `RUST_LOG` wins when both are set. An invalid filter emits
  a warning and falls back to `maplibre_rust_ui_slint_window=debug,info`.
- The submodule updater (`crates/update-submodules`) does not use `src/config.rs`. It reads
  `RUST_LOG` (default `info`) and writes its logs to stderr; `--help` and
  argument errors still print their usage text.

```sh
RUST_LOG=debug make run
```

In PowerShell:

```powershell
$env:RUST_LOG = "debug"; mingw32-make run
```

## Platform aliases

[build.rs](build.rs) declares platform conditions once with
[`cfg_aliases`](https://docs.rs/cfg-aliases), so Rust code can use compact
`#[cfg(...)]` / `#[cfg_attr(...)]` names:

| Alias | Meaning |
| --- | --- |
| `wasm` | `target_arch = "wasm32"` |
| `native` | not wasm |
| `android` | `target_os = "android"` |
| `ios` | `target_os = "ios"` |
| `desktop` | native and neither Android nor iOS |
| `windows_gui` | desktop Windows release build (`not(debug_assertions)`) |

`src/main.rs` uses `windows_gui` to hide the console window in Windows release
builds. Add new platform conditions to `build.rs` instead of repeating raw
`target_os` / `target_arch` checks across the code.

## Project layout

| Path | Purpose |
| --- | --- |
| `Cargo.toml` | Cargo workspace manifest: root app package, members under `crates/`, shared dependencies |
| `.env` | Workspace path read by `src/config.rs`; edit it for your local checkout |
| `ui/app-window.slint` | Main Slint window and its properties/callbacks |
| `src/main.rs` | Rust entry point; loads configuration and logging, creates `AppWindow` and handles callbacks |
| `src/config.rs` | Central `Config`: loads `.env`/environment values for workspace and logging |
| `src/logging.rs` | `tracing` subscriber built from `Config`: stderr plus daily rolling log files |
| `build.rs` | Registers `cfg_aliases` platform aliases and compiles the `.slint` UI |
| `Makefile` | Documented wrappers for build, run, test, lint, live preview, standalone viewer, screenshot and submodule commands |
| `scripts/make-help.ps1` | `make help` 的中文帮助文本（UTF-8 带 BOM），由 Windows PowerShell 输出以避免乱码 |
| `slint-project.json` | Editor/tooling metadata (Slint edition, main file) |
| `.cargo/config.toml` | `update-submodules` alias and larger stack size for Windows MSVC debug builds |
| `vendor/` | Third-party dependencies tracked as git submodules |
| `crates/update-submodules/` | Workspace member with the tracing-based Rust command that updates all git submodules |

## Git submodules

Third-party dependencies live under `vendor/` as git submodules:

| Path | Repository |
| --- | --- |
| `vendor/maplibre-rust-ui` | <https://github.com/birkskyum/maplibre-rust-ui> |

When cloning the repository, initialize the submodules in the same step:

```sh
git clone --recurse-submodules https://github.com/fantienan/maplibre-rust-ui-slint-window.git
```

For an existing clone, use the Rust helper to check the remotes and update only the submodules that have new commits:

```sh
# Through the Makefile
make submodules
make update-maplibre
make submodules ARGS="--jobs 4 vendor/maplibre-rust-ui"

# Or directly through the Cargo alias
# Check remote tracking branches and update only submodules with new remote commits
cargo update-submodules

# `--remote` is accepted for compatibility and behaves the same as the default
cargo update-submodules --remote

# Check and update in parallel and/or only for selected submodules
cargo update-submodules --jobs 4
cargo update-submodules vendor/maplibre-rust-ui
```

`make submodules-remote` remains as a compatibility alias for `make submodules`.
The tool reads `.gitmodules` on every run, so submodules added later are discovered
automatically. For each selected submodule it fetches its remote tracking branch
(the configured `submodule.<name>.branch`, or the remote's default branch when
unset), compares the latest remote commit with the checked-out commit, and updates
only when the remote has new commits. Up-to-date submodules stay untouched;
uninitialized submodules are initialized and updated. When nothing needs an update,
no checkout is performed. It can also be run directly:

```sh
cargo run -p update-submodules -- --help
```

New submodule commits are checked out but not committed in this repository;
review `git status` and commit the updated pointers yourself.

## Editor support

For Zed, install the Slint extension and the `rust-analyzer` extension.

## License

[MIT](LICENSE)
