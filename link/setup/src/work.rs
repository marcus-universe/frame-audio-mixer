//! Everything the setup does to the PC. The sound devices and the SteamVR
//! entry are the add-on's own work: the setup runs it and passes on what it
//! says. The rest is files, a Start menu entry and the entry under "Installed
//! apps", all in the user's own profile.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{bail, Context};
use windows::core::{w, Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows::Win32::System::Registry::{RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    PROCESS_TERMINATE,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

use crate::plan::{Found, Plan};

/// The add-on this setup installs.
const ADDON: &[u8] = include_bytes!(env!("ADDON_EXE"));
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ADDON_EXE: &str = "frame-audio-link.exe";
const SETUP_EXE: &str = "frame-audio-link-setup.exe";
const UNINSTALL_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\FrameAudioLink");
const WEBSITE: &str = "https://frame-audio-mixer.marcus-universe.com/docs.html#pc-link";
/// Runs console programs without a window flashing up.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// What is on this PC before the user changes anything.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub found: Found,
    /// Version of the installed add-on, or `None` on a PC without it.
    pub installed: Option<String>,
}

/// Where the program goes: `%LOCALAPPDATA%\Programs\FrameAudioLink`.
fn target_dir() -> anyhow::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(base).join("Programs").join("FrameAudioLink"))
}

/// The add-on's settings folder.
pub fn settings_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("frame-audio-link"))
}

fn shortcut_path() -> anyhow::Result<PathBuf> {
    let base = std::env::var_os("APPDATA").context("APPDATA is not set")?;
    Ok(PathBuf::from(base).join("Microsoft\\Windows\\Start Menu\\Programs\\Frame Audio Link Setup.lnk"))
}

/// A folder of this run in the temporary folder.
fn temp_dir() -> anyhow::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("{TEMP_PREFIX}{}", std::process::id()));
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

const TEMP_PREFIX: &str = "frame-audio-link-setup-";

/// Removes what earlier runs left in the temporary folder. A folder that is
/// still in use cannot be removed and stays.
pub fn clean_temp() {
    let own = format!("{TEMP_PREFIX}{}", std::process::id());
    let running = std::env::current_exe().unwrap_or_default();
    for entry in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let numbered = name.strip_prefix(TEMP_PREFIX).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()));
        if numbered && name != own && !running.starts_with(entry.path()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// The copy in the program folder cannot remove or replace that folder. It
/// hands over to a copy in the temporary folder. True when it did.
pub fn hand_over() -> anyhow::Result<bool> {
    let exe = std::env::current_exe().context("finding this program")?;
    if !exe.starts_with(target_dir()?) {
        return Ok(false);
    }
    let copy = temp_dir()?.join(SETUP_EXE);
    std::fs::copy(&exe, &copy).context("copying the setup")?;
    Command::new(copy).args(std::env::args_os().skip(1)).spawn().context("starting the copied setup")?;
    Ok(true)
}

/// Looks at this PC. Changes nothing.
///
/// # Errors
/// When the add-on in this setup cannot be run.
pub fn inspect() -> anyhow::Result<State> {
    let addon = temp_dir()?.join(ADDON_EXE);
    std::fs::write(&addon, ADDON).context("unpacking the add-on")?;
    let text = run(&addon, &["devices", "status", "--json"])?;
    let line = text.lines().find(|line| line.starts_with('{')).context("the add-on did not list the sound devices")?;
    let found = serde_json::from_str(line).context("reading the sound devices")?;
    let installed = target_dir()?.join(ADDON_EXE);
    // "frame-audio-link 2.3.0"
    let version = installed.is_file().then(|| run(&installed, &["version"]).ok().and_then(|text| text.split_whitespace().last().map(str::to_string)).unwrap_or_default());
    Ok(State { found, installed: version })
}

/// Runs the add-on and returns what it printed.
fn run(exe: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = Command::new(exe).args(args).stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW).output().with_context(|| format!("starting {}", exe.display()))?;
    let text = [output.stdout, output.stderr].map(|bytes| String::from_utf8_lossy(&bytes).trim().to_string()).join("\n").trim().to_string();
    if output.status.success() { Ok(text) } else { bail!("{text}") }
}

/// Installs or updates the program and makes the devices match `plan`.
/// Returns the hints to show the user.
///
/// # Errors
/// When a file cannot be written, the user declines Windows' question, or a
/// device cannot be changed. Running it again picks up where it stopped.
pub fn apply(plan: &Plan) -> anyhow::Result<Vec<String>> {
    let dir = target_dir()?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let exe = dir.join(ADDON_EXE);
    let current = std::fs::read(&exe).is_ok_and(|bytes| bytes == ADDON);
    let mut was_running = false;
    if !current {
        was_running = stop(&exe);
        std::fs::write(&exe, ADDON).with_context(|| format!("writing {}", exe.display()))?;
    }
    let file = temp_dir()?.join("plan.json");
    std::fs::write(&file, serde_json::to_vec(plan).context("encoding the device plan")?).context("writing the device plan")?;
    let applied = run(&exe, &["apply", &file.to_string_lossy()]);
    // Also after a failure: the add-on that ran before should run again.
    if was_running && !processes("vrserver.exe").is_empty() {
        let _ = Command::new(&exe).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    }
    let text = applied?;
    log(&text);

    let own = std::env::current_exe().context("finding this program")?;
    let setup = dir.join(SETUP_EXE);
    std::fs::copy(&own, &setup).context("keeping a copy of the setup")?;
    shortcut(&setup).context("adding the Start menu entry")?;
    list_as_installed(&dir, &setup).context("adding the entry under Installed apps")?;
    Ok(text.lines().filter_map(|line| line.strip_prefix("WARNING: ")).map(str::to_string).collect())
}

