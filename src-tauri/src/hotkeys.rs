use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, PostThreadMessageW, MSG, WM_APP,
    WM_HOTKEY,
};

const HOTKEY_ID_TOGGLE: i32 = 1;
const HOTKEY_ID_PANIC: i32 = 2;
const HOTKEY_ID_OVERLAY: i32 = 3;

static LOOP_STARTED: AtomicBool = AtomicBool::new(false);
static LOOP_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static PENDING_TOGGLE: Mutex<Option<Option<(u32, u32)>>> = Mutex::new(None);
static PENDING_PANIC: Mutex<Option<Option<(u32, u32)>>> = Mutex::new(None);
static PENDING_OVERLAY: Mutex<Option<Option<(u32, u32)>>> = Mutex::new(None);
static APP_HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);
static OVERLAY_ENABLED: AtomicBool = AtomicBool::new(false);
static OVERLAY_SCOPE: Mutex<String> = Mutex::new(String::new());
static OVERLAY_PROCESS: Mutex<String> = Mutex::new(String::new());

pub fn apply(
    app: &AppHandle,
    combo: Option<String>,
    panic_combo: Option<String>,
    overlay_combo: Option<String>,
    overlay_enabled: bool,
    overlay_scope: String,
    overlay_process: String,
) -> Result<(), String> {
    let parsed_toggle = match combo {
        Some(c) if !c.trim().is_empty() => Some(parse_combo(c.trim())?),
        _ => None,
    };
    let parsed_panic = match panic_combo {
        Some(c) if !c.trim().is_empty() => Some(parse_combo(c.trim())?),
        _ => None,
    };
    let parsed_overlay = match overlay_combo {
        Some(c) if !c.trim().is_empty() => Some(parse_combo(c.trim())?),
        _ => None,
    };
    *APP_HANDLE.lock().unwrap() = Some(app.clone());
    *PENDING_TOGGLE.lock().unwrap() = Some(parsed_toggle);
    *PENDING_PANIC.lock().unwrap() = Some(parsed_panic);
    *PENDING_OVERLAY.lock().unwrap() = Some(parsed_overlay);
    OVERLAY_ENABLED.store(overlay_enabled, Ordering::SeqCst);
    *OVERLAY_SCOPE.lock().unwrap() = overlay_scope;
    *OVERLAY_PROCESS.lock().unwrap() = overlay_process;
    if !LOOP_STARTED.swap(true, Ordering::SeqCst) {
        thread::spawn(hotkey_loop);
        return Ok(());
    }
    let mut waited = 0;
    let mut tid = LOOP_THREAD_ID.load(Ordering::SeqCst);
    while tid == 0 && waited < 100 {
        thread::sleep(Duration::from_millis(5));
        waited += 1;
        tid = LOOP_THREAD_ID.load(Ordering::SeqCst);
    }
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_APP, WPARAM(0), LPARAM(0));
        }
    }
    Ok(())
}

fn apply_pending(id: i32, slot: &Mutex<Option<Option<(u32, u32)>>>, registered: &mut bool) {
    let next = slot.lock().unwrap().take();
    if let Some(next) = next {
        if *registered {
            unsafe {
                let _ = UnregisterHotKey(HWND(0), id);
            }
            *registered = false;
        }
        if let Some((mods, vk)) = next {
            match unsafe {
                RegisterHotKey(HWND(0), id, HOT_KEY_MODIFIERS(mods | MOD_NOREPEAT.0), vk)
            } {
                Ok(()) => *registered = true,
                Err(e) => notify_error(format!("hotkey #{}: {}", id, e)),
            }
        }
    }
}

fn hotkey_loop() {
    unsafe {
        LOOP_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
        let mut reg_toggle = false;
        let mut reg_panic = false;
        let mut reg_overlay = false;
        loop {
            apply_pending(HOTKEY_ID_TOGGLE, &PENDING_TOGGLE, &mut reg_toggle);
            apply_pending(HOTKEY_ID_PANIC, &PENDING_PANIC, &mut reg_panic);
            apply_pending(HOTKEY_ID_OVERLAY, &PENDING_OVERLAY, &mut reg_overlay);
            let mut msg = MSG::default();
            let res = GetMessageW(&mut msg, HWND(0), 0, 0);
            if res.0 <= 0 {
                break;
            }
            if msg.message == WM_HOTKEY {
                match msg.wParam.0 as i32 {
                    HOTKEY_ID_PANIC => trigger_panic(),
                    HOTKEY_ID_OVERLAY => trigger_overlay(),
                    _ => trigger_toggle(),
                }
            }
        }
        LOOP_THREAD_ID.store(0, Ordering::SeqCst);
        LOOP_STARTED.store(false, Ordering::SeqCst);
    }
}

