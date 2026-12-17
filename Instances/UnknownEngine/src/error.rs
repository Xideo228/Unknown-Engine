#[derive(Debug)]
pub enum EngineError{
    Platform(String),
    Renderer(String),
    Graphics(String),
    Scene(String),

    InvalidState
}