/// Removes the devices, the SteamVR entry and the program.
///
/// # Errors
/// When the user declines Windows' question or a file is still in use.
pub fn uninstall(purge: bool) -> anyhow::Result<()> {
    let dir = target_dir()?;
    // Always the add-on of this setup: an older one may not know every device.
    let addon = temp_dir()?.join(ADDON_EXE);
    std::fs::write(&addon, ADDON).context("unpacking the add-on")?;
    stop(&dir.join(ADDON_EXE));
    log(&run(&addon, &["uninstall"])?);
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir).with_context(|| format!("removing {}", dir.display()))?;
    }
    if let Ok(path) = shortcut_path() {
        let _ = std::fs::remove_file(path);
    }
    // SAFETY: the key is a constant, terminated string.
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, UNINSTALL_KEY) };
    if let Some(settings) = settings_dir().filter(|settings| purge && settings.is_dir()) {
        std::fs::remove_dir_all(&settings).with_context(|| format!("removing {}", settings.display()))?;
    }
    Ok(())
}

/// Writes to `setup.log` in the settings folder.
pub fn log(text: &str) {
    use std::io::Write;
    let Some(dir) = settings_dir() else { return };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(mut file) = std::fs::File::options().create(true).append(true).open(dir.join("setup.log")) {
        let _ = writeln!(file, "{text}\n");
    }
}

/// The Start menu entry that opens the setup again.
fn shortcut(setup: &Path) -> anyhow::Result<()> {
    let path = shortcut_path()?;
    // SAFETY: COM is initialized for the block, and every string outlives its call.
    unsafe {
        let entered = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
            link.SetPath(&HSTRING::from(setup.as_os_str()))?;
            link.SetDescription(w!("Name, switch off or remove the sound devices of Frame Audio Link"))?;
            link.cast::<IPersistFile>()?.Save(&HSTRING::from(path.as_os_str()), true)
        })();
        if entered {
            CoUninitialize();
        }
        result.with_context(|| format!("writing {}", path.display()))
    }
}

/// The entry under Settings > Apps > Installed apps.
fn list_as_installed(dir: &Path, setup: &Path) -> anyhow::Result<()> {
    let quoted = format!("\"{}\"", setup.display());
    let texts = [
        ("DisplayName", "Frame Audio Link".to_string()),
        ("DisplayVersion", VERSION.to_string()),
        ("Publisher", "marcus-universe".to_string()),
        ("DisplayIcon", setup.display().to_string()),
        ("InstallLocation", dir.display().to_string()),
        ("URLInfoAbout", WEBSITE.to_string()),
        ("ModifyPath", quoted.clone()),
        ("UninstallString", format!("{quoted} --uninstall")),
    ];
    for (name, text) in texts {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        set_value(name, REG_SZ.0, units.as_ptr().cast(), units.len() * 2)?;
    }
    let size = u32::try_from((ADDON.len() + std::fs::metadata(setup).map_or(0, |meta| meta.len() as usize)) / 1024).unwrap_or(0);
    set_value("EstimatedSize", REG_DWORD.0, std::ptr::from_ref(&size).cast(), size_of::<u32>())
}

fn set_value(name: &str, kind: u32, data: *const std::ffi::c_void, bytes: usize) -> anyhow::Result<()> {
    // SAFETY: `data` points to `bytes` bytes that the caller keeps for the call.
    let status = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, UNINSTALL_KEY, &HSTRING::from(name), kind, Some(data), u32::try_from(bytes).unwrap_or(0)) };
    status.ok().with_context(|| format!("writing {name}"))
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle was opened here and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Ids of the running processes with this file name.
fn processes(name: &str) -> Vec<u32> {
    let mut found = Vec::new();
    // SAFETY: plain ToolHelp calls; `entry` carries its size as required.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Handle) else { return found };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot.0, &mut entry).is_ok();
        while more {
            let len = entry.szExeFile.iter().position(|unit| *unit == 0).unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case(name) {
                found.push(entry.th32ProcessID);
            }
            more = Process32NextW(snapshot.0, &mut entry).is_ok();
        }
    }
    found
}

/// Ends the add-on that runs from `exe`, so its file can be replaced. True
/// when one was running.
fn stop(exe: &Path) -> bool {
    let mut stopped = false;
    for id in processes(ADDON_EXE) {
        // SAFETY: plain process calls on a handle that is checked and closed.
        unsafe {
            let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
            let Ok(process) = OpenProcess(access, false, id).map(Handle) else { continue };
            let mut buffer = [0u16; 1024];
            let mut len = buffer.len() as u32;
            if QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut len).is_err() {
                continue;
            }
            let path = String::from_utf16_lossy(&buffer[..len as usize]);
            if path.eq_ignore_ascii_case(&exe.to_string_lossy()) && TerminateProcess(process.0, 0).is_ok() {
                WaitForSingleObject(process.0, Duration::from_secs(5).as_millis() as u32);
                stopped = true;
            }
        }
    }
    stopped
}
