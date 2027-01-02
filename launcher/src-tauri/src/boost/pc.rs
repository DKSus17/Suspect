// SPDX-License-Identifier: GPL-3.0-or-later
//! What Suspect Boost reads of Windows and the one thing it asks of a program: to close, as its own X does.
//! Every program is opened with the least right there is (`PROCESS_QUERY_LIMITED_INFORMATION`), none is ever ended,
//! and no privilege is asked for.

use super::Proc;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, FILETIME, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TokenStatistics, TokenUIAccess, TOKEN_ELEVATION, TOKEN_QUERY, TOKEN_STATISTICS};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Performance::*;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX2};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Services::*;
use windows::Win32::System::SystemInformation::{GetTickCount64, GetWindowsDirectoryW};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::*;

/// A card's address in Windows, high and low half: how its counters name it.
pub type Luid = (i32, u32);

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: a handle we opened, closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn open(pid: u32, more: PROCESS_ACCESS_RIGHTS) -> Option<Owned> {
    // SAFETY: plain values; the handle is ours to close.
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | more, false, pid) }.ok().map(Owned)
}

fn born(process: &Owned) -> Option<u64> {
    let (mut born, mut a, mut b, mut c) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    // SAFETY: a process handle and four out values, ours for the call.
    unsafe { GetProcessTimes(process.0, &mut born, &mut a, &mut b, &mut c) }.ok()?;
    Some(u64::from(born.dwHighDateTime) << 32 | u64::from(born.dwLowDateTime))
}

fn path(process: &Owned) -> Option<String> {
    let mut text = [0u16; 1024];
    let mut len = text.len() as u32;
    // SAFETY: the buffer and its length, ours for the call.
    unsafe { QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(text.as_mut_ptr()), &mut len) }.ok()?;
    Some(String::from_utf16_lossy(&text[..len as usize]))
}

// ---- the card's memory ----

/// What the programs hold of one card, in bytes: its own memory and the PC's it borrows.
#[derive(Clone, Debug, Default)]
pub struct CardUse {
    /// `None`: Windows gave no number, which is not a zero.
    pub dedicated: Option<u64>,
    pub shared: Option<u64>,
    /// What each program holds of the card's own memory.
    pub each: HashMap<u32, u64>,
}

/// `pid_1234_luid_0x00000000_0x0000D3A1_phys_0`, or the same without the program.
fn instance(name: &str) -> Option<(Option<u32>, Luid)> {
    let (pid, rest) = match name.strip_prefix("pid_") {
        Some(rest) => {
            let (pid, rest) = rest.split_once('_')?;
            (Some(pid.parse().ok()?), rest)
        }
        None => (None, name),
    };
    let mut parts = rest.strip_prefix("luid_")?.split('_');
    let mut half = || u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok();
    Some((pid, (half()? as i32, half()?)))
}

struct Query(PDH_HQUERY);
impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: a query we opened, closed once.
        unsafe { PdhCloseQuery(self.0) };
    }
}

/// One reading of Windows' own counters of the graphics cards (the ones the Task Manager shows): every maker's card, and
/// no administrator. By their English names, so in any language of Windows.
pub fn card_use(card: Luid) -> CardUse {
    let mut out = CardUse::default();
    let mut raw = PDH_HQUERY::default();
    // SAFETY: the query is closed by `Query`; its counters go with it.
    if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut raw) } != 0 {
        return out;
    }
    let query = Query(raw);
    let counter = |name: &str| {
        let mut counter = PDH_HCOUNTER::default();
        // SAFETY: an open query and a path of ours.
        (unsafe { PdhAddEnglishCounterW(query.0, &HSTRING::from(name), 0, &mut counter) } == 0).then_some(counter)
    };
    let all = counter(r"\GPU Adapter Memory(*)\Dedicated Usage");
    let all_shared = counter(r"\GPU Adapter Memory(*)\Shared Usage");
    // By program it is "Local Usage": Windows' "Dedicated Usage" is wrong there (Microsoft's KB 4490156; on a card of 8 GB
    // it adds up to 50 GB, where this one adds up to what the whole card says).
    let each = counter(r"\GPU Process Memory(*)\Local Usage");
    // SAFETY: an open query.
    if unsafe { PdhCollectQueryData(query.0) } != 0 {
        return out;
    }
    let sum = |counter: Option<PDH_HCOUNTER>| {
        let found: Vec<u64> = counter.map(values).unwrap_or_default().into_iter().filter(|(_, luid, _)| *luid == card).map(|(_, _, v)| v).collect();
        (!found.is_empty()).then(|| found.iter().sum())
    };
    out.dedicated = sum(all);
    out.shared = sum(all_shared);
    for (pid, luid, value) in each.map(values).unwrap_or_default() {
        if let (Some(pid), true) = (pid, luid == card) {
            *out.each.entry(pid).or_default() += value;
        }
    }
    out
}

