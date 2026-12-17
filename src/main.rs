// 在 Windows 发布构建中，除了隐藏 Slint 窗口，也隐藏控制台窗口，
// 例如用户从文件管理器启动应用时。
#![cfg_attr(windows_gui, windows_subsystem = "windows")]

mod config;
mod logging;

use std::error::Error;

use config::Config;
use tracing::{debug, error, info, warn};

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::load();
    let _log_guard = logging::init(&config);
    info!(
        version = env!("CARGO_PKG_VERSION"),
        workspace = %config.workspace_dir.display(),
        "starting application"
    );

    let ui = match AppWindow::new() {
        Ok(ui) => ui,
        Err(error) => {
            error!(%error, "failed to create the main window");
            return Err(error.into());
        }
    };

    // Slint 首次显示时会先按首选尺寸布局窗口，立即请求最大化会被随后的布局缩回。
    // 因此等事件循环启动、窗口首次显示完成后再请求最大化。
    // 最大化会占满当前屏幕的可用区域，同时保留标题栏和任务栏，并非全屏。
    let maximize_handle = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(100), move || {
        if let Some(ui) = maximize_handle.upgrade() {
            ui.window().set_maximized(true);
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_request_increase_value(move || {
        let Some(ui) = ui_handle.upgrade() else {
            warn!("ignoring counter update: the window is no longer available");
            return;
        };
        let counter = ui.get_counter() + 1;
        ui.set_counter(counter);
        debug!(counter, "counter increased");
    });

    info!("main window initialized; entering event loop");
    match ui.run() {
        Ok(()) => {
            info!("event loop exited; shutting down");
            Ok(())
        }
        Err(error) => {
            error!(%error, "event loop terminated with an error");
            Err(error.into())
        }
    }
}
