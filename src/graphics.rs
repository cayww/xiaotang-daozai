//! OpenGL 初始化失败时的图形后端入口。
//!
//! egui 0.37 的 eframe 在本构建中只启用 glow 后端（无 wgpu feature），
//! 上游 0.6.73 的 DX12/Vulkan 兼容渲染路径改由 D3D11 自绘栈承担；
//! 这里保留启动入口与岛体屏幕查询，供 Windows 外壳使用。

/// 设置里选定的岛体屏幕（未选时为主屏）的 HMONITOR。
#[cfg(windows)]
pub(crate) fn island_monitor() -> Option<isize> {
    use windows::Win32::{Foundation::POINT,Graphics::Gdi::{MonitorFromPoint,MONITOR_DEFAULTTOPRIMARY}};
    let displays = daozai::display_layout::connected();
    let display = daozai::display_layout::selected(&displays, &daozai::model::Settings::load().display_id)?;
    let b = display.bounds;
    let center = POINT { x: b.left + (b.right - b.left) / 2, y: b.top + (b.bottom - b.top) / 2 };
    let monitor = unsafe { MonitorFromPoint(center, MONITOR_DEFAULTTOPRIMARY) };
    (!monitor.is_invalid()).then_some(monitor.0 as isize)
}

fn opengl(mut options: eframe::NativeOptions) -> eframe::NativeOptions {
    options.renderer = eframe::Renderer::Glow;
    #[cfg(all(windows, feature = "sdk-material"))]
    { options.wgpu_options.direct_composition = false; }
    options
}

pub fn run(
    options: eframe::NativeOptions,
    mut launch: impl FnMut(eframe::NativeOptions) -> eframe::Result<()>,
) -> eframe::Result<()> {
    // 上次崩在显卡 OpenGL 驱动里时，崩溃处理留下的标记会在这里转成设置。
    let _ = daozai::renderer::apply_pending_fallback();
    let renderer = std::env::var("DAOZAI_RENDERER").unwrap_or_default();
    if !renderer.trim().is_empty() {
        eprintln!("DAOZAI_RENDERER={} 已设置，但当前构建只提供 glow 后端", renderer.trim());
    }
    let options = opengl(options);
    launch(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_uses_glow_renderer() {
        let mut renderers = Vec::new();
        run(eframe::NativeOptions::default(), |options| {
            renderers.push(options.renderer);
            Ok(())
        }).unwrap();
        assert_eq!(renderers, [eframe::Renderer::Glow]);
    }

    #[test]
    fn application_errors_are_not_restarted() {
        let mut attempts = 0;
        assert!(run(eframe::NativeOptions::default(), |_| {
            attempts += 1;
            Err(eframe::Error::AppCreation("应用初始化失败".into()))
        }).is_err());
        assert_eq!(attempts, 1);
    }
}