fn values(counter: PDH_HCOUNTER) -> Vec<(Option<u32>, Luid, u64)> {
    let (mut size, mut count) = (0u32, 0u32);
    // SAFETY: the first call asks for the size alone; the second gets a buffer of it, aligned for its items, which the
    // names it points to live in as well.
    unsafe {
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut size, &mut count, None) != PDH_MORE_DATA {
            return Vec::new();
        }
        let mut data = vec![0u64; size as usize / 8 + 1];
        let items = data.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut size, &mut count, Some(items)) != 0 {
            return Vec::new();
        }
        std::slice::from_raw_parts(items, count as usize)
            .iter()
            .filter(|i| i.FmtValue.CStatus == PDH_CSTATUS_VALID_DATA || i.FmtValue.CStatus == PDH_CSTATUS_NEW_DATA)
            .filter_map(|i| {
                let (pid, luid) = instance(&i.szName.to_string().ok()?)?;
                Some((pid, luid, i.FmtValue.Anonymous.largeValue.max(0) as u64))
            })
            .collect()
    }
}

// ---- the programs ----

/// What does not change while a program runs.
#[derive(Clone, Default)]
struct Fixed {
    path: String,
    aumid: String,
    company: String,
    title: String,
    /// Windows itself says that it needs it, or keeps others off it.
    critical: bool,
    /// It runs with rights this launcher has not: Windows would not let our message through.
    above: bool,
}

/// The services running now: their programs' numbers and folders.
type Services = (HashSet<u32>, HashSet<String>);

pub fn folder(path: &str) -> &str {
    path.rsplit_once('\\').map_or("", |(dir, _)| dir)
}

/// The programs of this Windows session. (Those of another, services among them, are nobody's to close from here and
/// are not even listed.)
pub fn programs(use_of: &CardUse, windows: &[Window]) -> Vec<Proc> {
    static KNOWN: Mutex<Option<HashMap<(u32, u64), Fixed>>> = Mutex::new(None);
    static SERVICES: Mutex<Option<(Instant, Services)>> = Mutex::new(None);
    let mut kept = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
    if kept.as_ref().is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(60)) {
        *kept = Some((Instant::now(), services()));
    }
    let services = &kept.as_ref().expect("read above").1;
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let before = known.take().unwrap_or_default();
    let mut now = HashMap::new();
    let (me, elevated) = (session(std::process::id()), elevated());
    let windows_dir = windows_dir();
    let out = crate::engine::processes()
        .into_iter()
        .filter(|p| p.id > 4 && session(p.id) == me)
        .map(|p| {
            let vram = use_of.each.get(&p.id).copied().unwrap_or_default();
            let console = windows.iter().any(|w| w.pid == p.id && w.console);
            let window = windows.iter().any(|w| w.pid == p.id);
            let mut row = Proc { pid: p.id, parent: p.parent, name: p.name, vram, window, console, ..Proc::default() };
            let Some(process) = open(p.id, PROCESS_ACCESS_RIGHTS(0)) else { return row };
            let Some(at) = born(&process) else { return row };
            let fixed = before.get(&(p.id, at)).cloned().unwrap_or_else(|| facts(&process, elevated));
            row.born = at;
            (row.ram, row.commit) = private(&process);
            row.in_windows = fixed.path.to_lowercase().starts_with(&windows_dir);
            row.service = services.0.contains(&p.id) || services.1.contains(&folder(&fixed.path).to_lowercase());
            row.path.clone_from(&fixed.path);
            row.aumid.clone_from(&fixed.aumid);
            row.company.clone_from(&fixed.company);
            row.title.clone_from(&fixed.title);
            (row.critical, row.above) = (fixed.critical, fixed.above);
            now.insert((p.id, at), fixed);
            row
        })
        .collect();
    *known = Some(now);
    out
}

fn windows_dir() -> String {
    let mut text = [0u16; 260];
    // SAFETY: a buffer of ours.
    let len = unsafe { GetWindowsDirectoryW(Some(&mut text)) } as usize;
    let dir = if len == 0 || len > text.len() { r"C:\Windows".into() } else { String::from_utf16_lossy(&text[..len]) };
    dir.to_lowercase() + r"\"
}

