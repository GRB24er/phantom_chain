//! Debug logging module for lab/analysis environments.
//! 
//! When PC_DEBUG=1 is set, all operations are logged to a local file
//! for analysis purposes. This helps understand execution flow,
//! timing, and failures during testing on FLARE VM.
//!
//! Log file: %TEMP%\rtb_debug.log

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);

/// Initialize debug logging. Call once at startup.
pub fn init() {
    if std::env::var("PC_DEBUG").unwrap_or_default() == "1" {
        DEBUG_ENABLED.store(true, Ordering::SeqCst);
        log("=== PhantomChain Debug Log Started ===");
        log(&format!("PID: {}", std::process::id()));
        log(&format!("Time: {:?}", std::time::SystemTime::now()));
        log(&format!("User: {}", std::env::var("USERNAME").unwrap_or_default()));
        log(&format!("Host: {}", std::env::var("COMPUTERNAME").unwrap_or_default()));
    }
}

/// Log a message if debug mode is active
pub fn log(msg: &str) {
    if !DEBUG_ENABLED.load(Ordering::SeqCst) {
        return;
    }

    let path = format!(
        "{}\\rtb_debug.log",
        std::env::var("TEMP").unwrap_or_else(|_| "C:\\Users\\Public".into())
    );

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "[{}] {}", timestamp, msg);
    }
}

/// Log with a category tag
pub fn log_tagged(tag: &str, msg: &str) {
    log(&format!("[{}] {}", tag, msg));
}

/// Check if debug mode is active
pub fn is_debug() -> bool {
    DEBUG_ENABLED.load(Ordering::SeqCst)
}
