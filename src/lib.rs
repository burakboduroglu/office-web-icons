//! office-web-icons
//!
//! Gives Office documents (.docx, .xlsx, .pptx and the legacy formats) their
//! proper Word / Excel / PowerPoint icons on Windows, without installing
//! Microsoft Office. Files keep opening in your web browser, and blank
//! documents can be created from Explorer's right-click "New" menu.
//!
//! Zero dependencies: only the Windows registry API and shell32 are used.
//!
//! The library is shared by the CLI binary (`office-web-icons`) and the tiny
//! optional sign-in helper (`office-web-icons-watch`, enabled with
//! `install --keep-order`) that tries to keep Explorer's New-menu order stable.

use std::env;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

type Hkey = isize;

const HKEY_CLASSES_ROOT: Hkey = 0x8000_0000u32 as i32 as isize;
const HKEY_CURRENT_USER: Hkey = 0x8000_0001u32 as i32 as isize;

const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const KEY_NOTIFY: u32 = 0x0010;
const REG_SZ: u32 = 1;
const REG_MULTI_SZ: u32 = 7;
const REG_NONE: u32 = 0;
const ERROR_SUCCESS: i32 = 0;

const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;

const SHELLNEW_CACHE_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Discardable\\PostSetup\\ShellNew";
// Explorer inserts its hard-coded Text Document entry just before the first cached
// extension that sorts after "txt". This unused pseudo-extension is ignored when the
// menu is built, but it anchors Text Document before Word, Excel and PowerPoint.
const SHELLNEW_CACHE_ANCHOR: &str = ".zzz";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "OfficeWebIconsOrder";
const WATCHER_EXE: &str = "office-web-icons-watch.exe";
// Launcher written by 0.1.0; removed on install/uninstall if it is still around.
const LEGACY_WATCH_VBS: &str = "watch-hidden.vbs";
const WATCH_STOP_EVENT: &str = "Local\\OfficeWebIconsWatchStop";
const WATCH_MUTEX: &str = "Local\\OfficeWebIconsWatchMutex";
const ERROR_ALREADY_EXISTS: u32 = 183;

const EVENT_MODIFY_STATE: u32 = 0x0002;
const SYNCHRONIZE: u32 = 0x0010_0000;
const WAIT_ABANDONED: u32 = 0x80;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_FAILED: u32 = 0xFFFF_FFFF;
const INFINITE: u32 = 0xFFFF_FFFF;
const REG_NOTIFY_CHANGE_NAME: u32 = 0x1;
const REG_NOTIFY_CHANGE_LAST_SET: u32 = 0x4;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[repr(C)]
struct StartupInfoW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: isize,
    h_std_output: isize,
    h_std_error: isize,
}

#[repr(C)]
struct ProcessInformation {
    h_process: isize,
    h_thread: isize,
    dw_process_id: u32,
    dw_thread_id: u32,
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: Hkey,
        subkey: *const u16,
        reserved: u32,
        class: *mut u16,
        options: u32,
        sam_desired: u32,
        security: *const c_void,
        result: *mut Hkey,
        disposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(
        hkey: Hkey,
        subkey: *const u16,
        options: u32,
        sam_desired: u32,
        result: *mut Hkey,
    ) -> i32;
    fn RegSetValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: u32,
        ty: u32,
        data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: *mut u32,
        ty: *mut u32,
        data: *mut u8,
        cb_data: *mut u32,
    ) -> i32;
    fn RegDeleteKeyValueW(hkey: Hkey, subkey: *const u16, value_name: *const u16) -> i32;
    fn RegDeleteTreeW(hkey: Hkey, subkey: *const u16) -> i32;
    fn RegNotifyChangeKeyValue(
        hkey: Hkey,
        watch_subtree: i32,
        notify_filter: u32,
        event: isize,
        asynchronous: i32,
    ) -> i32;
    fn RegCloseKey(hkey: Hkey) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
    fn CreateMutexW(attributes: *const c_void, initial_owner: i32, name: *const u16) -> isize;
    fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn ExpandEnvironmentStringsW(src: *const u16, dst: *mut u16, size: u32) -> u32;
    fn ReleaseMutex(mutex: isize) -> i32;
    fn CreateEventW(
        attributes: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> isize;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn SetEvent(event: isize) -> i32;
    fn ResetEvent(event: isize) -> i32;
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
    fn WaitForMultipleObjects(
        count: u32,
        handles: *const isize,
        wait_all: i32,
        milliseconds: u32,
    ) -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn CreateProcessW(
        application_name: *const u16,
        command_line: *mut u16,
        process_attributes: *const c_void,
        thread_attributes: *const c_void,
        inherit_handles: i32,
        creation_flags: u32,
        environment: *const c_void,
        current_directory: *const u16,
        startup_info: *const StartupInfoW,
        process_information: *mut ProcessInformation,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
}

// ---------------------------------------------------------------------------
// App definitions
// ---------------------------------------------------------------------------

struct AppDef {
    prog_id: &'static str,
    app_name: &'static str,
    type_name: &'static str,
    description: &'static str,
    icon_file: &'static str,
    icon_bytes: &'static [u8],
    extensions: &'static [&'static str],
    new_ext: &'static str,
    template_file: &'static str,
    template_bytes: &'static [u8],
    cap_key: &'static str,
}

