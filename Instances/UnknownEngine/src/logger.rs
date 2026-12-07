#[cfg(target_os = "android")]
use std::{
    ffi::CString, os::raw::{
        c_char, c_int
    }
};

use crate::platforms::get_timestamp;

const RESET: &str = "\x1b[0m";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LevelOfLog {
    Info,
    Warning,
    Error,
    Critical
}

impl LevelOfLog {
    fn label(self) -> &'static str {
        match self {
            LevelOfLog::Info => "[INFO]",
            LevelOfLog::Warning => "[WARN]",
            LevelOfLog::Error => "[ERR!]",
            LevelOfLog::Critical => "[CRIT]"
        }
    }

    fn color(self) -> &'static str {
        match self {
            LevelOfLog::Info => "\x1b[36m",
            LevelOfLog::Warning => "\x1b[33m",
            LevelOfLog::Error => "\x1b[31m",
            LevelOfLog::Critical => "\x1b[1;31m"    
        }
    }

    #[cfg(target_os = "android")]
    fn android_prio(self) -> c_int {
        match self {
            LevelOfLog::Info => 4,
            LevelOfLog::Warning => 5,
            LevelOfLog::Error => 6,
            LevelOfLog::Critical => 7
        }
    }
}

#[cfg(target_os = "android")]
fn write_android(prio: c_int, msg: &str) {
    #[link(name = "log")]
    unsafe extern "C" { fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int; }

    let tag = CString::new("Unknown-Engine").unwrap();
    let clean_msg = msg.replace('\0', "");
    let text = CString::new(clean_msg).unwrap_or_else(|_| CString::new("UTF-8 error").unwrap());

    unsafe { __android_log_write(prio, tag.as_ptr(), text.as_ptr()); }
}

#[cfg(target_os = "android")]
pub fn init_android_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        write_android(7, &format!("PANIC: {}", info));
    }));
}

#[track_caller]
pub fn log(level: LevelOfLog, text: String) {
    let location = std::panic::Location::caller();    
    let file = std::path::Path::new(location.file()).file_name()
    .and_then(|name| name.to_str()).unwrap_or("unknown");

    let timestamp = get_timestamp();

    #[cfg(not(target_os = "android"))]
    println!("{}{} {}{} | {}: {}", level.color(), timestamp, level.label(), RESET, file, text);

    #[cfg(target_os = "android")]
    write_android(
        level.android_prio(),
        &format!("{}: {}", file, text)
    );

    if level == LevelOfLog::Critical {
        #[cfg(target_os = "android")]
        panic!("{}: {}", file, text);

        #[cfg(not(target_os = "android"))]
        panic!("{} {} | {}: {}", timestamp, level.label(), file, text);
    }
}