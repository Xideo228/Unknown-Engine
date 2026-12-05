mod event_loop;
mod activity;
mod lifecycle;
mod bootstrap;
mod ffi;

pub(crate) mod native_window;
pub(crate) mod platform;
pub(crate) mod context;
pub(crate) mod egl;

pub(crate) use event_loop::*;
pub(crate) use native_window::AndroidWindow;

pub use bootstrap::initialize;