mod settings;
mod manager;
mod platform;
mod time;

#[cfg(test)]
mod tests;

mod window;

#[cfg(target_family = "windows")]
pub(crate) use time::time::get_timestamp;

#[cfg(target_family = "unix")]
pub(crate) use time::time::get_timestamp;

#[cfg(target_os = "windows")]
pub(crate) mod windows;

#[cfg(target_os = "android")]
pub mod android;

pub(crate) mod types;

pub use settings::WindowSettings;
pub use manager::WindowManager;
pub use platform::EventPump;
pub use window::Window;