const APPS: &[AppDef] = &[
    AppDef {
        prog_id: "WordWeb.Document",
        app_name: "Word (Web)",
        type_name: "Word Document (Web)",
        description: "Opens Word documents in your web browser",
        icon_file: "Word.ico",
        icon_bytes: include_bytes!("../assets/Word.ico"),
        extensions: &[".docx", ".doc"],
        new_ext: ".docx",
        template_file: "Blank.docx",
        template_bytes: include_bytes!("../assets/templates/Blank.docx"),
        cap_key: "Software\\OfficeWeb\\Word\\Capabilities",
    },
    AppDef {
        prog_id: "ExcelWeb.Sheet",
        app_name: "Excel (Web)",
        type_name: "Excel Worksheet (Web)",
        description: "Opens Excel workbooks in your web browser",
        icon_file: "Excel.ico",
        icon_bytes: include_bytes!("../assets/Excel.ico"),
        extensions: &[".xlsx", ".xls"],
        new_ext: ".xlsx",
        template_file: "Blank.xlsx",
        template_bytes: include_bytes!("../assets/templates/Blank.xlsx"),
        cap_key: "Software\\OfficeWeb\\Excel\\Capabilities",
    },
    AppDef {
        prog_id: "PowerPointWeb.Slide",
        app_name: "PowerPoint (Web)",
        type_name: "PowerPoint Presentation (Web)",
        description: "Opens PowerPoint presentations in your web browser",
        icon_file: "PowerPoint.ico",
        icon_bytes: include_bytes!("../assets/PowerPoint.ico"),
        extensions: &[".pptx", ".ppt"],
        new_ext: ".pptx",
        template_file: "Blank.pptx",
        template_bytes: include_bytes!("../assets/templates/Blank.pptx"),
        cap_key: "Software\\OfficeWeb\\PowerPoint\\Capabilities",
    },
];

const SHELLNEW_MARKER: &str = "OfficeWebIcons";

// ---------------------------------------------------------------------------
// Tiny Windows registry wrapper
// ---------------------------------------------------------------------------

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_raw(
    root: Hkey,
    subkey: &str,
    name: Option<&str>,
    ty: u32,
    data: &[u8],
) -> Result<(), String> {
    let subkey_w = wide(subkey);
    let mut h: Hkey = 0;
    let rc = unsafe {
        RegCreateKeyExW(
            root,
            subkey_w.as_ptr(),
            0,
            std::ptr::null_mut(),
            0,
            KEY_READ | KEY_WRITE,
            std::ptr::null(),
            &mut h,
            std::ptr::null_mut(),
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("cannot create registry key {subkey} (error {rc})"));
    }
    let name_w = name.map(wide);
    let name_ptr = name_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    let data_ptr = if data.is_empty() {
        std::ptr::null()
    } else {
        data.as_ptr()
    };
    let rc = unsafe { RegSetValueExW(h, name_ptr, 0, ty, data_ptr, data.len() as u32) };
    unsafe { RegCloseKey(h) };
    if rc != ERROR_SUCCESS {
        return Err(format!(
            "cannot write registry value in {subkey} (error {rc})"
        ));
    }
    Ok(())
}

fn set_str(root: Hkey, subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
    let mut data = Vec::with_capacity((value.len() + 1) * 2);
    for unit in value.encode_utf16().chain(std::iter::once(0)) {
        data.extend_from_slice(&unit.to_le_bytes());
    }
    set_raw(root, subkey, name, REG_SZ, &data)
}

fn set_none(root: Hkey, subkey: &str, name: &str) -> Result<(), String> {
    set_raw(root, subkey, Some(name), REG_NONE, &[])
}

fn get_str(root: Hkey, subkey: &str, name: Option<&str>) -> Option<String> {
    let subkey_w = wide(subkey);
    let mut h: Hkey = 0;
    let rc = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut h) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let name_w = name.map(wide);
    let name_ptr = name_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    let mut ty: u32 = 0;
    let mut size: u32 = 0;
    let rc = unsafe {
        RegQueryValueExW(
            h,
            name_ptr,
            std::ptr::null_mut(),
            &mut ty,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    // REG_SZ = 1, REG_EXPAND_SZ = 2
    if rc != ERROR_SUCCESS || (ty != REG_SZ && ty != 2) {
        unsafe { RegCloseKey(h) };
        return None;
    }
    let mut buf = vec![0u8; size as usize + 2];
    let mut cb = buf.len() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            h,
            name_ptr,
            std::ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr(),
            &mut cb,
        )
    };
    unsafe { RegCloseKey(h) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let (pairs, _) = buf[..cb as usize].as_chunks::<2>();
    let units: Vec<u16> = pairs.iter().map(|p| u16::from_le_bytes(*p)).collect();
    let len = units.iter().position(|&c| c == 0).unwrap_or(units.len());
    let text = String::from_utf16_lossy(&units[..len]);
    Some(if ty == 2 { expand_env(&text) } else { text })
}

/// Expands `%VAR%` references of a `REG_EXPAND_SZ` value.
fn expand_env(s: &str) -> String {
    let src = wide(s);
    let needed = unsafe { ExpandEnvironmentStringsW(src.as_ptr(), std::ptr::null_mut(), 0) };
    if needed == 0 {
        return s.to_string();
    }
    let mut buf = vec![0u16; needed as usize];
    let written = unsafe { ExpandEnvironmentStringsW(src.as_ptr(), buf.as_mut_ptr(), needed) };
    if written == 0 || written > needed {
        return s.to_string();
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn key_exists(root: Hkey, subkey: &str) -> bool {
    let subkey_w = wide(subkey);
    let mut h: Hkey = 0;
    let rc = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut h) };
    if rc == ERROR_SUCCESS {
        unsafe { RegCloseKey(h) };
        true
    } else {
        false
    }
}

fn value_exists(root: Hkey, subkey: &str, name: &str) -> bool {
    let subkey_w = wide(subkey);
    let name_w = wide(name);
    let mut h: Hkey = 0;
    let rc = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut h) };
    if rc != ERROR_SUCCESS {
        return false;
    }
    let rc = unsafe {
        RegQueryValueExW(
            h,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    unsafe { RegCloseKey(h) };
    rc == ERROR_SUCCESS
}

fn delete_tree(root: Hkey, subkey: &str) {
    let subkey_w = wide(subkey);
    unsafe { RegDeleteTreeW(root, subkey_w.as_ptr()) };
}

fn delete_value(root: Hkey, subkey: &str, name: Option<&str>) {
    let subkey_w = wide(subkey);
    let name_w = name.map(wide);
    let name_ptr = name_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    unsafe { RegDeleteKeyValueW(root, subkey_w.as_ptr(), name_ptr) };
}

fn notify_shell() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, 0, std::ptr::null(), std::ptr::null());
    }
}

