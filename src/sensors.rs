use libloading::Library;
use std::{
    ptr::null_mut,
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Memory::*, SystemInformation::*},
    UI::Shell::ShellExecuteW,
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
type ReadTemp = unsafe extern "C" fn(*mut std::ffi::c_void, u32, *mut u32) -> i32;
pub struct Gpu {
    _lib: Library,
    device: *mut std::ffi::c_void,
    read: ReadTemp,
    pub name: String,
}
impl Gpu {
    pub fn open() -> Option<Self> {
        unsafe {
            let lib = Library::new(
                std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/nvml.dll"),
            )
            .ok()?;
            let init = lib
                .get::<unsafe extern "C" fn() -> i32>(b"nvmlInit_v2")
                .ok()?;
            let get = lib
                .get::<unsafe extern "C" fn(u32, *mut *mut std::ffi::c_void) -> i32>(
                    b"nvmlDeviceGetHandleByIndex_v2",
                )
                .ok()?;
            let name = lib
                .get::<unsafe extern "C" fn(*mut std::ffi::c_void, *mut i8, u32) -> i32>(
                    b"nvmlDeviceGetName",
                )
                .ok()?;
            let read = *lib.get::<ReadTemp>(b"nvmlDeviceGetTemperature").ok()?;
            let mut device = null_mut();
            let mut buf = [0i8; 128];
            if init() != 0 || get(0, &mut device) != 0 || name(device, buf.as_mut_ptr(), 128) != 0 {
                return None;
            }
            let name = std::ffi::CStr::from_ptr(buf.as_ptr())
                .to_string_lossy()
                .replace("NVIDIA GeForce ", "")
                .replace(" Laptop GPU", " Laptop");
            Some(Self {
                _lib: lib,
                device,
                read,
                name,
            })
        }
    }
    pub fn temp(&self) -> Option<f32> {
        let mut t = 0;
        (unsafe { (self.read)(self.device, 0, &mut t) } == 0 && t > 0 && t < 130)
            .then_some(t as f32)
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            if let Ok(f) = self
                ._lib
                .get::<unsafe extern "C" fn() -> i32>(b"nvmlShutdown")
            {
                f();
            }
        }
    }
}
pub fn ram() -> Option<(f32, f32)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 || m.ullTotalPhys == 0 {
        return None;
    }
    Some((
        100. * (m.ullTotalPhys - m.ullAvailPhys) as f32 / m.ullTotalPhys as f32,
        m.ullTotalPhys as f32 / 1073741824.,
    ))
}
pub struct Cpu {
    map: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    seq: u32,
    last: Instant,
    pub status: &'static str,
}
impl Cpu {
    pub fn new() -> Self {
        unsafe {
            let key = wide(&format!("Local\\PulseDataV1_{}", std::process::id()));
            let map = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                null_mut(),
                PAGE_READWRITE,
                0,
                32,
                key.as_ptr(),
            );
            let view = MapViewOfFile(map, FILE_MAP_READ, 0, 0, 32);
            Self {
                map,
                view,
                seq: 0,
                last: Instant::now(),
                status: "Подключить датчик",
            }
        }
    }
    pub fn start(&mut self, gpu: bool, basic: bool) {
        let path = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("sensor/PulseSensor.exe");
        if !path.exists() || self.view.Value.is_null() {
            self.status = "Модуль недоступен";
            return;
        }
        let ok = unsafe {
            ShellExecuteW(
                null_mut(),
                wide(if basic { "open" } else { "runas" }).as_ptr(),
                wide(&path.to_string_lossy()).as_ptr(),
                wide(&format!(
                    "{} {} {}",
                    std::process::id(),
                    if gpu { "gpu" } else { "" },
                    if basic { "basic" } else { "" }
                ))
                .as_ptr(),
                wide(&path.parent().unwrap().to_string_lossy()).as_ptr(),
                0,
            )
        } as usize
            > 32;
        self.status = if ok {
            "Подключение…"
        } else {
            "Повторить подключение"
        };
        self.last = Instant::now();
    }
    pub fn read(&mut self) -> Snapshot {
        if self.view.Value.is_null() {
            return Snapshot::default();
        }
        let cells = self.view.Value.cast::<AtomicU32>();
        let word = |i: usize| unsafe { (*cells.add(i)).load(Ordering::SeqCst) };
        for _ in 0..4 {
            let seq = word(1);
            if seq != self.seq && seq % 2 == 0 {
                self.seq = seq;
                self.last = Instant::now();
                self.status = "Нет показаний";
            }
            if self.last.elapsed().as_secs() > 6 {
                self.status = "Подключить датчик";
                break;
            }
            if seq == 0 {
                break;
            }
            if seq % 2 != 0 {
                std::hint::spin_loop();
                continue;
            }
            let raw = [0, 2, 3, 4, 5].map(|i| f32::from_bits(word(i)));
            let kind = word(6);
            if seq == word(1) {
                return decode(raw, kind);
            }
        }
        Snapshot::default()
    }
}
#[derive(Default)]
pub struct Snapshot {
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    pub load: Option<f32>,
    pub memory: Option<(f32, f32)>,
    pub label: Option<&'static str>,
}
fn decode([cpu, gpu, load, used, total]: [f32; 5], kind: u32) -> Snapshot {
    let temp = |v: f32| (v > 0. && v < 130.).then_some(v);
    let label = match kind {
        1 => Some("AMD Radeon"),
        2 => Some("Intel Graphics"),
        3 => Some("NVIDIA"),
        _ => None,
    };
    Snapshot {
        cpu: temp(cpu),
        gpu: temp(gpu),
        load: (0.0..=100.0).contains(&load).then_some(load),
        memory: (total.is_finite() && total > 0. && used >= 0. && used <= total)
            .then(|| (used * 100. / total, total / 1024.)),
        label,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn amd() {
        let s = decode([65., 55., 0., 4096., 8192.], 1);
        assert_eq!(s.memory, Some((50., 8.)));
        assert_eq!(s.load, Some(0.));
        assert_eq!(s.cpu, Some(65.));
    }
    #[test]
    fn integrated() {
        let s = decode([56., 0., 32., -1., -1.], 2);
        assert_eq!(s.label, Some("Intel Graphics"));
        assert!(s.memory.is_none() && s.gpu.is_none());
    }
    #[test]
    fn invalid() {
        let s = decode([f32::NAN, -1., 101., 5., 4.], 3);
        assert!(s.cpu.is_none() && s.load.is_none() && s.memory.is_none());
    }
}
impl Drop for Cpu {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.view);
            CloseHandle(self.map);
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: u32,
    memory: u32,
}
#[repr(C)]
#[derive(Default)]
struct DeviceMemory {
    total: u64,
    free: u64,
    used: u64,
}
impl Gpu {
    pub fn load(&self) -> Option<f32> {
        type Rates = unsafe extern "C" fn(*mut std::ffi::c_void, *mut Utilization) -> i32;
        let mut rates = Utilization::default();
        unsafe {
            let read = self
                ._lib
                .get::<Rates>(b"nvmlDeviceGetUtilizationRates")
                .ok()?;
            (read(self.device, &mut rates) == 0 && rates.gpu <= 100).then_some(rates.gpu as f32)
        }
    }
    pub fn vram(&self) -> Option<(f32, f32)> {
        // NVML v2 separates driver-reserved memory from application usage.
        #[repr(C)]
        #[derive(Default)]
        struct MemoryV2 {
            version: u32,
            total: u64,
            reserved: u64,
            free: u64,
            used: u64,
        }
        type ReadV2 = unsafe extern "C" fn(*mut std::ffi::c_void, *mut MemoryV2) -> i32;
        type Mem = unsafe extern "C" fn(*mut std::ffi::c_void, *mut DeviceMemory) -> i32;
        let mut m = DeviceMemory::default();
        unsafe {
            if let Ok(read) = self._lib.get::<ReadV2>(b"nvmlDeviceGetMemoryInfo_v2") {
                let mut info = MemoryV2 {
                    version: (2 << 24) | std::mem::size_of::<MemoryV2>() as u32,
                    ..Default::default()
                };
                if read(self.device, &mut info) == 0 {
                    m.total = info.total;
                    m.used = info.used;
                }
            }
            if m.total == 0 {
                let read = self._lib.get::<Mem>(b"nvmlDeviceGetMemoryInfo").ok()?;
                if read(self.device, &mut m) != 0 {
                    return None;
                }
            }
        }
        if m.total == 0 || m.used > m.total {
            return None;
        }
        Some((
            100. * m.used as f32 / m.total as f32,
            m.total as f32 / 1073741824.,
        ))
    }
}
#[derive(Default)]
pub struct CpuLoad(Option<(u64, u64)>);
impl CpuLoad {
    pub fn read(&mut self) -> Option<f32> {
        use windows_sys::Win32::System::Threading::GetSystemTimes;
        let mut times = [FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        }; 3];
        let ptr = times.as_mut_ptr();
        if unsafe { GetSystemTimes(ptr, ptr.add(1), ptr.add(2)) } == 0 {
            return None;
        }
        let [idle, kernel, user] =
            times.map(|t| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime));
        // Kernel time includes idle time on Windows.
        let total = kernel + user;
        let (old_total, old_idle) = self.0.replace((total, idle))?;
        let elapsed = total.checked_sub(old_total)?;
        let busy = elapsed.checked_sub(idle.checked_sub(old_idle)?)?;
        (elapsed > 0).then(|| 100. * busy as f32 / elapsed as f32)
    }
}
