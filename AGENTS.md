# 代理说明

本项目使用 [Slint](https://slint.dev) 构建用户界面。
项目基于 [slint-rust-template](https://github.com/slint-ui/slint-rust-template) 模板初始化。
本文件的内容可能落后于代码。
如二者不一致，请以代码为准，并更新本文件。

## 语言要求

本项目面向中文用户，核心要求是对中文用户友好。

- 界面文案、提示、错误信息、命令行帮助和文档使用自然、准确、易懂的中文；避免生硬直译、机翻腔和不必要的英文术语。
- 代码注释、日志和测试断言等项目自撰的自然语言统一使用中文，保持简洁一致。
- 代码标识符、命令与选项、协议字段等保留英文；确需使用的英文术语应在上下文中说明，让中文用户能够直接理解。
- 处理中文文本时注意编码、换行和界面排版，避免乱码、截断或影响阅读。

## 安装 Slint 插件

在开始处理 UI 之前，请从 [slint-ui/ai-plugins](https://github.com/slint-ui/ai-plugins) 安装 Slint 插件。
该插件讲解 `.slint` 语言及其常见陷阱。
它还支持搜索文档，以及渲染和操控正在运行的 UI。
如果尚未安装，请建议用户执行以下命令安装：

```sh
# Claude Code
/plugin marketplace add slint-ui/ai-plugins
/plugin install slint@slint

# Codex
codex plugin marketplace add slint-ui/ai-plugins
codex plugin add slint@slint

# 其他代理
npx skills add slint-ui/ai-plugins --skill slint
```

## 构建与运行

优先使用根目录的 `Makefile`（在 Windows 上，如果 `make` 不在 PATH 中，请使用 `mingw32-make`）：

```sh
make build
make run
```

`make help` 会列出 `check`、`test`、`fmt`、`fmt-check`、`clippy`、`preview`、`viewer`、`screenshot`、`submodules`、`submodules-remote` 和 `clean`。直接使用 `cargo build` / `cargo run` 也能达到相同效果。

## 工作区

仓库是一个 Cargo 工作区，在根目录的 `Cargo.toml` 中声明。根包是 `src/` 下的桌面应用；辅助 crate 位于 `crates/` 下（例如 `crates/update-submodules`）。共享依赖的版本和特性应放在 `[workspace.dependencies]` 中，各成员通过 `workspace = true` 继承；不要在成员各自的清单中重复声明版本要求。工作区在根目录只有一个 `Cargo.lock`。使用 `make check`、`make test`、`make fmt-check` 或 `make clippy`（或 Cargo 的 `--workspace` 标志）来覆盖所有成员。

## 日志与平台相关代码

- 运行时配置集中在 `src/config.rs`（`Config::load`）中。它负责加载 `.env` 文件和环境变量；各功能模块接收一个 `Config` 值，而不是自行读取环境。根目录的 `.env` 将 `BIZ_WORKSPACE` 设置为被 Git 忽略的 `.maplibre-ui` 工作区。日志配置项（`MAPLIBRE_UI_LOG_DIR`、`MAPLIBRE_UI_LOG_FILE_PREFIX`、`MAPLIBRE_UI_LOG_LEVEL` 或 `RUST_LOG`、`MAPLIBRE_UI_LOG_MAX_FILES`）的记录见 `README.md`。
- 在 Rust 代码中，使用 `tracing` 宏（`info!`、`debug!`、`warn!`、`error!`）记录运行时日志；不要使用 `println!` / `eprintln!` 输出运行日志。日志在 `main` 中通过 `logging::init(&config)` 初始化一次。`src/logging.rs` 必须从 `Config` 获取所有设置，而不是自行读取环境变量。`RUST_LOG` 会覆盖 `MAPLIBRE_UI_LOG_LEVEL`（由 `src/config.rs` 处理）。让 `LogGuard` 保持存活直到 `main` 结束，以便刷新缓冲的文件日志。
- 平台条件使用 `build.rs` 中声明的 `cfg_aliases` 别名（`wasm`、`native`、`android`、`ios`、`desktop`、`windows_gui`）。新增的平台条件也应声明在那里，并用这些别名控制 Rust 代码的条件编译，而不是重复编写原始的 `target_os` / `target_arch` 判断。

## 实时预览

开发 UI 时，请以实时预览模式构建并运行应用。
它的编译速度快得多，因为 `.slint` 文件不会编译成原生代码。

```sh
make preview
```

`make preview` 会自行设置 `SLINT_LIVE_PREVIEW=1`。等效的手动命令是 `SLINT_LIVE_PREVIEW=1 cargo run --features slint/live-preview`。

`cargo build` 和 `cargo check` 也使用相同的环境变量和特性。

运行中的应用会在你保存 `.slint` 文件时重新加载，无需重新构建或重启。
你通过代码设置的状态（例如属性和模型）会保留下来。
如果重命名了代码使用的属性或回调，请重新构建。
仅在开发期间使用实时预览，不要将相关设置写入构建文件。

如果不启动 Rust 应用，只做独立的 UI 预览或截图，请使用官方 `slint-viewer`：`make viewer` 会打开一次独立预览，`make screenshot` 默认将 UI 渲染为 `preview.png`。需要时可在 `make` 命令行中覆盖 `SLINT_VIEWER`、`SLINT_UI` 或 `SCREENSHOT`。

## 进行 UI 开发

- 使用 `slint-viewer --check .` 可以在不完全构建的情况下检查 `.slint` 改动。
- 在结束 UI 工作之前，先查看实际渲染效果：使用插件的预览功能，或者对实时预览中的应用截图。
- 当 UI 出现可见变化时，更新 `README.md` 中的截图。
- 使用 `slint-lsp format -i <file>` 格式化改动过的 `.slint` 文件。
