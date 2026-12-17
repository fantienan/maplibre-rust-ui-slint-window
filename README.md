# maplibre-rust-ui-slint-window

A Rust desktop application scaffold with a [Slint](https://slint.dev) user interface,
initialized from the official [slint-rust-template](https://github.com/slint-ui/slint-rust-template).
It is the starting point for a MapLibre-oriented desktop UI; the current window is the
template's counter demo that wires a `.slint` callback to Rust state.

## Requirements

- Rust (stable, edition 2024)
- Slint 1.19 (fetched automatically by Cargo)

## Build and run

```sh
cargo build
cargo run
```

The compiled UI is embedded in the binary at build time.

## Live preview

```sh
SLINT_LIVE_PREVIEW=1 cargo run --features slint/live-preview
```

In PowerShell:

```powershell
$env:SLINT_LIVE_PREVIEW = "1"; cargo run --features slint/live-preview
```

The running app reloads `.slint` files on save without restarting.

## Project layout

| Path | Purpose |
| --- | --- |
| `ui/app-window.slint` | Main Slint window and its properties/callbacks |
| `src/main.rs` | Rust entry point; creates `AppWindow` and handles callbacks |
| `build.rs` | Compiles the `.slint` UI at build time via `slint-build` |
| `slint-project.json` | Editor/tooling metadata (Slint edition, main file) |
| `.cargo/config.toml` | Larger stack size for Windows MSVC debug builds |

## Editor support

Install the [Slint extension](https://marketplace.visualstudio.com/items?itemName=Slint.slint)
and the recommended Rust extensions listed in `.vscode/extensions.json`.

## License

[MIT](LICENSE)