fn session(pid: u32) -> Option<u32> {
    let mut id = 0;
    // SAFETY: an out value of ours.
    unsafe { ProcessIdToSessionId(pid, &mut id) }.ok().map(|()| id)
}

/// The memory of a program's own that is in RAM now: what closing it can give back. What it shares with others is not
/// counted. (Windows before 10 22H2 does not say it: the lesser of what it has committed and what it has in RAM.)
/// And what it has committed, which may be far more: Windows keeps the rest compressed or on disk.
fn private(process: &Owned) -> (u64, u64) {
    let mut m = PROCESS_MEMORY_COUNTERS_EX2::default();
    let whole = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>();
    let shorter = std::mem::size_of::<windows::Win32::System::ProcessStatus::PROCESS_MEMORY_COUNTERS_EX>();
    for size in [whole, shorter] {
        // SAFETY: our structure and no more than its size.
        if unsafe { GetProcessMemoryInfo(process.0, (&raw mut m).cast(), size as u32) }.is_ok() {
            let ram = if m.PrivateWorkingSetSize > 0 { m.PrivateWorkingSetSize } else { m.PrivateUsage.min(m.WorkingSetSize) };
            return (ram as u64, m.PrivateUsage as u64);
        }
    }
    (0, 0)
}

fn facts(process: &Owned, elevated: bool) -> Fixed {
    let path = path(process).unwrap_or_default();
    let (company, title) = signed(&path);
    let mut critical = BOOL(0);
    let mut level = PROCESS_PROTECTION_LEVEL_INFORMATION { ProtectionLevel: PROTECTION_LEVEL_NONE };
    // SAFETY: a process handle and our own out values with their sizes.
    unsafe {
        let _ = IsProcessCritical(process.0, &mut critical);
        let _ = GetProcessInformation(process.0, ProcessProtectionLevelInfo, (&raw mut level).cast(), std::mem::size_of_val(&level) as u32);
    }
    Fixed {
        path,
        aumid: aumid(process),
        company,
        title,
        critical: critical.as_bool() || level.ProtectionLevel != PROTECTION_LEVEL_NONE,
        // A token that may not be read is one of more rights than ours.
        above: !elevated && token::<TOKEN_ELEVATION>(process.0, TokenElevation).is_none_or(|t| t.TokenIsElevated != 0)
            || token::<u32>(process.0, TokenUIAccess).is_some_and(|t| t != 0),
    }
}

/// The Store's name of a packaged app; "" for any other program.
fn aumid(process: &Owned) -> String {
    let mut text = [0u16; 512];
    let mut len = text.len() as u32;
    // SAFETY: the buffer and its length, ours for the call.
    let done = unsafe { GetApplicationUserModelId(process.0, &mut len, Some(PWSTR(text.as_mut_ptr()))) };
    if done == ERROR_SUCCESS && len > 1 { String::from_utf16_lossy(&text[..len as usize - 1]) } else { String::new() }
}

fn token<T: Default>(process: HANDLE, what: windows::Win32::Security::TOKEN_INFORMATION_CLASS) -> Option<T> {
    let mut token = HANDLE::default();
    let mut out = T::default();
    let mut size = 0;
    // SAFETY: the token is closed by `Owned`; `out` is a plain structure of the size given.
    unsafe {
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let token = Owned(token);
        GetTokenInformation(token.0, what, Some((&raw mut out).cast()), std::mem::size_of::<T>() as u32, &mut size).ok()?;
    }
    Some(out)
}

/// Whether this launcher has administrator rights.
pub fn elevated() -> bool {
    // SAFETY: this process's own handle, which needs no closing.
    token::<TOKEN_ELEVATION>(unsafe { GetCurrentProcess() }, TokenElevation).is_some_and(|t| t.TokenIsElevated != 0)
}

/// This sign-in to Windows, and the second the PC was turned on: what was noted in another is of no use now.
pub fn sitting() -> (String, u64) {
    // SAFETY: this process's own handle, and no arguments.
    let (own, up) = unsafe { (GetCurrentProcess(), GetTickCount64() / 1000) };
    let id = token::<TOKEN_STATISTICS>(own, TokenStatistics).map(|t| t.AuthenticationId).unwrap_or_default();
    (format!("{:x}-{:x}", id.HighPart, id.LowPart), crate::home::now().saturating_sub(up))
}

