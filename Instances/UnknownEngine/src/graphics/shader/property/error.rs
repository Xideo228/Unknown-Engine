use super::ShaderStage;

#[derive(Debug)]
pub enum ShaderError {
    Destroyed,
    DuplicatedStage(ShaderStage),
    EmptySource,
    CompilationError(String),
    BackendError(String),
    NotCompiled,
    LockError
}