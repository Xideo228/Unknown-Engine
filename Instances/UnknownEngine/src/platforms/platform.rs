use crate::platforms::{
    Window,
    WindowSettings
};

pub trait Platform {
    fn create_surface(&mut self, settings:WindowSettings) -> Window;
}

pub trait EventPump {
    fn poll_event(&mut self);
    fn is_running(&self) -> bool;
    fn is_focused(&self) -> bool;
}