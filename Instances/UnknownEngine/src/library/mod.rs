mod loader;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "android")]
mod android;

pub use loader::Library;