use super::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub x: u16,
    pub y: u16,
    pub transparency: u8,
    #[serde(skip)]
    pub startup: bool,
    pub minimize: bool,
    pub close: bool,
    pub mode: u8,
    pub badge: u8,
    pub pin: bool,
    pub seconds: usize,
    pub span: usize,
    pub curves: bool,
    pub details: bool,
    pub limits: [u8; 6],
    pub enabled: [bool; 6],
    pub alerts: bool,
    pub sound: bool,
    pub check: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            transparency: 0,
            startup: false,
            minimize: false,
            close: false,
            mode: 0,
            badge: 0,
            pin: false,
            seconds: 1,
            span: 60,
            curves: true,
            details: true,
            limits: [90, 85, 90, 95, 95, 90],
            enabled: [true, true, false, false, false, false],
            alerts: false,
            sound: false,
            check: false,
        }
    }
}
impl Settings {
    fn dir() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Pulse"))
    }
    fn legacy(s: &str) -> Option<Self> {
        let mut i = s.split_whitespace();
        Some(Self {
            x: i.next()?.parse().ok()?,
            y: i.next()?.parse().ok()?,
            transparency: i.next()?.parse().ok()?,
            ..Self::default()
        })
    }
    fn validate(mut self) -> Self {
        self.x = self.x.min(10000);
        self.y = self.y.min(10000);
        self.transparency = self.transparency.min(100);
        if ![1, 2, 5].contains(&self.seconds) {
            self.seconds = 1
        }
        if self.span != 300 {
            self.span = 60
        }
        if self.badge > 2 {
            self.badge = 0
        }
        if self.mode > 2 {
            self.mode = 0
        }
        for (i, n) in self.limits.iter_mut().enumerate() {
            *n = (*n).clamp(1, if i < 2 { 120 } else { 100 })
        }
        self
    }
    pub fn load() -> Self {
        let mut s = Self::dir()
            .and_then(|d| {
                std::fs::read(d.join("settings.json"))
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .or_else(|| Self::legacy(&std::fs::read_to_string(d.join("panel.txt")).ok()?))
            })
            .unwrap_or_default()
            .validate();
        s.startup = desktop::starts();
        s
    }
    pub fn save(self, old: Self) -> std::io::Result<()> {
        let path = Self::dir().ok_or_else(|| std::io::Error::other("LOCALAPPDATA"))?;
        std::fs::create_dir_all(&path)?;
        let tmp = path.join(format!("settings-{}.tmp", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec_pretty(&self)?)?;
        if self.startup != old.startup {
            desktop::startup(self.startup)?
        }
        if let Err(e) = std::fs::rename(tmp, path.join("settings.json")) {
            if self.startup != old.startup {
                let _ = desktop::startup(old.startup);
            }
            return Err(e);
        }
        Ok(())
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
#[derive(Default)]
pub struct Alerts {
    active: [bool; 6],
}
impl Alerts {
    pub fn observe(&mut self, s: Settings, row: [Option<f32>; 6]) -> String {
        let mut messages = vec![];
        for (i, v) in row.into_iter().enumerate() {
            let limit = s.limits[i] as f32;
            let Some(v) = v.filter(|v| s.alerts && s.enabled[i] && v.is_finite()) else {
                self.active[i] = false;
                continue;
            };
            if v >= limit && !self.active[i] {
                self.active[i] = true;
                messages.push(format!(
                    "{}  {v:.0} {}",
                    NAMES[i],
                    if i < 2 { "°C" } else { "%" }
                ))
            } else if v <= (limit - 3.).max(0.) {
                self.active[i] = false
            }
        }
        messages.join(" · ")
    }
}
impl App {
    pub fn color(&self, i: usize, base: Color32) -> Color32 {
        let s = self.hud.options;
        if s.alerts
            && s.enabled[i]
            && let Some(v) = self.hist.back().and_then(|r| r[i])
        {
            if v >= s.limits[i] as f32 {
                return Color32::from_rgb(255, 97, 112);
            }
            if v >= s.limits[i] as f32 - 5. {
                return Color32::from_rgb(255, 206, 94);
            }
        }
        base
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrate() {
        let s = Settings::legacy("720 9000 42\n").unwrap();
        assert_eq!((s.x, s.y, s.transparency), (720, 9000, 42));
        assert!(!s.startup && !s.check);
        assert!(Settings::legacy("a").is_none());
    }
    #[test]
    fn limits() {
        let s: Settings =
            serde_json::from_str(r#"{"x":11111,"seconds":0,"span":0,"transparency":123,"mode":9}"#)
                .unwrap();
        let s = s.validate();
        assert_eq!(
            (s.x, s.seconds, s.span, s.transparency, s.mode),
            (10000, 1, 60, 100, 0)
        );
    }
    #[test]
    fn config_roundtrip() {
        let s = Settings {
            close: true,
            seconds: 5,
            alerts: true,
            ..Default::default()
        };
        assert_eq!(
            s,
            serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap()
        );
    }
    #[test]
    fn alerts_rearm() {
        let mut a = Alerts::default();
        let s = Settings {
            alerts: true,
            ..Default::default()
        };
        for (n, fire) in [
            (89., false),
            (90., true),
            (93., false),
            (89., false),
            (91., false),
            (87., false),
            (92., true),
        ] {
            assert_eq!(
                !a.observe(s, [Some(n), None, None, None, None, None])
                    .is_empty(),
                fire
            )
        }
        assert!(a.observe(s, [None; 6]).is_empty());
        assert!(a.observe(Settings::default(), [Some(100.); 6]).is_empty())
    }
}
