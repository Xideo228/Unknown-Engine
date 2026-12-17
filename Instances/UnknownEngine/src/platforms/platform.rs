use crate::{
    EngineSettings,
    platforms::Window
};

pub trait Platform {
    fn create_surface(&mut self, settings: EngineSettings) -> Window;
}

pub trait EventPump {
    fn poll_event(&mut self);
    fn is_running(&self) -> bool;
    fn is_focused(&self) -> bool;
}