use super::{
    ShaderHandle, ShaderStage,
    ShaderState
};

pub(crate) struct ShaderSource {
    pub stages: Vec<ShaderStateSource>,
    pub program: Option<ShaderHandle>,
    pub state: ShaderState
}

pub(crate) struct ShaderStateSource {
    pub source: String,
    pub stage: ShaderStage
}