fn trigger_toggle() {
    let app = APP_HANDLE.lock().unwrap().clone();
    if let Some(app) = app {
        let _ = app.emit_all("wawity-network-action", serde_json::json!({"action":"toggle"}));
    }
}

fn trigger_panic() {
    let app = APP_HANDLE.lock().unwrap().clone();
    if let Some(app) = app {
        let _ = app.emit_all("wawity-hotkey-panic", ());
    }
}

fn trigger_overlay() {
    if !OVERLAY_ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let Some(app) = APP_HANDLE.lock().unwrap().clone() else {
        return;
    };
    let Some(window) = app.get_window("overlay") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.set_ignore_cursor_events(true);
        let _ = window.hide();
        return;
    }
    let scope = OVERLAY_SCOPE.lock().unwrap().clone();
    let target = OVERLAY_PROCESS.lock().unwrap().clone();
    if scope == "process" && !foreground_process_matches(&target) {
        return;
    }
    position_overlay(&window);
    let _ = window.set_ignore_cursor_events(false);
    let _ = window.show();
}

fn position_overlay(window: &tauri::Window) {
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let pos = monitor.position();
        let _ = window.set_position(tauri::PhysicalPosition {
            x: pos.x + 22,
            y: pos.y + 22,
        });
    }
}

fn foreground_process_matches(target: &str) -> bool {
    let target = target.trim();
    if target.is_empty() {
        return false;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0 == 0 {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return false;
        }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(process);
        if !ok || len == 0 {
            return false;
        }
        let current = String::from_utf16_lossy(&buf[..len as usize]);
        let current_name = current.rsplit(['\\', '/']).next().unwrap_or(&current);
        let target_name = target.rsplit(['\\', '/']).next().unwrap_or(target);
        current.eq_ignore_ascii_case(target) || current_name.eq_ignore_ascii_case(target_name)
    }
}

fn notify_error(message: String) {
    let app = APP_HANDLE.lock().unwrap().clone();
    if let Some(app) = app {
        let _ = app.emit_all("wawity-hotkey-error", message);
    }
}

fn parse_combo(combo: &str) -> Result<(u32, u32), String> {
    let mut mods: u32 = 0;
    let mut key: Option<u32> = None;
    for part in combo.split('+') {
        let token = part.trim().to_ascii_uppercase();
        match token.as_str() {
            "CTRL" | "CONTROL" | "COMMANDORCONTROL" | "CMDORCTRL" => mods |= MOD_CONTROL.0,
            "SHIFT" => mods |= MOD_SHIFT.0,
            "ALT" | "OPTION" => mods |= MOD_ALT.0,
            "SUPER" | "WIN" | "META" | "CMD" | "COMMAND" => mods |= MOD_WIN.0,
            other => key = Some(parse_key(other)?),
        }
    }
    match key {
        Some(vk) => Ok((mods, vk)),
        None => Err(format!("no key in combo: {combo}")),
    }
}

fn parse_key(token: &str) -> Result<u32, String> {
    if token.len() == 1 {
        let ch = token.chars().next().unwrap();
        let vk = match ch {
            'A'..='Z' | '0'..='9' => ch as u32,
            '`' => 0xC0,
            '-' => 0xBD,
            '=' => 0xBB,
            '[' => 0xDB,
            ']' => 0xDD,
            '\\' => 0xDC,
            ';' => 0xBA,
            '\'' => 0xDE,
            ',' => 0xBC,
            '.' => 0xBE,
            '/' => 0xBF,
            _ => return Err(format!("unsupported key: {token}")),
        };
        return Ok(vk);
    }
    if let Some(num) = token.strip_prefix('F') {
        if let Ok(n) = num.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Ok(0x6F + n);
            }
        }
    }
    let vk = match token {
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "UP" => 0x26,
        "DOWN" => 0x28,
        "LEFT" => 0x25,
        "RIGHT" => 0x27,
        _ => return Err(format!("unsupported key: {token}")),
    };
    Ok(vk)
}
