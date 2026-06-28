use crate::utils::win32;

pub fn exec(target: &str, command: &str, user: &str, pass: &str) -> String {
    let result = win32::run_hidden(
        "wmic",
        &[
            &format!("/node:{}", target),
            &format!("/user:{}", user),
            &format!("/password:{}", pass),
            "process",
            "call",
            "create",
            command,
        ],
    );
    if let Some(ref out) = result {
        if !out.contains("ERROR") {
            return format!("WMI exec on {}:\n{}", target, out);
        }
    }
    let script = format!(
        "$p=ConvertTo-SecureString '{}' -AsPlainText -Force;\
         $c=New-Object System.Management.Automation.PSCredential('{}', $p);\
         Invoke-WmiMethod -ComputerName '{}' -Credential $c -Class Win32_Process -Name Create -ArgumentList '{}'",
        pass.replace('\'', "''"),
        user.replace('\'', "''"),
        target.replace('\'', "''"),
        command.replace('\'', "''"),
    );
    if win32::run_powershell(&script) {
        format!("PS WMI exec succeeded on {}", target)
    } else {
        format!("WMI exec failed on {}", target)
    }
}