/// Who made a program and what it calls itself, as its file says.
fn signed(path: &str) -> (String, String) {
    let file = HSTRING::from(path);
    // SAFETY: the version block is ours; what `VerQueryValueW` points to lives in it.
    unsafe {
        let size = GetFileVersionInfoSizeW(&file, None);
        let mut data = vec![0u8; size as usize];
        if size == 0 || GetFileVersionInfoW(&file, None, size, data.as_mut_ptr().cast()).is_err() {
            return Default::default();
        }
        let ask = |what: &str| {
            let (mut at, mut len) = (std::ptr::null_mut::<c_void>(), 0u32);
            VerQueryValueW(data.as_ptr().cast(), &HSTRING::from(what), &mut at, &mut len).as_bool().then_some((at, len as usize)).filter(|(at, len)| !at.is_null() && *len > 0)
        };
        // Its first language, then the two most files are in.
        let own = ask(r"\VarFileInfo\Translation").filter(|(_, len)| *len >= 4).map(|(at, _)| {
            let of = at.cast::<u16>();
            format!("{:04x}{:04x}", of.read_unaligned(), of.add(1).read_unaligned())
        });
        let tongues: Vec<String> = own.into_iter().chain(["040904b0".into(), "040904e4".into()]).collect();
        let text = |field: &str| {
            tongues
                .iter()
                .find_map(|t| ask(&format!(r"\StringFileInfo\{t}\{field}")))
                .map(|(at, len)| String::from_utf16_lossy(std::slice::from_raw_parts(at.cast::<u16>(), len)).trim_matches(['\0', ' ']).to_string())
                .unwrap_or_default()
        };
        (text("CompanyName"), text("FileDescription"))
    }
}

/// Asked with the right to look alone. Empty where Windows does not answer: the other signs still protect.
fn services() -> Services {
    let mut out = Services::default();
    // SAFETY: handles of ours, closed below; buffers of the sizes given, aligned for their structures.
    unsafe {
        let Ok(manager) = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE) else { return out };
        let (mut need, mut count) = (0u32, 0u32);
        let ask = |data: Option<&mut [u8]>, need: &mut u32, count: &mut u32| {
            EnumServicesStatusExW(manager, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_ACTIVE, data, need, count, None, PCWSTR::null())
        };
        let _ = ask(None, &mut need, &mut count);
        let mut data = vec![0u64; need as usize / 8 + 512];
        let bytes = std::slice::from_raw_parts_mut(data.as_mut_ptr().cast::<u8>(), data.len() * 8);
        if ask(Some(bytes), &mut need, &mut count).is_ok() {
            for s in std::slice::from_raw_parts(data.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), count as usize) {
                out.0.insert(s.ServiceStatusProcess.dwProcessId);
                let Ok(service) = OpenServiceW(manager, PCWSTR(s.lpServiceName.0), SERVICE_QUERY_CONFIG) else { continue };
                let mut room = [0u64; 1024];
                let config = room.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
                if QueryServiceConfigW(service, Some(config), std::mem::size_of_val(&room) as u32, &mut need).is_ok() {
                    let line = (*config).lpBinaryPathName.to_string().unwrap_or_default().to_lowercase();
                    if let Some(end) = line.find(".exe") {
                        out.1.insert(folder(line[..end].trim_start_matches('"')).to_string());
                    }
                }
                let _ = CloseServiceHandle(service);
            }
        }
        let _ = CloseServiceHandle(manager);
    }
    out.1.remove("");
    out
}

// ---- their windows ----

pub struct Window {
    hwnd: HWND,
    pub pid: u32,
    /// Off while a question of its own is open in front of it ("save the changes?").
    pub enabled: bool,
    /// A console, or a terminal: closing it ends whatever runs in it, which is given no say (Microsoft Learn,
    /// `HandlerRoutine`: "the system terminates the process").
    pub console: bool,
}

impl Window {
    pub fn is(&self, id: isize) -> bool {
        self.hwnd.0 as isize == id
    }
    pub fn id(&self) -> isize {
        self.hwnd.0 as isize
    }
    /// One that does not exist: what is posted to it goes nowhere.
    #[cfg(test)]
    pub fn nowhere(pid: u32, id: isize) -> Window {
        Window { hwnd: HWND(id as *mut c_void), pid, enabled: true, console: false }
    }
}

const CONSOLES: [&str; 4] = ["ConsoleWindowClass", "PseudoConsoleWindow", "CASCADIA_HOSTING_WINDOW_CLASS", "mintty"];

