#![windows_subsystem = "windows"]
mod desktop;
mod hud;
mod prefs;
mod settings;
mod updates;
use prefs::Settings;
mod sensors;
use eframe::egui::*;
use sensors::*;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
const BG: Color32 = Color32::from_rgb(12, 16, 24);
const PANEL: Color32 = Color32::from_rgb(22, 28, 40);
const LINE: Color32 = Color32::from_rgb(40, 49, 66);
const TXT: Color32 = Color32::from_rgb(241, 245, 255);
const DIM: Color32 = Color32::from_rgb(158, 172, 196);
const COLORS: [Color32; 6] = [
    Color32::from_rgb(83, 228, 198),
    Color32::from_rgb(167, 142, 255),
    Color32::from_rgb(255, 176, 101),
    Color32::from_rgb(83, 228, 198),
    Color32::from_rgb(167, 142, 255),
    Color32::from_rgb(100, 190, 255),
];
const NAMES: [&str; 6] = [
    "Процессор",
    "Видеокарта",
    "Оперативная память",
    "Загрузка CPU",
    "Загрузка GPU",
    "Видеопамять",
];
fn text(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, c: Color32, b: bool) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s,
        FontId::new(
            size,
            if b {
                FontFamily::Name("bold".into())
            } else {
                FontFamily::Proportional
            },
        ),
        c,
    );
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn icon(p: &Painter, o: Pos2, i: usize, c: Color32) {
    let l = |a, b, x, y| p.line_segment([o + vec2(a, b), o + vec2(x, y)], (1.6, c));
    let r = |a, b, w, h| {
        p.rect_stroke(
            rect(o.x + a, o.y + b, w, h),
            2.,
            (1.6, c),
            StrokeKind::Middle,
        )
    };
    match i {
        0 => {
            r(-7., -7., 14., 14.);
            r(-3., -3., 6., 6.);
            for t in [-4., 0., 4.] {
                for d in [-1., 1.] {
                    l(t, d * 7., t, d * 10.);
                    l(d * 7., t, d * 10., t);
                }
            }
        }
        1 => {
            r(-10., -7., 20., 13.);
            for x in [-4., 4.] {
                p.circle_stroke(o + vec2(x, -0.5), 2.6, (1.5, c));
            }
            l(-7., 9., 3., 9.);
        }
        _ => {
            r(-10., -6., 20., 12.);
            for x in [-6., -2., 2., 6.] {
                l(x, -2., x, 2.);
                l(x, 6., x, 9.);
            }
        }
    }
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const u32, size: u32) -> i32;
}
fn tint_title(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(win) = handle.as_raw() {
            let rgb = |c: Color32| u32::from_le_bytes([c.r(), c.g(), c.b(), 0]);
            // DWMWA_USE_IMMERSIVE_DARK_MODE, BORDER_COLOR, CAPTION_COLOR, TEXT_COLOR
            for (id, value) in [(20, 1), (34, rgb(BG)), (35, rgb(BG)), (36, rgb(DIM))] {
                unsafe {
                    DwmSetWindowAttribute(win.hwnd.get(), id, &value, 4);
                }
            }
        }
    }
}
struct App {
    tray: desktop::Tray,
    tab: usize,
    first: bool,
    quitting: bool,
    updates: updates::Updates,
    alerts: prefs::Alerts,
    edit: Option<Settings>,
    save_failed: bool,
    hud: hud::Hud,
    used: [Option<f32>; 2],
    load: CpuLoad,
    cpu: Cpu,
    gpu: Option<Gpu>,
    names: [String; 4],
    hist: VecDeque<[Option<f32>; 6]>,
    next: Instant,
    selected: usize,
    span: usize,
    paused: bool,
    top: bool,
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        tint_title(cc);
        let mut fonts = FontDefinitions::default();
        for (family, file, key) in [
            (FontFamily::Proportional, "segoeui.ttf", "regular"),
            (FontFamily::Name("bold".into()), "segoeuib.ttf", "strong"),
        ] {
            let mut list = fonts.families[&FontFamily::Proportional].clone();
            if let Ok(bytes) = std::fs::read(format!("C:/Windows/Fonts/{file}")) {
                fonts
                    .font_data
                    .insert(key.into(), FontData::from_owned(bytes).into());
                list.insert(0, key.into());
            }
            fonts.families.insert(family, list);
        }
        cc.egui_ctx.set_fonts(fonts);
        let gpu = if std::env::args().any(|a| a == "--lhm") {
            None
        } else {
            Gpu::open()
        };
        let name = gpu.as_ref().map(|g| g.name.clone()).unwrap_or("GPU".into());
        let mut cpu = Cpu::new();
        let basic = std::env::args().any(|a| a == "--no-cpu");
        if !basic || gpu.is_none() {
            cpu.start(gpu.is_none(), basic);
        }
        let brand = {
            let mut bytes = Vec::new();
            for i in 0x80000002..=0x80000004 {
                let a = std::arch::x86_64::__cpuid(i);
                for n in [a.eax, a.ebx, a.ecx, a.edx] {
                    bytes.extend(n.to_le_bytes());
                }
            }
            String::from_utf8_lossy(&bytes)
                .split(" w/")
                .next()
                .unwrap_or("CPU")
                .trim_matches(char::from(0))
                .trim()
                .to_string()
        };
        let hud = hud::Hud::new(cc);
        let options = hud.options;
        Self {
            tray: desktop::Tray::new(cc),
            tab: 0,
            first: true,
            quitting: false,
            updates: Default::default(),
            alerts: Default::default(),
            cpu,
            gpu,
            names: [brand, name, String::new(), String::new()],
            load: CpuLoad::default(),
            hud,
            edit: None,
            save_failed: false,
            used: [None; 2],
            hist: VecDeque::new(),
            next: Instant::now(),
            selected: 0,
            span: options.span,
            paused: false,
            top: options.pin,
        }
    }
    fn window_level(&self, ctx: &Context) {
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }));
    }
    fn desktop_events(&mut self, ctx: &Context) {
        use desktop::Action;
        let opt = self.hud.options;
        if self.first {
            self.first = false;
            if opt.check {
                self.updates.check(ctx)
            }
            if opt.pin {
                self.window_level(ctx)
            }
            if opt.mode == 1 {
                self.tray.hide()
            }
            if opt.mode == 2 {
                self.toggle_hud(ctx)
            }
        }
        self.updates.poll(&self.tray);
        if let Some(action) = self.tray.poll(opt.minimize) {
            if action == Action::Quit {
                self.quitting = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            if self.hud.compact() != (action == Action::Mini) {
                self.toggle_hud(ctx)
            }
            if action == Action::Settings {
                self.edit = Some(opt);
                self.tab = 0
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quitting
            && opt.close
            && self.tray.active()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.edit = None;
            self.tray.hide();
        }
    }
    fn sample(&mut self) {
        let mem = ram();
        if let Some((v, g)) = mem {
            self.names[2] = format!("{:.1} из {:.1} ГБ занято", g * v / 100., g);
        }
        let sensors = self.cpu.read();
        if let Some(name) = sensors.label {
            self.names[1] = name.to_owned();
        }
        let vram = self.gpu.as_ref().and_then(Gpu::vram).or(sensors.memory);
        self.names[3] = vram
            .map(|(v, g)| format!("{:.2} из {:.2} ГБ занято", g * v / 100., g))
            .unwrap_or_default();
        self.used = [mem, vram].map(|m| m.map(|(pct, total)| total * pct / 100.));
        let row = [
            sensors.cpu,
            self.gpu.as_ref().and_then(Gpu::temp).or(sensors.gpu),
            mem.map(|v| v.0),
            self.load.read(),
            self.gpu.as_ref().and_then(Gpu::load).or(sensors.load),
            vram.map(|v| v.0),
        ];
        let opt = self.hud.options;
        let msg = self.alerts.observe(opt, row);
        if !msg.is_empty() {
            self.tray.notify("Pulse · Достигнут порог", &msg, opt.sound)
        }
        let val = |i: usize| {
            row[i]
                .map(|n| format!("{n:.0}{}", if i < 2 { "°C" } else { "%" }))
                .unwrap_or("—".into())
        };
        self.hist.push_back(row);
        let badge = opt
            .badge
            .checked_sub(1)
            .map(usize::from)
            .and_then(|i| row[i].map(|v| (v.round() as u8, self.color(i, COLORS[i]))));
        self.tray.tooltip(
            &format!(
                "Pulse\nCPU  {}   {}\nGPU  {}   {}\nRAM  {}   VRAM  {}",
                val(0),
                val(3),
                val(1),
                val(4),
                val(2),
                val(5)
            ),
            badge,
        );
        if self.hist.len() > 300 / opt.seconds {
            self.hist.pop_front();
        }
        self.next = Instant::now() + Duration::from_secs(opt.seconds as u64);
    }
    fn plot(&self, p: &Painter, r: Rect, i: usize, big: bool) {
        let n = (if big { self.span } else { 30 }) / self.hud.options.seconds;
        let mut pts = vec![];
        let c = self.color(i, COLORS[i]);
        let max = if big {
            if i >= 2 { 100. } else { 120. }
        } else {
            let v = self
                .hist
                .iter()
                .rev()
                .take(n)
                .filter_map(|row| row[i])
                .fold(0., f32::max);
            v + 4.
        };
        let min = if big {
            0.
        } else {
            self.hist
                .iter()
                .rev()
                .take(n)
                .filter_map(|row| row[i])
                .fold(max, f32::min)
                - 4.
        };
        let flush = |pts: &mut Vec<Pos2>| {
            if pts.len() > 1 {
                let mut mesh = Mesh::default();
                for (j, q) in pts.iter().enumerate() {
                    mesh.colored_vertex(*q, c.gamma_multiply(0.24));
                    mesh.colored_vertex(pos2(q.x, r.bottom()), c.gamma_multiply(0.01));
                    let k = j as u32 * 2;
                    if j > 0 {
                        mesh.add_triangle(k - 2, k - 1, k);
                        mesh.add_triangle(k, k - 1, k + 1);
                    }
                }
                p.add(Shape::mesh(mesh));
                p.add(Shape::line(
                    std::mem::take(pts),
                    Stroke::new(if big { 2.5 } else { 1.8_f32 }, c),
                ));
            }
            pts.clear();
        };
        for (j, row) in self.hist.iter().rev().take(n).enumerate() {
            if let Some(t) = row[i] {
                let q = pos2(
                    r.right() - r.width() * j as f32 / (n - 1) as f32,
                    r.bottom() - r.height() * ((t - min) / (max - min)).clamp(0., 1.),
                );
                pts.push(q);
                if j == 0 {
                    p.circle_filled(q, if big { 8. } else { 5. }, c.gamma_multiply(0.18));
                    p.circle_filled(q, if big { 4. } else { 2.8 }, c);
                }
            } else {
                flush(&mut pts);
            }
        }
        flush(&mut pts);
    }
}
fn button(ui: &mut Ui, r: Rect, id: &str, label: &str, on: bool) -> bool {
    let resp = ui
        .interact(r, Id::new(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(
        r,
        8.,
        if on {
            Color32::from_rgb(46, 66, 79)
        } else if resp.hovered() {
            LINE
        } else {
            PANEL
        },
    );
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.),
        if on { COLORS[0] } else { TXT },
    );
    resp.clicked()
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.desktop_events(ctx);
        if !self.paused && Instant::now() + Duration::from_millis(25) >= self.next {
            self.sample();
        }
        ctx.request_repaint_after(
            self.next
                .saturating_duration_since(Instant::now())
                .max(Duration::from_millis(50))
                .max(if self.paused {
                    Duration::from_secs(1)
                } else {
                    Duration::ZERO
                }),
        );
        if self.show_hud(ctx) {
            return;
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                let p = ui.painter().clone();
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                let a = COLORS[0];
                p.rect_filled(rect(28., 24., 40., 40.), 12., a);
                p.add(Shape::line(
                    [
                        (33., 45.),
                        (40., 45.),
                        (45., 34.),
                        (51., 54.),
                        (56., 43.),
                        (63., 43.),
                    ]
                    .map(|(x, y)| pos2(x, y))
                    .to_vec(),
                    (2.6, BG),
                ));
                text(&p, 81., 42., "Pulse", 29., TXT, true);
                if button(
                    ui,
                    rect(170., 26., 156., 36.),
                    "options",
                    "Настройки",
                    false,
                ) {
                    self.edit = Some(self.hud.options);
                }
                if button(
                    ui,
                    rect(w - 500., 26., 196., 36.),
                    "hud",
                    if self.hud.registered {
                        "Мини  ·  Ctrl+Shift+F10"
                    } else {
                        "Мини  ·  выход по Esc"
                    },
                    false,
                ) {
                    self.toggle_hud(ctx);
                }
                if button(
                    ui,
                    rect(w - 294., 26., 150., 36.),
                    "pin",
                    "Поверх всех окон",
                    self.top,
                ) {
                    self.top = !self.top;
                    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.top {
                        WindowLevel::AlwaysOnTop
                    } else {
                        WindowLevel::Normal
                    }));
                }
                if button(
                    ui,
                    rect(w - 134., 26., 106., 36.),
                    "pause",
                    if self.paused {
                        "Продолжить"
                    } else {
                        "Пауза"
                    },
                    self.paused,
                ) {
                    self.paused = !self.paused;
                    if self.paused {
                        self.tray.tooltip("Pulse · Пауза", None)
                    }
                    if !self.paused {
                        self.load = CpuLoad::default();
                        self.hist.push_back([None; 6]);
                        self.next = Instant::now();
                        ctx.request_repaint();
                    }
                }
                let bw = (w - 84.) / 3.;
                let vals = self.hist.back().copied().unwrap_or([None; 6]);
                for i in 0..6 {
                    let c = self.color(i, COLORS[i]);
                    let y = 82. + (i / 3) as f32 * 151.;
                    let x = 28. + (i % 3) as f32 * (bw + 14.);
                    let r = rect(x, y, bw, 138.);
                    let resp = ui
                        .interact(r, Id::new(("card", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        self.selected = i;
                        if i == 0
                            && vals[0].is_none()
                            && !self.paused
                            && self.cpu.status != "Подключение…"
                            && self.cpu.status != "Нет показаний"
                        {
                            self.cpu.start(self.gpu.is_none(), false);
                        }
                    }
                    p.rect_filled(
                        r,
                        17.,
                        if resp.hovered() {
                            Color32::from_rgb(29, 36, 49)
                        } else {
                            PANEL
                        },
                    );
                    p.rect_stroke(
                        r,
                        17.,
                        (1.3, if self.selected == i { c } else { LINE }),
                        StrokeKind::Inside,
                    );
                    p.rect_filled(rect(x + 17., y + 14., 30., 30.), 9., c.gamma_multiply(0.12));
                    icon(&p, pos2(x + 32., y + 29.), i % 3, c);
                    text(&p, x + 57., y + 28., NAMES[i], 16., TXT, true);
                    let s = vals[i]
                        .map(|v| format!("{v:.0}{}", if i >= 2 { " %" } else { " °C" }))
                        .unwrap_or("—".into());
                    text(&p, x + 17., y + 73., s, 34., c, true);
                    let detail = match i {
                        0 if vals[0].is_none() => self.cpu.status,
                        3 if vals[3].is_none() => "Первый замер…",
                        _ if vals[i].is_none() => "Нет данных",
                        0..=2 => &self.names[i],
                        3 => "Все логические ядра",
                        4 => "Графический процессор",
                        _ => &self.names[3],
                    };
                    if self.hud.options.details {
                        text(&p, x + 19., y + 112., detail, 14., DIM, false);
                    }
                    if self.hud.options.curves && vals[i].is_some() {
                        self.plot(&p, rect(x + 134., y + 55., bw - 154., 40.), i, false);
                    }
                }
                let i = self.selected;
                let c = self.color(i, COLORS[i]);
                let unit = if i >= 2 { "%" } else { "°C" };
                let boxr = rect(28., 386., w - 56., h - 436.);
                p.rect_filled(boxr, 17., PANEL);
                text(
                    &p,
                    51.,
                    420.,
                    format!("{}  ·  {}", NAMES[i], unit),
                    20.,
                    TXT,
                    true,
                );
                for (n, x, label) in [(60, w - 205., "1 мин"), (300, w - 126., "5 мин")] {
                    if button(ui, rect(x, 403., 74., 34.), label, label, self.span == n) {
                        self.span = n;
                    }
                }
                let r = rect(89., 464., w - 151., h - 612.);
                for j in 0..=4 {
                    let y = r.bottom() - r.height() * j as f32 / 4.;
                    p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], (1., LINE));
                    text(
                        &p,
                        51.,
                        y,
                        j * if i >= 2 { 25 } else { 30 },
                        13.,
                        DIM,
                        false,
                    );
                    let x = r.left() + r.width() * j as f32 / 4.;
                    p.text(
                        pos2(x, r.bottom() + 19.),
                        Align2::CENTER_CENTER,
                        if j == 4 {
                            "Сейчас".into()
                        } else {
                            format!("−{} с", self.span * (4 - j) / 4)
                        },
                        FontId::proportional(13.),
                        DIM,
                    );
                }
                self.plot(&p, r, i, true);
                let history: Vec<_> = self
                    .hist
                    .iter()
                    .rev()
                    .take(self.span / self.hud.options.seconds)
                    .filter_map(|row| row[i])
                    .collect();
                if history.is_empty() {
                    p.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "Ожидание показаний датчика",
                        FontId::proportional(16.),
                        DIM,
                    );
                } else {
                    let stats = [
                        history.iter().copied().fold(f32::MAX, f32::min),
                        history.iter().sum::<f32>() / history.len() as f32,
                        history.iter().copied().fold(0., f32::max),
                    ];
                    for (k, label) in ["Минимум", "Среднее", "Максимум"].iter().enumerate()
                    {
                        let x = 52. + k as f32 * bw;
                        text(&p, x, h - 79., label, 14., DIM, false);
                        text(
                            &p,
                            x + 89.,
                            h - 80.,
                            format!("{:.1} {unit}", stats[k]),
                            16.,
                            c,
                            true,
                        );
                    }
                }
                p.circle_filled(pos2(34., h - 25.), 4., if self.paused { DIM } else { a });
                text(
                    &p,
                    47.,
                    h - 26.,
                    if self.paused {
                        "Графики на паузе"
                    } else {
                        match self.hud.options.seconds {
                            2 => "Обновление каждые 2 секунды",
                            5 => "Обновление каждые 5 секунд",
                            _ => "Обновление каждую секунду",
                        }
                    },
                    13.,
                    DIM,
                    false,
                );
                p.text(
                    pos2(w - 28., h - 26.),
                    Align2::RIGHT_CENTER,
                    if self.updates.status.starts_with("Доступна") {
                        &self.updates.status
                    } else {
                        "Выбери карточку, чтобы сменить график"
                    },
                    FontId::proportional(13.),
                    DIM,
                );
            });
        self.settings_dialog(ctx);
    }
}
fn main() -> eframe::Result {
    let viewport = ViewportBuilder::default()
        .with_transparent(true)
        .with_icon(IconData {
            rgba: include_bytes!(concat!(env!("OUT_DIR"), "/pulse.rgba")).to_vec(),
            width: 64,
            height: 64,
        })
        .with_inner_size([938., 758.])
        .with_min_inner_size([840., 690.]);
    eframe::run_native(
        "Pulse 1.1.0",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
