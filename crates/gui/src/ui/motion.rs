use super::{Cmd, PAGE_SIZE, Settings};
use gpui::{Context, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::WindowsAndMessaging::*,
};

fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

fn height(page: usize, count: usize, sheet: usize) -> f32 {
    match page {
        1 if sheet > 0 => {
            let rows = count.saturating_sub(sheet * PAGE_SIZE).min(PAGE_SIZE);
            (180. + 56. * rows as f32).max(347.)
        }
        1 => 382. + 56. * (count.min(PAGE_SIZE).saturating_sub(1) as f32),
        4 => 524.,
        _ => 372.,
    }
}

fn fit(anchor: i32, height: i32, top: i32, bottom: i32) -> (i32, i32) {
    let height = height.min(bottom - top);
    (anchor.clamp(top, bottom - height), height)
}

struct Resize {
    handle: isize,
    initial: RECT,
    work: RECT,
    target: i32,
    anchor: i32,
}

impl Resize {
    fn new(w: &Window, desired: f32, origin: Option<(i32, i32)>) -> Option<Self> {
        let RawWindowHandle::Win32(raw) = HasWindowHandle::window_handle(w).ok()?.as_raw() else {
            return None;
        };
        let hwnd = raw.hwnd.get() as HWND;
        let mut initial = RECT::default();
        let mut client = RECT::default();
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            if IsZoomed(hwnd) != 0
                || IsIconic(hwnd) != 0
                || w.is_fullscreen()
                || GetWindowRect(hwnd, &mut initial) == 0
                || GetClientRect(hwnd, &mut client) == 0
                || GetMonitorInfoW(
                    MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
                    &mut monitor,
                ) == 0
            {
                return None;
            }
        }
        let work = monitor.rcWork;
        let target = (desired * w.scale_factor()).round() as i32 + initial.bottom
            - initial.top
            - client.bottom;
        // Restore the original top on collapse unless the user moved the window.
        let anchor = origin
            .filter(|&(_, last)| last == initial.top)
            .map_or(initial.top, |v| v.0);
        Some(Self {
            handle: raw.hwnd.get(),
            initial,
            work,
            target,
            anchor,
        })
    }

    fn frame(&self, t: f32) -> (i32, i32) {
        let from = self.initial.bottom - self.initial.top;
        let size = from + ((self.target - from) as f32 * t).round() as i32;
        fit(self.anchor, size, self.work.top, self.work.bottom)
    }

    fn apply(&self, top: i32, size: i32) {
        let hwnd = self.handle as HWND;
        unsafe {
            if IsIconic(hwnd) == 0 && IsZoomed(hwnd) == 0 {
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    self.initial.left,
                    top,
                    self.initial.right - self.initial.left,
                    size,
                    SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
                );
            }
        }
    }
}

fn enabled() -> bool {
    let mut on = 1_i32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut on as *mut i32).cast(),
            0,
        );
    }
    on != 0
}

pub(super) struct Motion {
    pub progress: f32,
    pub action: Option<Cmd>,
    origin: Option<(i32, i32)>,
    generation: u64,
    resizing: bool,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            progress: 1.,
            action: None,
            origin: None,
            generation: 0,
            resizing: false,
        }
    }
}
impl Settings {
    pub(super) fn animate(&mut self, action: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        let resizing = matches!(
            action,
            Cmd::Nav(_) | Cmd::Add | Cmd::Remove | Cmd::Turn(_) | Cmd::Select(_)
        );
        if !resizing && !matches!(action, Cmd::Toggle(_) | Cmd::Mode(_) | Cmd::Manual(_)) {
            return;
        }
        let m = &mut self.motion;
        let resize = (resizing || m.resizing)
            .then(|| {
                Resize::new(
                    w,
                    height(self.page, self.cfg.profiles.len(), self.sheet),
                    m.origin,
                )
            })
            .flatten();
        m.resizing = resize.is_some();
        let animate = enabled();
        m.progress = if animate { 0. } else { 1. };
        m.generation += 1;
        m.action = Some(action);
        let generation = m.generation;
        let start = Instant::now();
        cx.spawn_in(w, async move |this, cx| {
            loop {
                if animate {
                    cx.background_executor()
                        .timer(Duration::from_millis(14))
                        .await;
                }
                let t = if animate {
                    ease(start.elapsed().as_secs_f32() / 0.22)
                } else {
                    1.
                };
                let frame = resize.as_ref().map(|r| r.frame(t));
                if !this
                    .update_in(cx, |s, _, cx| {
                        if generation != s.motion.generation {
                            return false;
                        }
                        s.motion.progress = t;
                        if t >= 1. {
                            s.motion.resizing = false;
                        }
                        if let (Some(r), Some((top, _))) = (&resize, frame) {
                            s.motion.origin = Some((r.anchor, top));
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
                // WM_SIZE can synchronously dispatch GPUI events. Release the entity borrow first.
                if let (Some(r), Some((top, size))) = (&resize, frame) {
                    r.apply(top, size);
                }
                if t >= 1. {
                    break;
                }
            }
        })
        .detach();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expands_down_then_up() {
        assert_eq!(fit(400, 500, 0, 960), (400, 500));
        assert_eq!(fit(400, 600, 0, 960), (360, 600));
        assert_eq!(fit(-400, 600, -960, 0), (-600, 600));
        assert_eq!(fit(-400, 1200, -960, 0), (-960, 960));
        assert_eq!(height(1, 50, 0), height(1, 5, 0));
        assert_eq!(height(1, 8, 1), 348.);
        assert_eq!(height(1, 10, 1), 460.);
        assert_eq!(ease(0.), 0.);
        assert!(ease(0.5) > 0.5);
        assert_eq!(ease(1.2), 1.);
    }
}