fn get_multi_sz(root: Hkey, subkey: &str, name: &str) -> Option<Vec<String>> {
    let subkey_w = wide(subkey);
    let mut h: Hkey = 0;
    let rc = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, KEY_READ, &mut h) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let name_w = wide(name);
    let mut ty: u32 = 0;
    let mut size: u32 = 0;
    let rc = unsafe {
        RegQueryValueExW(
            h,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if rc != ERROR_SUCCESS || ty != REG_MULTI_SZ || size < 4 {
        unsafe { RegCloseKey(h) };
        return None;
    }
    let mut buf = vec![0u8; size as usize + 4];
    let mut cb = buf.len() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            h,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr(),
            &mut cb,
        )
    };
    unsafe { RegCloseKey(h) };
    if rc != ERROR_SUCCESS || ty != REG_MULTI_SZ {
        return None;
    }
    let (pairs, _) = buf[..cb as usize].as_chunks::<2>();
    let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let mut values = Vec::new();
    let mut current = Vec::new();
    for unit in units {
        if unit == 0 {
            if current.is_empty() {
                break;
            }
            values.push(String::from_utf16_lossy(&current));
            current.clear();
        } else {
            current.push(unit);
        }
    }
    Some(values)
}

fn set_multi_sz(root: Hkey, subkey: &str, name: &str, values: &[String]) -> Result<(), String> {
    let mut data = Vec::new();
    for value in values {
        for unit in value.encode_utf16().chain(std::iter::once(0)) {
            data.extend_from_slice(&unit.to_le_bytes());
        }
    }
    data.extend_from_slice(&0u16.to_le_bytes());
    set_raw(root, subkey, Some(name), REG_MULTI_SZ, &data)
}

fn ordered_classes(current: &[String]) -> Vec<String> {
    let mut ordered = Vec::with_capacity(current.len() + APPS.len() + 1);
    ordered.push(SHELLNEW_CACHE_ANCHOR.to_string());
    for app in APPS {
        if !ordered
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(app.new_ext))
        {
            ordered.push(app.new_ext.to_string());
        }
    }
    for entry in current {
        if entry.is_empty()
            || entry.eq_ignore_ascii_case(SHELLNEW_CACHE_ANCHOR)
            || APPS
                .iter()
                .any(|app| entry.eq_ignore_ascii_case(app.new_ext))
        {
            continue;
        }
        ordered.push(entry.clone());
    }
    ordered
}

fn apply_new_menu_order() -> bool {
    let Some(current) = get_multi_sz(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, "Classes") else {
        return false;
    };
    let ordered = ordered_classes(&current);
    if ordered == current {
        return true;
    }
    set_multi_sz(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, "Classes", &ordered).is_ok()
}

fn is_order_applied() -> bool {
    get_multi_sz(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, "Classes")
        .is_some_and(|current| ordered_classes(&current) == current)
}

fn clear_new_menu_order(removed_exts: &[&str]) {
    let Some(current) = get_multi_sz(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, "Classes") else {
        return;
    };
    let filtered: Vec<String> = current
        .iter()
        .filter(|entry| {
            !entry.eq_ignore_ascii_case(SHELLNEW_CACHE_ANCHOR)
                && !removed_exts
                    .iter()
                    .any(|ext| entry.eq_ignore_ascii_case(ext))
        })
        .cloned()
        .collect();
    if filtered.len() == current.len() {
        return;
    }
    if filtered.is_empty() {
        delete_value(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, Some("Classes"));
    } else {
        let _ = set_multi_sz(HKEY_CURRENT_USER, SHELLNEW_CACHE_KEY, "Classes", &filtered);
    }
}

fn spawn_detached(program: &Path, args: &[String]) -> Result<(), String> {
    let mut cmdline = format!("\"{}\"", program.display());
    for arg in args {
        cmdline.push(' ');
        cmdline.push('"');
        cmdline.push_str(arg);
        cmdline.push('"');
    }
    let prog_string = program.display().to_string();
    let program_w = wide(&prog_string);
    let mut cmdline_w = wide(&cmdline);
    let mut startup: StartupInfoW = unsafe { std::mem::zeroed() };
    startup.cb = std::mem::size_of::<StartupInfoW>() as u32;
    let mut process: ProcessInformation = unsafe { std::mem::zeroed() };
    // bInheritHandles = FALSE: the helper must not keep the caller's stdout/stderr
    // pipes open, otherwise scripts capturing our output would hang.
    let ok = unsafe {
        CreateProcessW(
            program_w.as_ptr(),
            cmdline_w.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP,
            std::ptr::null(),
            std::ptr::null(),
            &startup,
            &mut process,
        )
    };
    if ok == 0 {
        return Err(format!("CreateProcess failed (error {})", unsafe {
            GetLastError()
        }));
    }
    unsafe {
        CloseHandle(process.h_thread);
        CloseHandle(process.h_process);
    }
    Ok(())
}

fn stop_order_watcher() {
    let name = wide(WATCH_STOP_EVENT);
    let event = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
    if event != 0 {
        unsafe {
            SetEvent(event);
            CloseHandle(event);
        }
        wait_for_watcher_exit();
    }
}

/// The watcher owns `WATCH_MUTEX` for its whole lifetime, so acquiring it means the
/// watcher has finished and can no longer rewrite the registry.
fn wait_for_watcher_exit() {
    let name = wide(WATCH_MUTEX);
    let mutex = unsafe { OpenMutexW(SYNCHRONIZE, 0, name.as_ptr()) };
    if mutex == 0 {
        return;
    }
    let waited = unsafe { WaitForSingleObject(mutex, 3000) };
    if waited == WAIT_OBJECT_0 || waited == WAIT_ABANDONED {
        unsafe { ReleaseMutex(mutex) };
    }
    unsafe { CloseHandle(mutex) };
}

