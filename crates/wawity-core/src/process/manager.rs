use crate::error::VpnError;
use crate::util::{strip_unc_prefix, ABOVE_NORMAL_PRIORITY_CLASS, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const OUTPUT_BUFFER_CAP: usize = 500;

#[cfg(windows)]
struct ProcessHandle(windows::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe { let _ = windows::Win32::Foundation::CloseHandle(self.0); }
    }
}

pub struct ProcessManager {
    child: Arc<Mutex<Option<Child>>>,
    config_path: std::path::PathBuf,
    binary_path: std::path::PathBuf,
    output_buffer: Arc<Mutex<VecDeque<String>>>,
    output_readers: Mutex<Vec<thread::JoinHandle<()>>>,
}

impl ProcessManager {
    pub fn new() -> Result<Self, VpnError> {
        let config_path = Self::resolve_config_path();

        let binary_path = Self::find_singbox_binary()?;

        if !binary_path.exists() {
            return Err(VpnError::Internal(format!(
                "sing-box binary not found at: {}. Reinstall the application.",
                binary_path.display()
            )));
        }

        Ok(Self {
            child: Arc::new(Mutex::new(None)),
            config_path,
            binary_path,
            output_buffer: Arc::new(Mutex::new(VecDeque::with_capacity(OUTPUT_BUFFER_CAP))),
            output_readers: Mutex::new(Vec::new()),
        })
    }

