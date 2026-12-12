#[derive(Debug)]
pub(crate) enum ShaderState {
    Uncompiled,
    Ready,
    Dirty,
    Compiling,
    Failed,
    Destroyed,
}