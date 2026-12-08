use super::UniformType;

#[derive(Debug, Clone)]
pub struct TextureBinding {
    pub domain: UniformType,
    pub key: String,
    pub var_name: String,
    pub slot: u32
}