fn start_order_watcher() {
    stop_order_watcher();
    if let Some(dir) = icons_dir() {
        let _ = fs::remove_file(dir.join(LEGACY_WATCH_VBS));
    }
    let Ok(current_exe) = env::current_exe() else {
        return;
    };
    let helper = current_exe.with_file_name(WATCHER_EXE);
    if !helper.is_file() {
        delete_value(HKEY_CURRENT_USER, RUN_KEY, Some(RUN_VALUE));
        println!(
            "[--] {WATCHER_EXE} not found next to this exe; New-menu order keeper not started"
        );
        println!("     Put it in the same folder and run install again to keep the order.");
        return;
    }
    let run_cmd = format!("\"{}\"", helper.display());
    if let Err(err) = set_str(HKEY_CURRENT_USER, RUN_KEY, Some(RUN_VALUE), &run_cmd) {
        println!("[--] could not register New-menu order keeper: {err}");
    }
    match spawn_detached(&helper, &[]) {
        Ok(()) => println!("[ok] New-menu order keeper started (Word, Excel, PowerPoint)"),
        Err(err) => println!("[--] could not start New-menu order keeper: {err}"),
    }
}

/// Stops the order keeper and removes everything it registered, including the
/// cache anchor. Used when `install` runs without `--keep-order`, so switching the
/// option off also cleans up after an earlier install that had it on.
fn disable_order_keeper() {
    stop_order_watcher();
    delete_value(HKEY_CURRENT_USER, RUN_KEY, Some(RUN_VALUE));
    if let Some(dir) = icons_dir() {
        let _ = fs::remove_file(dir.join(LEGACY_WATCH_VBS));
    }
    clear_new_menu_order(&[]);
}

fn watcher_autostart_present() -> bool {
    get_str(HKEY_CURRENT_USER, RUN_KEY, Some(RUN_VALUE))
        .is_some_and(|value| !value.trim().is_empty())
}

fn watcher_running() -> bool {
    let name = wide(WATCH_STOP_EVENT);
    let event = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
    if event != 0 {
        unsafe { CloseHandle(event) };
        true
    } else {
        false
    }
}

/// Background helper started at sign-in. It watches Explorer's disposable ShellNew
/// cache and restores the Word, Excel, PowerPoint order whenever Explorer rebuilds it.
pub fn run_watcher() {
    let mutex_name = wide(WATCH_MUTEX);
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
    if mutex == 0 {
        return;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { CloseHandle(mutex) };
        return;
    }

    let stop_name = wide(WATCH_STOP_EVENT);
    let stop = unsafe { CreateEventW(std::ptr::null(), 0, 0, stop_name.as_ptr()) };
    if stop == 0 {
        unsafe {
            ReleaseMutex(mutex);
            CloseHandle(mutex);
        }
        return;
    }
    unsafe { ResetEvent(stop) };
    loop {
        let key_w = wide(SHELLNEW_CACHE_KEY);
        let mut key: Hkey = 0;
        let rc = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                key_w.as_ptr(),
                0,
                KEY_NOTIFY | KEY_READ,
                &mut key,
            )
        };
        if rc != ERROR_SUCCESS {
            let waited = unsafe { WaitForSingleObject(stop, 500) };
            if waited == WAIT_OBJECT_0 || waited == WAIT_FAILED {
                break;
            }
            continue;
        }
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        if event == 0 {
            unsafe { RegCloseKey(key) };
            break;
        }
        let rc = unsafe {
            RegNotifyChangeKeyValue(
                key,
                0,
                REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET,
                event,
                1,
            )
        };
        if rc != ERROR_SUCCESS {
            unsafe {
                CloseHandle(event);
                RegCloseKey(key);
            }
            let waited = unsafe { WaitForSingleObject(stop, 500) };
            if waited == WAIT_OBJECT_0 || waited == WAIT_FAILED {
                break;
            }
            continue;
        }
        let _ = apply_new_menu_order();
        let handles = [event, stop];
        let waited = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
        // Closing the key first cancels the pending notification before its event goes away.
        unsafe {
            RegCloseKey(key);
            CloseHandle(event);
        }
        if waited == WAIT_OBJECT_0 + 1 || waited == WAIT_FAILED {
            break;
        }
    }
    unsafe {
        CloseHandle(stop);
        ReleaseMutex(mutex);
        CloseHandle(mutex);
    }
}

// ---------------------------------------------------------------------------
// Paths, browser detection, association helpers
// ---------------------------------------------------------------------------

fn icons_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("OfficeWebIcons"))
}

fn exe_from_command(cmd: &str) -> Option<String> {
    let s = cmd.trim();
    if let Some(rest) = s.strip_prefix('"') {
        let end = rest.find('"')?;
        let exe = &rest[..end];
        if exe.is_empty() {
            None
        } else {
            Some(exe.to_string())
        }
    } else {
        // Unquoted paths may contain spaces: cut after the first ".exe" if there is one.
        let end = s
            .to_ascii_lowercase()
            .find(".exe")
            .map(|i| i + 4)
            .unwrap_or_else(|| s.find(' ').unwrap_or(s.len()));
        let exe = &s[..end];
        if exe.is_empty() {
            None
        } else {
            Some(exe.to_string())
        }
    }
}

