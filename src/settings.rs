use super::*;
const TABS: [&str; 7] = [
    "Основные",
    "Внешний вид",
    "Игровой режим",
    "Датчики",
    "Уведомления",
    "Обновления",
    "О программе",
];
fn switch(ui: &mut Ui, x: f32, y: f32, label: &str, value: &mut bool) {
    let r = rect(x, y - 20., 558., 40.);
    let h = ui
        .interact(r, Id::new(label), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if h.clicked() {
        *value = !*value
    }
    let p = ui.painter();
    text(
        p,
        x,
        y,
        label,
        16.,
        if h.hovered() { COLORS[0] } else { TXT },
        false,
    );
    p.rect_filled(
        rect(x + 512., y - 12., 46., 24.),
        12.,
        if *value { COLORS[0] } else { LINE },
    );
    p.circle_filled(
        pos2(x + if *value { 546. } else { 524. }, y),
        8.,
        if *value { BG } else { DIM },
    );
}
impl App {
    pub fn settings_dialog(&mut self, ctx: &Context) {
        let Some(mut opt) = self.edit else { return };
        let mut done = false;
        let mut launch = false;
        let mut cancel = false;
        let modal = Modal::new(Id::new("settings"))
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(18.)
                    .corner_radius(18.)
                    .stroke((1., LINE)),
            )
            .backdrop_color(Color32::from_black_alpha(180));
        let modal = modal.show(ctx, |ui| {
            let visuals = &mut ui.visuals_mut().widgets;
            visuals.inactive.bg_fill = BG;
            visuals.inactive.weak_bg_fill = BG;
            visuals.inactive.fg_stroke.color = COLORS[0];
            visuals.inactive.corner_radius = CornerRadius::same(7);
            visuals.hovered.weak_bg_fill = LINE;
            let (r, _) = ui.allocate_exact_size(vec2(764., 484.), Sense::hover());
            let p = ui.painter().clone();
            let a = r.left();
            let b = r.top();
            let x = a + 198.;
            let y = b + 60.;
            let accent = COLORS[0];
            p.rect_filled(rect(a, b, 174., 484.), 13., BG);
            text(&p, a + 16., b + 31., "Настройки", 20., TXT, true);
            for (i, name) in TABS.iter().enumerate() {
                if button(
                    ui,
                    rect(a + 8., b + 68. + i as f32 * 49., 158., 40.),
                    &format!("tab{i}"),
                    name,
                    self.tab == i,
                ) {
                    self.tab = i;
                }
            }
            text(
                &p,
                a + 18.,
                b + 458.,
                concat!("Pulse   ", env!("CARGO_PKG_VERSION")),
                14.,
                DIM,
                false,
            );
            text(&p, x, b + 27., TABS[self.tab], 23., TXT, true);
            cancel = button(ui, rect(x + 516., b + 7., 42., 36.), "dismiss", "×", false);
            p.line_segment([pos2(x, b + 55.), pos2(x + 558., b + 55.)], (1., LINE));
            let hint = |n: f32, s: &str| text(&p, x, y + n, s, 14., DIM, false);
            match self.tab {
                0 => {
                    switch(
                        ui,
                        x,
                        y + 34.,
                        "Запускать при входе в Windows",
                        &mut opt.startup,
                    );
                    hint(
                        65.,
                        "Автозапуск без повышения прав. Часть датчиков может быть недоступна.",
                    );
                    switch(ui, x, y + 110., "Сворачивать в трей", &mut opt.minimize);
                    switch(
                        ui,
                        x,
                        y + 158.,
                        "При закрытии окна оставлять Pulse в трее",
                        &mut opt.close,
                    );
                    hint(
                        191.,
                        "Чтобы завершить работу, выбери «Выход» в меню значка Pulse.",
                    );
                    text(&p, x, y + 242., "При запуске", 16., TXT, true);
                    for (i, name) in ["Главное окно", "В трее", "Мини-панель"].iter().enumerate()
                    {
                        if button(
                            ui,
                            rect(x + i as f32 * 189., y + 269., 179., 40.),
                            name,
                            name,
                            opt.mode == i as u8,
                        ) {
                            opt.mode = i as u8
                        }
                    }
                    if !self.tray.active() {
                        hint(333., "Трей недоступен. Pulse останется в окне.")
                    }
                }
                1 => {
                    switch(
                        ui,
                        x,
                        y + 36.,
                        "Показывать мини-графики на карточках",
                        &mut opt.curves,
                    );
                    switch(
                        ui,
                        x,
                        y + 86.,
                        "Показывать сведения о датчиках и памяти",
                        &mut opt.details,
                    );
                    switch(
                        ui,
                        x,
                        y + 136.,
                        "При запуске закреплять окно поверх остальных",
                        &mut opt.pin,
                    );
                    hint(176., "График при запуске");
                    hint(273., "Значок в трее");
                    for (n, label) in ["Логотип", "CPU  °C", "GPU  °C"].iter().enumerate()
                    {
                        if button(
                            ui,
                            rect(x + n as f32 * 188., y + 297., 178., 37.),
                            label,
                            label,
                            opt.badge == n as u8,
                        ) {
                            opt.badge = n as u8
                        }
                    }
                    for (n, x0, label) in [(60, x, "1 минута"), (300, x + 180., "5 минут")]
                    {
                        if button(
                            ui,
                            rect(x0, y + 200., 170., 40.),
                            label,
                            label,
                            opt.span == n,
                        ) {
                            opt.span = n
                        }
                    }
                }
                2 => {
                    text(&p, x, y + 49., "Расположение", 15., TXT, true);
                    text(&p, x + 304., y + 49., "Прозрачность фона", 15., TXT, true);
                    let area = rect(x, y + 70., 274., 154.);
                    let hit = ui
                        .interact(area, Id::new("map"), Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::Grab);
                    let bounds = area.shrink(5.);
                    let size = vec2(34., 17.);
                    let travel = bounds.size() - size;
                    if (hit.clicked() || hit.dragged())
                        && let Some(q) = hit.interact_pointer_pos()
                    {
                        let rel = (q - bounds.min - size * 0.5) / travel;
                        opt.x = (rel.x.clamp(0., 1.) * 10000.).round() as u16;
                        opt.y = (rel.y.clamp(0., 1.) * 10000.).round() as u16;
                    }
                    p.rect_filled(area, 9., BG);
                    p.rect_stroke(area, 9., (1., LINE), StrokeKind::Inside);
                    for j in 1..4 {
                        let t = j as f32 / 4.;
                        p.line_segment(
                            [area.lerp_inside(vec2(t, 0.)), area.lerp_inside(vec2(t, 1.))],
                            (1., LINE),
                        );
                        p.line_segment(
                            [area.lerp_inside(vec2(0., t)), area.lerp_inside(vec2(1., t))],
                            (1., LINE),
                        );
                    }
                    let tile = Rect::from_min_size(
                        bounds.min + travel * vec2(opt.x as f32, opt.y as f32) / 10000.,
                        size,
                    );
                    p.rect_filled(tile, 4., accent);
                    for dy in [5., 9., 13.] {
                        p.line_segment(
                            [tile.min + vec2(6., dy), tile.min + vec2(28., dy)],
                            (1.5, BG),
                        );
                    }
                    text(
                        &p,
                        x,
                        y + 241.,
                        "Перетащи панель или нажми на схему",
                        13.,
                        DIM,
                        false,
                    );
                    let slider = rect(x + 304., y + 69., 254., 28.);
                    let bar = slider.shrink2(vec2(7., 0.));
                    let hit = ui
                        .interact(slider, Id::new("alpha"), Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if (hit.clicked() || hit.dragged())
                        && let Some(q) = hit.interact_pointer_pos()
                    {
                        opt.transparency =
                            (((q.x - bar.left()) / bar.width()).clamp(0., 1.) * 100.).round() as u8;
                    }
                    let knob = bar.lerp_inside(vec2(opt.transparency as f32 / 100., 0.5));
                    p.line_segment([bar.left_center(), bar.right_center()], (5., LINE));
                    p.line_segment([bar.left_center(), knob], (5., accent));
                    p.circle_filled(knob, 7., accent);
                    p.text(
                        pos2(r.right(), y + 49.),
                        Align2::RIGHT_CENTER,
                        format!("{} %", opt.transparency),
                        FontId::proportional(15.),
                        accent,
                    );
                    let preview = rect(x + 304., y + 106., 254., 128.);
                    p.rect_filled(preview, 9., Color32::from_rgb(77, 102, 135));
                    p.add(Shape::convex_polygon(
                        vec![
                            preview.left_bottom(),
                            preview.center() + vec2(13., -36.),
                            preview.right_bottom(),
                        ],
                        Color32::from_rgb(48, 68, 95),
                        Stroke::NONE,
                    ));
                    let origin = preview.min + vec2(18., 10.);
                    p.rect_filled(
                        Rect::from_min_size(origin, vec2(218., 108.)),
                        0.,
                        opt.fill(),
                    );
                    self.paint_values(&p, origin);

                    hint(
                        290.,
                        if self.hud.registered {
                            "Показать или скрыть панель     Ctrl + Shift + F10"
                        } else {
                            "Сочетание занято. Для возврата дважды нажми на панель."
                        },
                    );
                    hint(321., "Для игр используй оконный режим без рамки.");
                }
                3 => {
                    text(
                        &p,
                        x,
                        y + 33.,
                        "Интервал обновления показаний",
                        16.,
                        TXT,
                        true,
                    );
                    for (i, n) in [1, 2, 5].into_iter().enumerate() {
                        let label = format!("{n} с");
                        if button(
                            ui,
                            rect(x + 129. * i as f32, y + 61., 119., 36.),
                            &label,
                            &label,
                            opt.seconds == n,
                        ) {
                            opt.seconds = n
                        }
                    }
                    hint(
                        124.,
                        "После смены интервала графики начнут заполняться заново.",
                    );
                    for i in 0..6 {
                        let col = i % 2;
                        let xx = x + col as f32 * 287.;
                        let yy = y + 185. + (i / 2) as f32 * 55.;
                        let v = self.hist.back().and_then(|r| r[i]);
                        text(&p, xx, yy, NAMES[i], 15., TXT, false);
                        p.text(
                            pos2(xx + 263., yy),
                            Align2::RIGHT_CENTER,
                            v.map(|n| format!("{n:.0} {}", if i < 2 { "°C" } else { "%" }))
                                .unwrap_or("—".into()),
                            FontId::proportional(16.),
                            COLORS[i],
                        );
                    }
                    hint(338., "Прочерк означает, что показания пока недоступны.");
                }
                4 => {
                    switch(
                        ui,
                        x,
                        y + 26.,
                        "Предупреждать при достижении порога",
                        &mut opt.alerts,
                    );
                    switch(
                        ui,
                        x,
                        y + 69.,
                        "Звук системного уведомления",
                        &mut opt.sound,
                    );
                    for i in 0..6 {
                        let xx = x + (i % 2) as f32 * 285.;
                        let yy = y + 126. + (i / 2) as f32 * 65.;
                        let hit = ui
                            .interact(
                                rect(xx, yy - 17., 163., 35.),
                                Id::new(("limit", i)),
                                Sense::click(),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if hit.clicked() {
                            opt.enabled[i] = !opt.enabled[i]
                        }
                        p.rect_filled(
                            rect(xx, yy - 8., 16., 16.),
                            4.,
                            if opt.enabled[i] { accent } else { LINE },
                        );
                        if opt.enabled[i] {
                            p.line_segment([pos2(xx + 3., yy), pos2(xx + 7., yy + 4.)], (2., BG));
                            p.line_segment(
                                [pos2(xx + 7., yy + 4.), pos2(xx + 13., yy - 4.)],
                                (2., BG),
                            );
                        }
                        text(&p, xx + 23., yy, NAMES[i], 13.5, TXT, false);
                        ui.put(
                            rect(xx + 171., yy - 16., 92., 32.),
                            DragValue::new(&mut opt.limits[i])
                                .range(1..=if i < 2 { 120 } else { 100 })
                                .suffix(if i < 2 { " °C" } else { " %" }),
                        );
                    }
                    hint(
                        302.,
                        "Нажми на число для ввода. Жёлтый цвет — за 5 единиц до порога.",
                    );
                    if button(
                        ui,
                        rect(x, y + 326., 204., 34.),
                        "preview",
                        "Проверить уведомление",
                        false,
                    ) {
                        self.tray.notify(
                            "Pulse · Проверка",
                            "Уведомления работают. Это тест.",
                            opt.sound,
                        )
                    }
                    text(
                        &p,
                        x + 221.,
                        y + 343.,
                        "Звук зависит от настроек Windows.",
                        14.,
                        DIM,
                        false,
                    );
                }
                5 => {
                    switch(
                        ui,
                        x,
                        y + 35.,
                        "Проверять GitHub при запуске",
                        &mut opt.check,
                    );
                    hint(84., "Pulse проверяет номер последнего публичного релиза.");
                    hint(111., "Показания датчиков остаются на компьютере.");
                    hint(138., "Скачивание и установка — вручную.");
                    text(
                        &p,
                        x,
                        y + 194.,
                        concat!("Установлена версия ", env!("CARGO_PKG_VERSION")),
                        17.,
                        TXT,
                        true,
                    );
                    text(&p, x, y + 232., &self.updates.status, 15., accent, false);
                    if button(
                        ui,
                        rect(x, y + 275., 204., 40.),
                        "check",
                        "Проверить сейчас",
                        true,
                    ) {
                        self.updates.check(ctx)
                    }
                    if button(
                        ui,
                        rect(x + 218., y + 275., 210., 40.),
                        "release",
                        "Открыть релиз на GitHub",
                        false,
                    ) {
                        ctx.open_url(OpenUrl::new_tab(updates::LATEST))
                    }
                }
                _ => {
                    text(
                        &p,
                        x,
                        y + 53.,
                        concat!("Pulse  ", env!("CARGO_PKG_VERSION")),
                        31.,
                        accent,
                        true,
                    );
                    hint(110., "Мониторинг компьютера для Windows 10 и 11 x64");
                    hint(148., "Исходный код Pulse распространяется по лицензии MIT.");
                    hint(
                        181.,
                        "Датчики используют LibreHardwareMonitor, PawnIO и NVIDIA NVML.",
                    );
                    hint(
                        214.,
                        "Условия сторонних компонентов находятся в папке licenses.",
                    );
                    if button(
                        ui,
                        rect(x, y + 265., 235., 40.),
                        "github",
                        "github.com/Zeexot/Pulse",
                        true,
                    ) {
                        ctx.open_url(OpenUrl::new_tab(updates::PROJECT))
                    }
                }
            }
            if self.save_failed {
                text(
                    &p,
                    x,
                    y + 375.,
                    "Не удалось сохранить настройки. Проверь права на запись.",
                    14.,
                    COLORS[2],
                    false,
                );
            }
            if button(
                ui,
                rect(x, y + 388., 119., 36.),
                "reset",
                "Сбросить всё",
                false,
            ) {
                opt = Settings::default()
            }
            if button(
                ui,
                rect(
                    x + if self.tab == 2 { 211. } else { 422. },
                    y + 388.,
                    136.,
                    36.,
                ),
                "save",
                "Сохранить",
                true,
            ) {
                done = true
            }
            if self.tab == 2
                && button(
                    ui,
                    rect(x + 355., y + 388., 203., 36.),
                    "apply",
                    "Сохранить и открыть мини",
                    false,
                )
            {
                done = true;
                launch = true
            }
        });
        if done {
            let old = self.hud.options;
            self.save_failed = opt.save(old).is_err();
            if !self.save_failed {
                if opt.seconds != old.seconds {
                    self.hist.clear();
                    self.next = Instant::now();
                    self.load = CpuLoad::default();
                }
                if opt.span != old.span {
                    self.span = opt.span
                }
                if opt.pin != old.pin {
                    self.top = opt.pin;
                    self.window_level(ctx)
                }
                if opt.enabled != old.enabled
                    || opt.limits != old.limits
                    || opt.alerts != old.alerts
                {
                    self.alerts = Default::default()
                }
                self.hud.options = opt;
                self.edit = None;
                if launch {
                    self.toggle_hud(ctx)
                }
                return;
            }
        }
        if cancel || modal.should_close() {
            self.edit = None;
            self.save_failed = false
        } else {
            self.edit = Some(opt)
        }
    }
}