    fn resolve_config_path() -> std::path::PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(base) = exe.parent() {
                let data = base.join("data");
                if std::fs::create_dir_all(&data).is_ok() {
                    return data.join("singbox_config.json");
                }
            }
        }
        std::env::temp_dir().join("wawity_singbox_config.json")
    }

    fn find_singbox_binary() -> Result<std::path::PathBuf, VpnError> {
        let exe_dir = std::env::current_exe()
            .map_err(|e| VpnError::IoError(e.to_string()))?
            .parent()
            .ok_or_else(|| VpnError::Internal("Cannot get exe directory".into()))?
            .to_path_buf();

        if let Ok(env_path) = std::env::var("WAWITY_SINGBOX") {
            let p = std::path::PathBuf::from(env_path);
            if p.exists() {
                return Ok(strip_unc_prefix(p));
            }
        }

        let candidates = vec![
            exe_dir.join("sing-box-x86_64.exe"),
            exe_dir.parent().map(|p| p.join("sing-box-x86_64.exe")).unwrap_or_default(),
            exe_dir.join("binaries").join("sing-box-x86_64.exe"),
            exe_dir.join("resources").join("sing-box-x86_64.exe"),
            exe_dir.parent()
                .map(|p| p.join("resources").join("sing-box-x86_64.exe"))
                .unwrap_or_default(),
        ];

        for candidate in candidates {
            if candidate.exists() {
                return match candidate.canonicalize() {
                    Ok(p) => Ok(strip_unc_prefix(p)),
                    Err(_) => Ok(candidate),
                };
            }
        }

        Err(VpnError::Internal(
            "sing-box binary not found in application directory. Place sing-box-x86_64.exe in binaries/ folder and rebuild."
                .into(),
        ))
    }

    pub fn binary_path_string(&self) -> String {
        self.binary_path.to_string_lossy().to_string()
    }

    pub fn kill_orphans(&self) {
        if let Err(e) = self.reap_orphans() {
            crate::util::net_debug_log(&format!("sing-box orphan cleanup failed: {}", e));
        }
    }

    pub fn reap_orphans(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            if !self.has_core_process()? {
                return Ok(());
            }
            let path = self.binary_path_string().replace('\'', "''");
            let script = format!(
                "$ErrorActionPreference='Stop'; \
                 $owners=@(Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -eq '{}' }}); \
                 foreach($owner in $owners) {{ \
                     $process=Get-Process -Id $owner.ProcessId -ErrorAction SilentlyContinue; \
                     if($null -ne $process) {{ \
                         $null=$process.Handle; \
                         Stop-Process -InputObject $process -Force; \
                         if(-not $process.WaitForExit(3000)) {{ throw 'sing-box did not exit' }} \
                     }} \
                 }}; \
                 if(@(Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -eq '{}' }}).Count -ne 0) {{ \
                     throw 'A sing-box instance is still running' \
                 }}",
                path,
                path
            );
            let output = crate::util::run_ps_script(&script, Duration::from_secs(8))?;
            if !output.status.success() {
                return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
            }
        }
        Ok(())
    }

    pub fn orphans_alive(&self) -> bool {
        #[cfg(windows)]
        {
            self.has_core_process().unwrap_or(true)
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    #[cfg(windows)]
    fn has_core_process(&self) -> Result<bool, String> {
        use windows::core::PWSTR;
        use windows::Win32::Foundation::{ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES};
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW,
            PROCESSENTRY32W, TH32CS_SNAPPROCESS,
        };
        use windows::Win32::System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION,
        };
        let expected = crate::util::normalize_windows_path(&self.binary_path_string());
        let name = expected.rsplit('\\').next().unwrap_or(&expected);
        unsafe {
            let snapshot = ProcessHandle(
                CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
                    .map_err(|e| format!("Cannot enumerate core processes: {}", e))?
            );
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut next = Process32FirstW(snapshot.0, &mut entry);
            loop {
                if let Err(e) = next {
                    if e.code() == windows::core::HRESULT::from_win32(ERROR_NO_MORE_FILES.0) {
                        return Ok(false);
                    }
                    return Err(format!("Cannot enumerate core processes: {}", e));
                }
                let len = entry.szExeFile.iter().position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                if String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case(name) {
                    match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, entry.th32ProcessID) {
                        Ok(handle) => {
                            let handle = ProcessHandle(handle);
                            let mut image = vec![0u16; 32768];
                            let mut size = image.len() as u32;
                            QueryFullProcessImageNameW(handle.0, PROCESS_NAME_WIN32, PWSTR(image.as_mut_ptr()), &mut size)
                                .map_err(|e| format!("Cannot identify core PID {}: {}", entry.th32ProcessID, e))?;
                            let path = String::from_utf16_lossy(&image[..size as usize]);
                            if crate::util::normalize_windows_path(&path).eq_ignore_ascii_case(&expected) {
                                return Ok(true);
                            }
                        }
                        Err(e) if e.code() == windows::core::HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) => {}
                        Err(e) => return Err(format!("Cannot inspect core PID {}: {}", entry.th32ProcessID, e)),
                    }
                }
                next = Process32NextW(snapshot.0, &mut entry);
            }
        }
    }

    fn push_line(buffer: &Arc<Mutex<VecDeque<String>>>, line: String) {
        let mut buf = buffer.lock().unwrap();
        if buf.len() >= OUTPUT_BUFFER_CAP {
            buf.pop_front();
        }
        buf.push_back(strip_ansi(&line));
    }

    pub fn recent_output(&self, max_lines: usize) -> String {
        let buf = self.output_buffer.lock().unwrap();
        buf.iter()
            .rev()
            .take(max_lines)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn start(&self, config_json: &str) -> Result<(), VpnError> {
        let mut child_lock = self.child.lock().unwrap();

        if child_lock.is_some() {
            return Err(VpnError::AlreadyRunning);
        }

        std::fs::write(&self.config_path, config_json)?;

        {
            let mut buf = self.output_buffer.lock().unwrap();
            buf.clear();
        }

        let mut cmd = Command::new(&self.binary_path);
        cmd.arg("run")
            .arg("-c")
            .arg(&self.config_path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW | ABOVE_NORMAL_PRIORITY_CLASS);

        let mut child = cmd
            .spawn()
            .map_err(|e| VpnError::ProcessError(format!("Failed to spawn sing-box: {}", e)))?;

        if let Some(stdout) = child.stdout.take() {
            let buffer = Arc::clone(&self.output_buffer);
            let reader = thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    match line {
                        Ok(l) => Self::push_line(&buffer, l),
                        Err(_) => break,
                    }
                }
            });
            self.output_readers.lock().unwrap().push(reader);
        }

        if let Some(stderr) = child.stderr.take() {
            let buffer = Arc::clone(&self.output_buffer);
            let reader = thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    match line {
                        Ok(l) => Self::push_line(&buffer, l),
                        Err(_) => break,
                    }
                }
            });
            self.output_readers.lock().unwrap().push(reader);
        }

        *child_lock = Some(child);
        Ok(())
    }

    pub fn stop(&self) -> Result<(), VpnError> {
        self.stop_within(Duration::from_millis(1500))
    }

    pub fn stop_fast(&self) -> Result<(), VpnError> {
        self.stop_within(Duration::from_millis(200))
    }

    pub fn stop_within(&self, grace: Duration) -> Result<(), VpnError> {
        let mut child_lock = self.child.lock().unwrap();

        let mut child = match child_lock.take() {
            Some(c) => c,
            None => return Err(VpnError::NotRunning),
        };

        if let Ok(Some(_)) = child.try_wait() {
            self.finish_output();
            let _ = std::fs::remove_file(&self.config_path);
            return Ok(());
        }

        let pid = child.id();

        #[cfg(windows)]
        {
            unsafe {
                let _ = windows::Win32::System::Console::GenerateConsoleCtrlEvent(
                    windows::Win32::System::Console::CTRL_BREAK_EVENT,
                    pid,
                );
            }

            let deadline = Instant::now() + grace;
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {
                        if Instant::now() >= deadline {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => break,
                }
            }
        }

        if let Ok(None) = child.try_wait() {
            if let Err(e) = child.kill() {
                *child_lock = Some(child);
                return Err(VpnError::ProcessError(format!("Failed to kill sing-box: {}", e)));
            }
        }

        if let Err(e) = child.wait() {
            *child_lock = Some(child);
            return Err(VpnError::ProcessError(format!("Failed to wait for sing-box: {}", e)));
        }
        self.finish_output();
        let _ = std::fs::remove_file(&self.config_path);

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        let mut child_lock = self.child.lock().unwrap();

        if let Some(ref mut child) = *child_lock {
            match child.try_wait() {
                Ok(Some(status)) => {
                    self.finish_output();
                    *child_lock = None;
                    let tail = {
                        let buffer = self.output_buffer.lock().unwrap();
                        buffer
                            .iter()
                            .rev()
                            .take(4)
                            .rev()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(" | ")
                    };
                    crate::util::net_debug_log(&format!(
                        "sing-box exited unexpectedly: {}; last output: {}",
                        status, tail
                    ));
                    false
                }
                Ok(None) => true,
                Err(_) => false,
            }
        } else {
            false
        }
    }

    fn finish_output(&self) {
        for reader in self.output_readers.lock().unwrap().drain(..) {
            let _ = reader.join();
        }
    }

    pub fn get_pid(&self) -> Option<u32> {
        let child_lock = self.child.lock().unwrap();
        child_lock.as_ref().map(|child| child.id())
    }
}

