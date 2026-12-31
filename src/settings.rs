use super::*;
use std::path::PathBuf;
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Settings {
    pub x: u16,
    pub y: u16,
    pub transparency: u8,
}
impl Settings {
    fn path() -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("Pulse")
                .join("panel.txt"),
        )
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|s| {
                let mut fields = s.split_whitespace();
                Some(Self {
                    x: fields.next()?.parse::<u16>().ok()?.min(10000),
                    y: fields.next()?.parse::<u16>().ok()?.min(10000),
                    transparency: fields.next()?.parse::<u8>().ok()?.min(100),
                })
            })
            .unwrap_or_default()
    }
    fn save(self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::other("LOCALAPPDATA"))?;
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(
            path,
            format!("{} {} {}\n", self.x, self.y, self.transparency),
        )
    }
    pub fn fill(self) -> Color32 {
        Color32::from_rgba_unmultiplied(
            BG.r(),
            BG.g(),
            BG.b(),
            ((100 - self.transparency) as f32 * 2.55).round() as u8,
        )
    }
}
impl App {
    pub fn settings_dialog(&mut self, ctx: &Context) {
        let Some(mut opt) = self.edit else { return };
        let mut done = false;
        let mut launch = false;
        let modal = Modal::new(Id::new("panel_options"))
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(24.)
                    .corner_radius(18.)
                    .stroke((1., LINE)),
            )
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(558., 316.), Sense::hover());
                let x = r.left();
                let y = r.top();
                let p = ui.painter().clone();
                let accent = COLORS[0];
                text(&p, x, y + 12., "Компактная панель", 21., TXT, true);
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
                if button(ui, rect(x, y + 278., 104., 36.), "reset", "Сбросить", false) {
                    opt = Settings::default();
                }
                if button(
                    ui,
                    rect(x + 229., y + 278., 114., 36.),
                    "save",
                    "Сохранить",
                    false,
                ) {
                    done = true;
                }
                if button(
                    ui,
                    rect(x + 352., y + 278., 206., 36.),
                    "apply",
                    "Применить и открыть мини",
                    true,
                ) {
                    done = true;
                    launch = true;
                }
                if self.save_failed {
                    text(
                        &p,
                        x,
                        y + 262.,
                        "Не удалось сохранить настройки на диске",
                        13.,
                        COLORS[2],
                        false,
                    );
                }
                if button(ui, rect(x + 518., y - 6., 40., 34.), "dismiss", "×", false) {
                    self.edit = None;
                }
            });
        if done {
            self.save_failed = opt.save().is_err();
            self.hud.options = opt;
            self.edit = self.save_failed.then_some(opt);
            if launch && !self.save_failed {
                self.toggle_hud(ctx);
            }
        } else if modal.should_close() {
            self.edit = None;
        } else if self.edit.is_some() {
            self.edit = Some(opt);
        }
    }
}