/// The windows a person would close with their X: at the top, in sight, nobody's child and no floating tool of
/// another. A Store app's belong to Windows' own frame (`ApplicationFrameHost`): it counts as the app's inside.
pub fn main_windows() -> Vec<Window> {
    unsafe extern "system" fn each(hwnd: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the vector below, for as long as `EnumWindows` runs.
        let all = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        all.push(hwnd);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: `all` outlives the call. The rest only asks about windows, which may be gone by then: they answer so.
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize));
        all.into_iter()
            .filter(|&w| IsWindowVisible(w).as_bool() && GetWindow(w, GW_OWNER).is_err())
            .filter(|&w| {
                let style = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
                style & WS_EX_TOOLWINDOW.0 == 0 || style & WS_EX_APPWINDOW.0 != 0
            })
            .filter_map(|hwnd| {
                let mut class = [0u16; 64];
                let len = GetClassNameW(hwnd, &mut class) as usize;
                let class = String::from_utf16_lossy(&class[..len]);
                let inside = match class.as_str() {
                    // One that Windows has put to sleep has no window inside, and nothing worth closing either.
                    "ApplicationFrameWindow" => FindWindowExW(Some(hwnd), None, windows::core::w!("Windows.UI.Core.CoreWindow"), PCWSTR::null()).ok()?,
                    "Windows.UI.Core.CoreWindow" => return None,
                    _ => hwnd,
                };
                let mut pid = 0;
                GetWindowThreadProcessId(inside, Some(&mut pid));
                Some(Window { hwnd, pid, enabled: IsWindowEnabled(hwnd).as_bool(), console: CONSOLES.contains(&class.as_str()) })
            })
            .collect()
    }
}

/// A program held by its handle, so that its number cannot pass to another meanwhile.
pub struct Held {
    process: Owned,
    pub pid: u32,
}

impl Held {
    /// `None`: it is not the one that was looked at any more.
    pub fn hold(pid: u32, at: u64, file: &str) -> Option<Held> {
        let process = open(pid, PROCESS_SYNCHRONIZE)?;
        (born(&process) == Some(at) && path(&process).as_deref() == Some(file)).then_some(Held { process, pid })
    }

    pub fn gone(&self) -> bool {
        // SAFETY: a handle of ours with the right to wait.
        unsafe { WaitForSingleObject(self.process.0, 0) == WAIT_OBJECT_0 }
    }

    /// Asks it to close by that window, as its X does. It is only posted: a program that does not answer holds nothing up.
    pub fn ask_to_close(&self, window: &Window) -> bool {
        // SAFETY: a message without pointers to a window that is this program's.
        window.pid == self.pid && !self.gone() && unsafe { PostMessageW(Some(window.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
    }
}

/// Whether the program that wrote a note, by its number and birth, is still there.
pub fn alive(pid: u32, at: u64) -> bool {
    open(pid, PROCESS_SYNCHRONIZE).is_some_and(|p| {
        // SAFETY: as in `gone`.
        born(&p) == Some(at) && unsafe { WaitForSingleObject(p.0, 0) } != WAIT_OBJECT_0
    })
}

pub fn own_birth() -> u64 {
    open(std::process::id(), PROCESS_ACCESS_RIGHTS(0)).and_then(|p| born(&p)).unwrap_or_default()
}

/// Opens a program or a Store app again, behind and minimized, without the arguments it had.
pub fn open_again(path: &str, aumid: &str) -> bool {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::ShellExecuteW;
    let what = if aumid.is_empty() { path.to_string() } else { format!(r"shell:AppsFolder\{aumid}") };
    // SAFETY: strings of ours for the call; COM is let go only where it was taken.
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let dir = HSTRING::from(if aumid.is_empty() { folder(path) } else { "" });
        let done = ShellExecuteW(None, windows::core::w!("open"), &HSTRING::from(what), PCWSTR::null(), &dir, SW_SHOWMINNOACTIVE);
        if com {
            CoUninitialize();
        }
        done.0 as usize > 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_counters_name_says_the_program_and_the_card() {
        assert_eq!(instance("pid_1234_luid_0x00000000_0x0000D3A1_phys_0"), Some((Some(1234), (0, 0xD3A1))));
        assert_eq!(instance("luid_0x00000001_0x0000D3A1_phys_0"), Some((None, (1, 0xD3A1))));
        for no in ["", "_total", "pid_x_luid_0x0_0x0_phys_0", "luid_0x0", "luid_1_2_phys_0"] {
            assert_eq!(instance(no), None, "{no}");
        }
    }

    #[test]
    fn a_card_that_is_not_there_gives_no_number_and_not_a_zero() {
        let none = card_use((i32::MAX, 7));
        assert!(none.dedicated.is_none() && none.shared.is_none() && none.each.is_empty());
    }
}