fn detect_browser() -> Option<String> {
    // 1) Ask Windows which command handles http(s).
    for proto in ["http", "https"] {
        for suffix in ["UserChoiceLatest\\ProgId", "UserChoice"] {
            let choice_key = format!(
                "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\{proto}\\{suffix}"
            );
            if let Some(prog) = get_str(HKEY_CURRENT_USER, &choice_key, Some("ProgId")) {
                let cmd_key = format!("{prog}\\shell\\open\\command");
                if let Some(cmd) = get_str(HKEY_CLASSES_ROOT, &cmd_key, None) {
                    if let Some(exe) = exe_from_command(&cmd) {
                        if Path::new(&exe).is_file() {
                            return Some(exe);
                        }
                    }
                }
            }
        }
    }

    // 2) Fall back to well-known browser locations.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(pf) = env::var_os("ProgramFiles").map(PathBuf::from) {
        candidates.push(pf.join("Google\\Chrome\\Application\\chrome.exe"));
        candidates.push(pf.join("Microsoft\\Edge\\Application\\msedge.exe"));
        candidates.push(pf.join("Mozilla Firefox\\firefox.exe"));
        candidates.push(pf.join("BraveSoftware\\Brave-Browser\\Application\\brave.exe"));
        candidates.push(pf.join("Vivaldi\\Application\\vivaldi.exe"));
        candidates.push(pf.join("Opera\\launcher.exe"));
    }
    if let Some(pf86) = env::var_os("ProgramFiles(x86)").map(PathBuf::from) {
        candidates.push(pf86.join("Google\\Chrome\\Application\\chrome.exe"));
        candidates.push(pf86.join("Microsoft\\Edge\\Application\\msedge.exe"));
        candidates.push(pf86.join("Mozilla Firefox\\firefox.exe"));
        candidates.push(pf86.join("BraveSoftware\\Brave-Browser\\Application\\brave.exe"));
        candidates.push(pf86.join("Vivaldi\\Application\\vivaldi.exe"));
        candidates.push(pf86.join("Opera\\launcher.exe"));
    }
    if let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push(local.join("Google\\Chrome\\Application\\chrome.exe"));
        candidates.push(local.join("Microsoft\\Edge\\Application\\msedge.exe"));
        candidates.push(local.join("Programs\\Opera\\launcher.exe"));
        candidates.push(local.join("Vivaldi\\Application\\vivaldi.exe"));
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.display().to_string())
}

fn is_browser_progid(prog: &str) -> bool {
    let p = prog.to_ascii_lowercase();
    [
        "chrome",
        "msedge",
        "edge",
        "firefox",
        "opera",
        "brave",
        "vivaldi",
        "yandex",
        "waterfox",
        "librewolf",
    ]
    .iter()
    .any(|b| p.contains(b))
}

fn user_choice(ext: &str) -> Option<String> {
    let base = format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\{ext}");
    get_str(
        HKEY_CURRENT_USER,
        &format!("{base}\\UserChoiceLatest\\ProgId"),
        Some("ProgId"),
    )
    .or_else(|| {
        get_str(
            HKEY_CURRENT_USER,
            &format!("{base}\\UserChoice"),
            Some("ProgId"),
        )
    })
}

fn effective_default(ext: &str) -> Option<String> {
    user_choice(ext).or_else(|| get_str(HKEY_CLASSES_ROOT, ext, None))
}

fn shell_new_key(ext: &str) -> String {
    format!("Software\\Classes\\{ext}\\ShellNew")
}

fn shell_new_is_ours(ext: &str) -> bool {
    value_exists(HKEY_CURRENT_USER, &shell_new_key(ext), SHELLNEW_MARKER)
}

