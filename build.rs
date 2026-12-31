use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/Pulse.ico");
    println!("cargo:rerun-if-changed=assets/Pulse.rc");
    println!("cargo:rerun-if-env-changed=RC");
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| {
            fs::read_dir(sdk)
                .ok()?
                .flatten()
                .map(|d| d.path().join("x64/rc.exe"))
                .filter(|p| p.exists())
                .max()
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Pulse.res");
    // eframe assigns its own window icons after startup. Supply the same 64px
    // image as in our Windows resources, converted from bottom-up BGRA to RGBA.
    let ico = fs::read("assets/Pulse.ico").unwrap();
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let entry = ico[6..]
        .chunks_exact(16)
        .take(count)
        .find(|e| e[0] == 64 && e[1] == 64)
        .unwrap();
    let start = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
    assert_eq!(ico[start], 40, "Expected BITMAPINFOHEADER");
    let mut rgba = Vec::new();
    for row in ico[start + 40..start + 40 + 64 * 64 * 4]
        .chunks_exact(64 * 4)
        .rev()
    {
        for c in row.chunks_exact(4) {
            rgba.extend([c[2], c[1], c[0], c[3]]);
        }
    }
    fs::write(out.with_file_name("pulse.rgba"), rgba).unwrap();
    let status = Command::new(rc)
        .current_dir("assets")
        .args(["/nologo", "/fo"])
        .arg(&out)
        .arg("Pulse.rc")
        .status()
        .expect("Windows SDK rc.exe required");
    assert!(status.success(), "Could not compile Pulse.rc");
    println!("cargo:rustc-link-arg-bin=pulse={}", out.display());
}
