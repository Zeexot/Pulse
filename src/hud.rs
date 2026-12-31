use super::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::mpsc::{Receiver, channel};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY},
};

#[repr(C)]
struct Monitor {
    size: u32,
    screen: RECT,
    work: RECT,
    flags: u32,
}
#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterHotKey(window: HWND, id: i32, modifiers: u32, key: u32) -> i32;
    fn MonitorFromWindow(window: HWND, flags: u32) -> isize;
    fn GetMonitorInfoW(handle: isize, info: *mut Monitor) -> i32;
}
struct Restore {
    pos: Option<Pos2>,
    size: Vec2,
    maximized: bool,
}
pub struct Hud {
    pub options: Settings,
    window: isize,
    events: Receiver<()>,
    pub registered: bool,
    restore: Option<Restore>,
}
impl Hud {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let window = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(w)) => w.hwnd.get(),
            _ => 0,
        };
        let ctx = cc.egui_ctx.clone();
        let (sender, events) = channel();
        let (ready, result) = channel();
        let _ = std::thread::Builder::new()
            .name("PulseShortcut".into())
            .spawn(move || unsafe {
                // A dedicated message queue receives only our shortcut. Windows frees it at thread exit.
                let null = std::ptr::null_mut();
                let ok = RegisterHotKey(null, 1, 0x4000 | 2 | 4, 0x79) != 0; // NoRepeat, Ctrl, Shift, F10
                let _ = ready.send(ok);
                if !ok {
                    return;
                }
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, null, WM_HOTKEY, WM_HOTKEY) > 0 {
                    if msg.message == WM_HOTKEY && msg.wParam == 1 {
                        if sender.send(()).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                }
            });
        Self {
            window,
            events,
            registered: result.recv().unwrap_or(false),
            restore: None,
            options: Settings::load(),
        }
    }
    pub fn compact(&self) -> bool {
        self.restore.is_some()
    }
    fn origin(&self, ctx: &Context) -> Pos2 {
        let mut m: Monitor = unsafe { std::mem::zeroed() };
        m.size = std::mem::size_of::<Monitor>() as u32;
        let scale = ctx.pixels_per_point();
        if unsafe { GetMonitorInfoW(MonitorFromWindow(self.window as HWND, 2), &mut m) } != 0 {
            pos2(
                m.work.left as f32 / scale
                    + 14.
                    + ((m.work.right - m.work.left) as f32 / scale - 246.).max(0.)
                        * self.options.x as f32
                        / 10000.,
                m.work.top as f32 / scale
                    + 14.
                    + ((m.work.bottom - m.work.top) as f32 / scale - 136.).max(0.)
                        * self.options.y as f32
                        / 10000.,
            )
        } else {
            pos2(14., 14.)
        }
    }
}
impl App {
    pub fn toggle_hud(&mut self, ctx: &Context) {
        self.edit = None;
        use ViewportCommand as Cmd;
        let send = |cmd| ctx.send_viewport_cmd(cmd);
        if let Some(old) = self.hud.restore.take() {
            send(Cmd::MousePassthrough(false));
            send(Cmd::Decorations(true));
            send(Cmd::Resizable(true));
            send(Cmd::MinInnerSize(vec2(840., 690.)));
            send(Cmd::InnerSize(old.size));
            if let Some(pos) = old.pos {
                send(Cmd::OuterPosition(pos));
            }
            send(Cmd::WindowLevel(if self.top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            }));
            if old.maximized {
                send(Cmd::Maximized(true));
            }
        } else {
            self.hud.restore = Some(ctx.input(|i| {
                let v = i.viewport();
                Restore {
                    pos: v.outer_rect.map(|r| r.min),
                    size: v.inner_rect.map(|r| r.size()).unwrap_or(vec2(938., 758.)),
                    maximized: v.maximized.unwrap_or(false),
                }
            }));
            if self.paused {
                self.paused = false;
                self.load = CpuLoad::default();
                self.hist.push_back([None; 6]);
                self.next = Instant::now();
            }
            send(Cmd::Minimized(false));
            send(Cmd::Maximized(false));
            send(Cmd::MinInnerSize(Vec2::ZERO));
            send(Cmd::Resizable(false));
            send(Cmd::Decorations(false));
            send(Cmd::InnerSize(vec2(218., 108.)));
            send(Cmd::OuterPosition(self.hud.origin(ctx)));
            send(Cmd::WindowLevel(WindowLevel::AlwaysOnTop));
            send(Cmd::MousePassthrough(self.hud.registered));
        }
        ctx.request_repaint();
    }
    pub fn show_hud(&mut self, ctx: &Context) -> bool {
        if self.hud.events.try_recv().is_ok() {
            self.tray.restore();
            self.toggle_hud(ctx);
        }
        if self.hud.restore.is_none() {
            return false;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.toggle_hud(ctx);
            return true;
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(self.hud.options.fill()))
            .show(ctx, |ui| {
                let p = ui.painter();
                self.paint_values(p, Pos2::ZERO);
                if !self.hud.registered
                    && ui
                        .interact(ui.max_rect(), Id::new("return"), Sense::click())
                        .double_clicked()
                {
                    self.toggle_hud(ctx);
                }
            });
        true
    }
    pub fn paint_values(&self, p: &Painter, origin: Pos2) {
        let row = self.hist.back().copied().unwrap_or([None; 6]);
        for (j, (label, idx)) in [("CPU", 3), ("GPU", 4), ("RAM", 2), ("VRAM", 5)]
            .into_iter()
            .enumerate()
        {
            let y = origin.y + 18. + 24. * j as f32;
            let c = COLORS[idx];
            p.rect_filled(rect(origin.x + 9., y - 6., 3., 13.), 1., c);
            text(p, origin.x + 21., y + 1., label, 14., Color32::BLACK, true);
            text(p, origin.x + 20., y, label, 14., c, true);
            let pct = row[idx].map(|v| format!("{v:.0} %")).unwrap_or("—".into());
            let other = if j < 2 {
                row[j].map(|v| format!("{v:.0} °C"))
            } else {
                self.used[j - 2].map(|v| format!("{v:.1} ГБ"))
            }
            .unwrap_or("—".into());
            for (x, val) in [(121., pct), (206., other)] {
                p.text(
                    pos2(origin.x + x + 1., y + 1.),
                    Align2::RIGHT_CENTER,
                    &val,
                    FontId::new(16., FontFamily::Name("bold".into())),
                    Color32::BLACK,
                );
                p.text(
                    pos2(origin.x + x, y),
                    Align2::RIGHT_CENTER,
                    val,
                    FontId::new(16., FontFamily::Name("bold".into())),
                    self.color(if x > 150. && j < 2 { j } else { idx }, TXT),
                );
            }
        }
    }
}
