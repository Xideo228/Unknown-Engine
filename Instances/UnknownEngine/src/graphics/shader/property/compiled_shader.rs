use super::{
    TextureBinding, UboField
};

#[derive(Debug, Clone)]
pub struct CompiledShader {
    pub source_code: String,
    pub ubo_fields: Vec<UboField>,
    pub ubo_total_size: u32,
    pub textures: Vec<TextureBinding>
}