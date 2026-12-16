#![windows_subsystem = "windows"]
mod input;
mod platform;
mod ui;
use adc_core::{lock, notice};
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use windows_sys::{Win32::UI::WindowsAndMessaging::*, w};
fn main() {
    let Ok(Some(_guard)) = lock(r"Local\AutomaticDarkColor.Settings.v1") else {
        unsafe {
            let w = FindWindowW(std::ptr::null(), w!("AutomaticDarkColor"));
            if !w.is_null() {
                ShowWindow(w, SW_RESTORE);
                SetForegroundWindow(w);
            }
        }
        return;
    };
    gpui_platform::application().run(|cx: &mut App| {
        input::bindings(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(448.), px(372.)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(428.), px(347.))),
            titlebar: Some(TitlebarOptions {
                title: Some("AutomaticDarkColor".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let task = cx.open_window(opts, |win, cx| cx.new(|cx| ui::Settings::new(win, cx)));
        cx.spawn(async move |cx| {
            if let Err(e) = task.await {
                notice("AutomaticDarkColor", &e.to_string());
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
