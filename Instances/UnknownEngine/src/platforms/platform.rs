use crate::platforms::WindowSettings;

pub trait Platform {
    type Window;

    fn create_window(&mut self, settings:WindowSettings) -> Self::Window;
}

pub trait EventPump {
    fn poll_event(&mut self);
    fn is_running(&self) -> bool;
    fn is_focused(&self) -> bool;
}