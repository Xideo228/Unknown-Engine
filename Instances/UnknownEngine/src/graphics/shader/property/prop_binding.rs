use super::{
    UniformType, GpuType
};

#[derive(Debug, Clone)]
pub struct PropBinding {
    pub domain: UniformType,
    pub key: String,
    pub var_name: String,
    pub gpu_type: GpuType
}