/// True when another app (per-user or machine-wide, e.g. a real Office install) already
/// provides a New-menu entry for `ext`. HKCR is the merged HKCU + HKLM view.
fn shell_new_is_occupied(ext: &str) -> bool {
    let key = format!("{ext}\\ShellNew");
    !shell_new_is_ours(ext)
        && ["FileName", "NullFile", "Command", "Data", "Directory"]
            .iter()
            .any(|value| value_exists(HKEY_CLASSES_ROOT, &key, value))
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn install(browser_flag: Option<&str>, keep_order: bool) -> Result<(), String> {
    // Validate the opener before anything is written, so a bad --browser leaves no trace.
    let browser = match browser_flag {
        Some(b) => {
            let abs =
                std::path::absolute(b).map_err(|e| format!("invalid browser path {b}: {e}"))?;
            if !abs.is_file() {
                return Err(format!("browser not found: {b}"));
            }
            abs.display().to_string()
        }
        None => detect_browser().ok_or(
            "could not detect a web browser; rerun with --browser \"C:\\path\\to\\browser.exe\"",
        )?,
    };
    println!("[ok] Opener: \"{browser}\" \"%1\"");

    let open_cmd = format!("\"{browser}\" \"%1\"");

    let dir = icons_dir().ok_or("LOCALAPPDATA is not set")?;
    let templates = dir.join("Templates");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    fs::create_dir_all(&templates)
        .map_err(|e| format!("cannot create {}: {e}", templates.display()))?;
    for app in APPS {
        let path = dir.join(app.icon_file);
        fs::write(&path, app.icon_bytes)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        let template_path = templates.join(app.template_file);
        fs::write(&template_path, app.template_bytes)
            .map_err(|e| format!("cannot write {}: {e}", template_path.display()))?;
    }
    println!("[ok] Icons written to {}", dir.display());
    println!("[ok] New-menu templates written to {}", templates.display());

    for app in APPS {
        let icon_path = dir.join(app.icon_file).display().to_string();
        let icon_ref = format!("{icon_path},0");
        let base = format!("Software\\Classes\\{}", app.prog_id);

        set_str(HKEY_CURRENT_USER, &base, None, app.type_name)?;
        set_str(
            HKEY_CURRENT_USER,
            &format!("{base}\\DefaultIcon"),
            None,
            &icon_ref,
        )?;
        set_str(
            HKEY_CURRENT_USER,
            &format!("{base}\\shell\\open\\command"),
            None,
            &open_cmd,
        )?;

        let app_key = format!("{base}\\Application");
        set_str(
            HKEY_CURRENT_USER,
            &app_key,
            Some("ApplicationName"),
            app.app_name,
        )?;
        set_str(
            HKEY_CURRENT_USER,
            &app_key,
            Some("ApplicationIcon"),
            &icon_path,
        )?;
        set_str(
            HKEY_CURRENT_USER,
            &app_key,
            Some("ApplicationDescription"),
            app.description,
        )?;

        let cap = app.cap_key;
        set_str(
            HKEY_CURRENT_USER,
            cap,
            Some("ApplicationName"),
            app.app_name,
        )?;
        set_str(
            HKEY_CURRENT_USER,
            cap,
            Some("ApplicationDescription"),
            app.description,
        )?;
        set_str(HKEY_CURRENT_USER, cap, Some("ApplicationIcon"), &icon_path)?;
        let cap_files = format!("{cap}\\FileAssociations");
        for ext in app.extensions {
            set_str(HKEY_CURRENT_USER, &cap_files, Some(ext), app.prog_id)?;
        }
        set_str(
            HKEY_CURRENT_USER,
            "Software\\RegisteredApplications",
            Some(app.app_name),
            cap,
        )?;
    }
    println!("[ok] Registered Word (Web), Excel (Web), PowerPoint (Web)");

    let mut new_ready = 0usize;
    let mut new_kept: Vec<&str> = Vec::new();
    for app in APPS {
        let ext = app.new_ext;
        if shell_new_is_occupied(ext) {
            new_kept.push(ext);
            continue;
        }
        let template_path = templates.join(app.template_file).display().to_string();
        let key = shell_new_key(ext);
        set_str(HKEY_CURRENT_USER, &key, Some("FileName"), &template_path)?;
        set_str(HKEY_CURRENT_USER, &key, Some(SHELLNEW_MARKER), "1")?;
        new_ready += 1;
    }
    println!(
        "[ok] New menu entries ready: {new_ready}/{} (Word, Excel, PowerPoint)",
        APPS.len()
    );
    for ext in &new_kept {
        println!("[--] {ext} already has a New menu entry; left unchanged");
    }

    if keep_order {
        if apply_new_menu_order() {
            println!("[ok] New menu order set: Word, Excel, PowerPoint");
        } else {
            println!("[--] New menu order will be applied as soon as Explorer's cache exists");
        }
    } else {
        disable_order_keeper();
    }

    let mut pending: Vec<(String, String)> = Vec::new();
    let mut kept_other: Vec<(String, String)> = Vec::new();
    let mut ready = 0usize;

    for app in APPS {
        for ext in app.extensions {
            set_none(
                HKEY_CURRENT_USER,
                &format!("Software\\Classes\\{ext}\\OpenWithProgids"),
                app.prog_id,
            )?;
            set_none(
                HKEY_CURRENT_USER,
                &format!(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\{ext}\\OpenWithProgids"
                ),
                app.prog_id,
            )?;

            let classes_key = format!("Software\\Classes\\{ext}");
            match user_choice(ext) {
                Some(choice) if choice.eq_ignore_ascii_case(app.prog_id) => {
                    set_str(HKEY_CURRENT_USER, &classes_key, None, app.prog_id)?;
                    ready += 1;
                }
                Some(choice) if is_browser_progid(&choice) => {
                    // Keep our ProgID as a fallback under HKCU\Software\Classes.
                    set_str(HKEY_CURRENT_USER, &classes_key, None, app.prog_id)?;
                    pending.push((ext.to_string(), choice));
                }
                Some(other) => {
                    kept_other.push((ext.to_string(), other));
                }
                None => {
                    set_str(HKEY_CURRENT_USER, &classes_key, None, app.prog_id)?;
                    ready += 1;
                }
            }
        }
    }

    notify_shell();
    println!("[ok] Shell notified ({ready} file type(s) ready)");
    if keep_order {
        start_order_watcher();
    }

    for (ext, other) in &kept_other {
        println!("[--] {ext:<5} kept its current default ({other})");
    }

    if !pending.is_empty() {
        println!();
        println!("[!] Windows protects the current default app for these file types,");
        println!("    so it cannot be changed silently:");
        for (ext, choice) in &pending {
            println!("      {ext:<5} currently opens with {choice}");
        }
        println!("    One-time step for each:");
        println!("      right-click a file -> Open with -> Choose another app ->");
        println!("      select the \"(Web)\" app -> Always");
        println!("    (or Settings > Apps > Default apps > Choose defaults by file type)");
    }

    println!();
    println!("Done. Press F5 in Explorer if an icon has not refreshed yet.");
    Ok(())
}

fn uninstall() -> Result<(), String> {
    stop_order_watcher();
    delete_value(HKEY_CURRENT_USER, RUN_KEY, Some(RUN_VALUE));

    let mut stuck: Vec<(String, &str)> = Vec::new();
    for app in APPS {
        for ext in app.extensions {
            if let Some(choice) = user_choice(ext) {
                if choice.eq_ignore_ascii_case(app.prog_id) {
                    stuck.push((ext.to_string(), app.app_name));
                }
            }
        }
    }

    let mut removed_new_exts: Vec<&str> = Vec::new();
    for app in APPS {
        let new_key = shell_new_key(app.new_ext);
        let template_path = icons_dir()
            .map(|d| {
                d.join("Templates")
                    .join(app.template_file)
                    .display()
                    .to_string()
            })
            .unwrap_or_default();
        let our_template = get_str(HKEY_CURRENT_USER, &new_key, Some("FileName"))
            .is_some_and(|v| !template_path.is_empty() && v.eq_ignore_ascii_case(&template_path));
        if shell_new_is_ours(app.new_ext) || our_template {
            delete_tree(HKEY_CURRENT_USER, &new_key);
            removed_new_exts.push(app.new_ext);
        }

        delete_tree(
            HKEY_CURRENT_USER,
            &format!("Software\\Classes\\{}", app.prog_id),
        );
        delete_value(
            HKEY_CURRENT_USER,
            "Software\\RegisteredApplications",
            Some(app.app_name),
        );
        for ext in app.extensions {
            delete_value(
                HKEY_CURRENT_USER,
                &format!("Software\\Classes\\{ext}\\OpenWithProgids"),
                Some(app.prog_id),
            );
            delete_value(
                HKEY_CURRENT_USER,
                &format!(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\{ext}\\OpenWithProgids"
                ),
                Some(app.prog_id),
            );
            let key = format!("Software\\Classes\\{ext}");
            if let Some(cur) = get_str(HKEY_CURRENT_USER, &key, None) {
                if cur.eq_ignore_ascii_case(app.prog_id) {
                    delete_value(HKEY_CURRENT_USER, &key, None);
                }
            }
        }
    }
    delete_tree(HKEY_CURRENT_USER, "Software\\OfficeWeb");

    clear_new_menu_order(&removed_new_exts);

    if let Some(dir) = icons_dir() {
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
    }

    notify_shell();
    println!("[ok] Registry entries, icons, templates and New-menu order keeper removed");

    if !stuck.is_empty() {
        println!();
        println!("[!] Windows' protected default-app choice still points to the removed");
        println!("    handler for:");
        for (ext, name) in &stuck {
            println!("      {ext:<5} ({name})");
        }
        println!("    Double-clicking one of those files will ask how to open it, or set a");
        println!("    new default in Settings > Apps > Default apps.");
    }
    Ok(())
}

fn status() {
    println!("office-web-icons {}", env!("CARGO_PKG_VERSION"));

    match icons_dir() {
        Some(dir) if dir.is_dir() => {
            let icon_count = APPS
                .iter()
                .filter(|app| dir.join(app.icon_file).is_file())
                .count();
            let template_count = APPS
                .iter()
                .filter(|app| dir.join("Templates").join(app.template_file).is_file())
                .count();
            let tag = if icon_count == APPS.len() && template_count == APPS.len() {
                "[ok]"
            } else {
                "[--]"
            };
            println!(
                "{tag} icon folder: {} ({icon_count}/{} icons, {template_count}/{} templates)",
                dir.display(),
                APPS.len(),
                APPS.len()
            );
        }
        Some(dir) => println!("[--] icon folder missing: {}", dir.display()),
        None => println!("[!] LOCALAPPDATA is not set"),
    }

    for app in APPS {
        let installed = key_exists(
            HKEY_CURRENT_USER,
            &format!("Software\\Classes\\{}", app.prog_id),
        );
        let tag = if installed { "[ok]" } else { "[--]" };
        println!("{tag} {} ({})", app.app_name, app.prog_id);
        for ext in app.extensions {
            let choice = user_choice(ext);
            let state = match &choice {
                Some(c) if c.eq_ignore_ascii_case(app.prog_id) && installed => {
                    "ours (user choice)".to_string()
                }
                Some(c) if c.eq_ignore_ascii_case(app.prog_id) => {
                    format!("locked to {c} (not installed)")
                }
                Some(c) => format!("locked to {c}"),
                None => match effective_default(ext) {
                    Some(e) if e.eq_ignore_ascii_case(app.prog_id) => "ours".to_string(),
                    Some(e) => format!("default {e}"),
                    None => "no default".to_string(),
                },
            };
            println!("      {ext:<5} {state}");
        }
    }

    let new_ready = APPS
        .iter()
        .filter(|app| shell_new_is_ours(app.new_ext))
        .count();
    let tag = if new_ready == APPS.len() {
        "[ok]"
    } else {
        "[--]"
    };
    println!(
        "{tag} New menu entries: {new_ready}/{} (Word, Excel, PowerPoint)",
        APPS.len()
    );

    let running = watcher_running();
    let autostart = watcher_autostart_present();
    if !running && !autostart {
        println!("[ok] New-menu order keeper: off (optional, enable with install --keep-order)");
        return;
    }

    let order_ready = is_order_applied();
    let order_tag = if order_ready { "[ok]" } else { "[--]" };
    if order_ready {
        println!("{order_tag} New menu order: Word, Excel, PowerPoint");
    } else {
        println!("{order_tag} New menu order: not applied yet");
    }

    let keeper_tag = if running && autostart { "[ok]" } else { "[--]" };
    let mut keeper_state = if running {
        "running".to_string()
    } else {
        "not running".to_string()
    };
    keeper_state.push_str(if autostart {
        ", starts at sign-in"
    } else {
        ", not set to start at sign-in"
    });
    println!("{keeper_tag} New-menu order keeper: {keeper_state}");
}

fn print_help() {
    println!("office-web-icons {}", env!("CARGO_PKG_VERSION"));
    println!("Give Office files their real Word/Excel/PowerPoint icons on Windows --");
    println!("without installing Office. Files open in your web browser, and blank");
    println!("ones can be created from the right-click New menu.");
    println!();
    println!("USAGE:");
    println!("    office-web-icons install [--browser <path>] [--keep-order]");
    println!("    office-web-icons uninstall");
    println!("    office-web-icons status");
    println!("    office-web-icons --help | --version");
    println!();
    println!("COMMANDS:");
    println!("    install     Write icons/templates, register handlers and New-menu entries");
    println!("    uninstall   Remove icons, templates, registry entries and file associations");
    println!("    status      Show what is installed and which app owns each file type");
    println!();
    println!("OPTIONS:");
    println!("    --browser <path>   Browser used to open files (default: your default browser)");
    println!(
        "    --keep-order       Experimental: also run a small background helper that keeps the"
    );
    println!("                       New menu ordered Word, Excel, PowerPoint (starts at sign-in)");
    println!();
    println!("NOTES:");
    println!("    Nothing is installed system-wide; everything lives in HKCU and");
    println!("    %LOCALAPPDATA%\\OfficeWebIcons.");
    println!("    Adds Word, Excel and PowerPoint to Explorer's right-click New menu.");
    println!("    No background process runs unless you pass --keep-order (uninstall removes it).");
    println!("    Windows protects an existing default app. If a file type is locked to");
    println!("    another app, do this once per type: right-click a file -> Open with ->");
    println!("    Choose another app -> \"<App> (Web)\" -> Always.");
}

pub fn run() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return;
    }

    let result = match args[0].as_str() {
        "install" => {
            let mut browser: Option<String> = None;
            let mut keep_order = false;
            let mut i = 1;
            while i < args.len() {
                let arg = &args[i];
                if arg == "--browser" || arg == "-b" {
                    if i + 1 >= args.len() {
                        eprintln!("error: --browser needs a path");
                        std::process::exit(2);
                    }
                    browser = Some(args[i + 1].clone());
                    i += 2;
                } else if let Some(value) = arg.strip_prefix("--browser=") {
                    browser = Some(value.to_string());
                    i += 1;
                } else if arg == "--keep-order" {
                    keep_order = true;
                    i += 1;
                } else {
                    eprintln!("error: unknown option {arg}");
                    std::process::exit(2);
                }
            }
            install(browser.as_deref(), keep_order)
        }
        "uninstall" => uninstall(),
        "watch" => {
            run_watcher();
            Ok(())
        }
        "status" => {
            status();
            Ok(())
        }
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        "-V" | "--version" => {
            println!("office-web-icons {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        other => {
            eprintln!("error: unknown command {other}\n");
            print_help();
            std::process::exit(2);
        }
    };

    if let Err(err) = result {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_exe_from_quoted_command() {
        let cmd =
            "\"C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\" --single-argument %1";
        assert_eq!(
            exe_from_command(cmd).as_deref(),
            Some("C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe")
        );
    }

    #[test]
    fn extracts_exe_from_unquoted_command() {
        let cmd = "C:\\Chrome\\chrome.exe %1";
        assert_eq!(
            exe_from_command(cmd).as_deref(),
            Some("C:\\Chrome\\chrome.exe")
        );
        assert_eq!(exe_from_command("").as_deref(), None);
        assert_eq!(exe_from_command("\"\"").as_deref(), None);
    }

    #[test]
    fn extracts_exe_from_unquoted_command_with_spaces() {
        let cmd = "C:\\Program Files\\Mozilla Firefox\\firefox.exe -osint -url %1";
        assert_eq!(
            exe_from_command(cmd).as_deref(),
            Some("C:\\Program Files\\Mozilla Firefox\\firefox.exe")
        );
    }

    #[test]
    fn expands_environment_variables() {
        let root = env::var("SystemRoot").expect("SystemRoot is set on Windows");
        assert_eq!(
            expand_env("%SystemRoot%\\notepad.exe"),
            format!("{root}\\notepad.exe")
        );
        assert_eq!(expand_env("plain"), "plain");
    }

    #[test]
    fn recognizes_browser_progids() {
        assert!(is_browser_progid("Applications\\chrome.exe"));
        assert!(is_browser_progid("MSEdgeHTM"));
        assert!(is_browser_progid("FirefoxHTML-308046B0AF4A39CB"));
        assert!(!is_browser_progid("WordWeb.Document"));
    }

    #[test]
    fn wide_is_null_terminated() {
        let w = wide(".docx");
        assert_eq!(w.len(), 6);
        assert_eq!(*w.last().unwrap(), 0);
        assert_eq!(w[0], b'.' as u16);
    }

    #[test]
    fn bundled_icons_are_valid_ico_files() {
        for app in APPS {
            assert!(
                app.icon_bytes.len() > 100,
                "{} icon too small",
                app.icon_file
            );
            assert_eq!(
                &app.icon_bytes[..4],
                &[0, 0, 1, 0],
                "{} is not an ICO",
                app.icon_file
            );
            let count = u16::from_le_bytes([app.icon_bytes[4], app.icon_bytes[5]]);
            assert!(
                count >= 5,
                "{} should contain multiple sizes",
                app.icon_file
            );
        }
    }

    #[test]
    fn covers_all_supported_extensions() {
        let mut exts: Vec<&str> = APPS
            .iter()
            .flat_map(|a| a.extensions.iter().copied())
            .collect();
        exts.sort_unstable();
        assert_eq!(exts, [".doc", ".docx", ".ppt", ".pptx", ".xls", ".xlsx"]);
    }

    #[test]
    fn orders_new_menu_with_anchor_first_then_office_apps() {
        let current: Vec<String> = [
            ".docx",
            ".library-ms",
            ".lnk",
            ".pptx",
            ".xlsx",
            ".zip",
            "Folder",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let ordered = ordered_classes(&current);
        assert_eq!(
            ordered,
            [
                ".zzz",
                ".docx",
                ".xlsx",
                ".pptx",
                ".library-ms",
                ".lnk",
                ".zip",
                "Folder"
            ]
        );
        assert_eq!(
            ordered_classes(&ordered),
            ordered,
            "ordering must be idempotent"
        );
    }

    #[test]
    fn ordering_deduplicates_anchor_and_office_extensions() {
        let current: Vec<String> = [".zzz", ".DOCX", ".docx", ".xlsx", ".fish", ".pptx"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let ordered = ordered_classes(&current);
        assert_eq!(ordered, [".zzz", ".docx", ".xlsx", ".pptx", ".fish"]);
    }

    #[test]
    fn bundled_templates_are_zip_packages_for_supported_extensions() {
        for app in APPS {
            assert!(
                app.template_bytes.len() > 1000,
                "{} template too small",
                app.template_file
            );
            assert_eq!(
                &app.template_bytes[..4],
                b"PK\x03\x04",
                "{} is not a zip-based Office file",
                app.template_file
            );
            assert!(
                app.extensions.contains(&app.new_ext),
                "{} is not listed in extensions",
                app.new_ext
            );
        }
    }
}
