#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Created,
    Initializing,
    Ready,
    Running,
    Stopping,
    Destroyed
}