pub(crate) fn strip_ansi(text: &str) -> String {
    let mut chars = text.chars().peekable();
    let mut plain = String::with_capacity(text.len());
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        } else {
            plain.push(c);
        }
    }
    plain
}

#[cfg(test)]
mod output_tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn native_process_scan_matches_image_path_without_starting_powershell() {
        let mut manager = ProcessManager {
            child: Arc::new(Mutex::new(None)),
            config_path: std::path::PathBuf::new(),
            binary_path: strip_unc_prefix(std::env::current_exe().unwrap()),
            output_buffer: Arc::new(Mutex::new(VecDeque::new())),
            output_readers: Mutex::new(Vec::new()),
        };
        assert!(manager.has_core_process().unwrap());
        manager.binary_path = std::path::PathBuf::from(r"C:\not-wawity")
            .join(manager.binary_path.file_name().unwrap());
        assert!(!manager.has_core_process().unwrap());
        manager.reap_orphans().unwrap();
    }

    #[test]
    fn preserves_full_tun_failure_without_terminal_colours() {
        let message = "\u{1b}[31mFATAL\u{1b}[0m[0000] start service: start inbound/tun[tun-in]: configure tun interface: Access is denied. Ошибка";
        assert_eq!(
            strip_ansi(message),
            "FATAL[0000] start service: start inbound/tun[tun-in]: configure tun interface: Access is denied. Ошибка"
        );
    }
}

impl ProcessManager {
    pub fn detach(&self) -> Option<u32> {
        let mut child_lock = self.child.lock().unwrap();
        child_lock.take().map(|child| child.id())
    }
}

impl Drop for ProcessManager {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
