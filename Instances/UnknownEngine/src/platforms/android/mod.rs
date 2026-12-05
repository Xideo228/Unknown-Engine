mod event_loop;
mod activity;
mod lifecycle;
mod ffi;
mod native_window;

pub(crate) mod platform;
pub(crate) mod context;

pub(crate) use event_loop::{
    AndroidCommands,
    AndroidEventLoop
};

pub use native_window::AndroidWindow;