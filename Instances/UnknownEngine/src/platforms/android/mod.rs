mod event_loop;
mod activity;
mod lifecycle;
mod bootstrap;
mod ffi;
mod native_window;

pub(crate) mod platform;
pub(crate) mod context;

pub(crate) use event_loop::*;
pub(crate) use native_window::AndroidWindow;

pub use bootstrap::initialize;