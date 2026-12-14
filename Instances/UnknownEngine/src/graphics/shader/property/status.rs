#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShaderState {
    Uncompiled,
    Ready,
    Dirty,
    Compiling,
    Failed,
    Destroyed,
}