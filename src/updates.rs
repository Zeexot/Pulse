use super::*;
use std::{
    os::windows::process::CommandExt,
    process::Command,
    sync::mpsc::{self, Receiver},
};
pub const PROJECT: &str = "https://github.com/Zeexot/Pulse";
pub const LATEST: &str = "https://github.com/Zeexot/Pulse/releases/latest";
fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.split('.');
    let mut v = [0; 3];
    for n in &mut v {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(v)
}
fn result(link: &str) -> Option<String> {
    let tag = link
        .trim()
        .strip_prefix(PROJECT)?
        .strip_prefix("/releases/tag/v")?;
    let latest = version(tag)?;
    if latest > version(env!("CARGO_PKG_VERSION"))? {
        Some(format!("Доступна версия {tag}"))
    } else {
        Some(format!("Новых версий нет. На GitHub опубликована {tag}."))
    }
}
fn fetch() -> Option<String> {
    // Request headers only, without following a redirect or executing downloaded content.
    let curl = std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe");
    let out = Command::new(curl)
        .args([
            "-q",
            "--silent",
            "--fail",
            "--head",
            "--max-time",
            "12",
            "--output",
            "NUL",
            "--write-out",
            "%{redirect_url}",
            LATEST,
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    result(std::str::from_utf8(&out.stdout).ok()?)
}
#[derive(Default)]
pub struct Updates {
    pub status: String,
    rx: Option<Receiver<Option<String>>>,
}
impl Updates {
    pub fn check(&mut self, ctx: &Context) {
        if self.rx.is_some() {
            return;
        }
        self.status = "Проверяем GitHub…".into();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(fetch());
            ctx.request_repaint();
        });
    }
    pub fn poll(&mut self, tray: &desktop::Tray) {
        if let Some(rx) = &self.rx
            && let Ok(msg) = rx.try_recv()
        {
            self.rx = None;
            self.status =
                msg.unwrap_or_else(|| "Нет ответа от GitHub. Повтори проверку позже.".into());
            if self.status.starts_with("Доступна") {
                tray.notify("Обновление Pulse", &self.status, false)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_only() {
        for bad in ["2.0.0-beta", "1.2", "4.1.0.0", "9.0.0/evil"] {
            assert!(version(bad).is_none())
        }
        assert!(result("https://example.org/releases/tag/v9.0.0").is_none());
    }
    #[test]
    fn numeric_order() {
        assert!(version("1.10.0") > version("1.9.9"));
        assert!(
            result(&format!("{PROJECT}/releases/tag/v1.0.1"))
                .unwrap()
                .starts_with("Новых")
        );
    }
    #[test]
    #[ignore = "Live GitHub"]
    fn github() {
        println!("{}", fetch().unwrap())
    }
}
