use super::{
    UniformType, GpuType
};

#[derive(Debug, Clone)]
pub struct UboField {
    pub domain: UniformType,
    pub key: String,
    pub var_name: String,
    pub gpu_type: GpuType,
    pub offset: u32,
    pub size: u32
}

