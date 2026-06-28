use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

// These constants ARE exported by windows-sys 0.52
use windows_sys::Win32::Foundation::LUID;
use windows_sys::Win32::Security::{
    SE_PRIVILEGE_ENABLED,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_ELEVATION, TOKEN_PRIVILEGES,
    TOKEN_QUERY, TokenElevation,
};

// These FUNCTIONS are missing from windows-sys 0.52 — declare manually
#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(
        ProcessHandle: HANDLE,
        DesiredAccess: u32,
        TokenHandle: *mut HANDLE,
    ) -> BOOL;

    fn GetTokenInformation(
        TokenHandle: HANDLE,
        TokenInformationClass: u32,
        TokenInformation: *mut std::ffi::c_void,
        TokenInformationLength: u32,
        ReturnLength: *mut u32,
    ) -> BOOL;

    fn AdjustTokenPrivileges(
        TokenHandle: HANDLE,
        DisableAllPrivileges: BOOL,
        NewState: *const TOKEN_PRIVILEGES,
        BufferLength: u32,
        PreviousState: *mut TOKEN_PRIVILEGES,
        ReturnLength: *mut u32,
    ) -> BOOL;

    fn LookupPrivilegeValueW(
        lpSystemName: *const u16,
        lpName: *const u16,
        lpLuid: *mut LUID,
    ) -> BOOL;
}

pub fn to_wstring(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn get_machine_guid() -> String {
    unsafe {
        let mut key: HKEY = 0;
        let subkey = to_wstring("SOFTWARE\\Microsoft\\Cryptography");
        let val = to_wstring("MachineGuid");
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            subkey.as_ptr(),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut key,
        ) == 0
        {
            let mut buf = [0u16; 128];
            let mut len = (buf.len() * 2) as u32;
            let mut rtype = 0u32;
            if RegQueryValueExW(
                key,
                val.as_ptr(),
                std::ptr::null(),
                &mut rtype,
                buf.as_mut_ptr() as _,
                &mut len,
            ) == 0
            {
                RegCloseKey(key);
                return String::from_utf16_lossy(&buf[..len as usize / 2 - 1]);
            }
            RegCloseKey(key);
        }
    }
    "FALLBACK-GUID-0000".into()
}

pub fn get_system_dir() -> String {
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), 260) };
    String::from_utf16_lossy(&buf[..len as usize])
}

pub fn enable_privilege(name: &str) -> bool {
    unsafe {
        let mut token: HANDLE = 0;
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return false;
        }
        let name_w = to_wstring(name);
        let mut luid: LUID = std::mem::zeroed();
        if LookupPrivilegeValueW(std::ptr::null(), name_w.as_ptr(), &mut luid) == 0 {
            CloseHandle(token);
            return false;
        }
        let mut tp: TOKEN_PRIVILEGES = std::mem::zeroed();
        tp.PrivilegeCount = 1;
        tp.Privileges[0].Luid = luid;
        tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        let ok = AdjustTokenPrivileges(
            token,
            0,
            &tp,
            std::mem::size_of::<TOKEN_PRIVILEGES>() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        CloseHandle(token);
        ok != 0
    }
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut sz = 0u32;
        GetTokenInformation(
            token,
            TokenElevation as u32,
            &mut elev as *mut _ as *mut std::ffi::c_void,
            std::mem::size_of_val(&elev) as u32,
            &mut sz,
        );
        CloseHandle(token);
        elev.TokenIsElevated != 0
    }
}

pub fn run_hidden(cmd: &str, args: &[&str]) -> Option<String> {
    use std::process::{Command, Stdio};
    let mut c = Command::new(cmd);
    c.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    let output = c.output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn run_powershell(script: &str) -> bool {
    use std::process::{Command, Stdio};
    let mut c = Command::new("powershell.exe");
    c.args([
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        script,
    ])
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c.status().map(|s| s.success()).unwrap_or(false)
}
