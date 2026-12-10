use std::collections::HashMap;
use super::property::*;

#[derive(Debug, Clone)]
pub struct ShaderRegistry {
    engine: HashMap<String, GpuType>,
    game: HashMap<String, GpuType>
}

impl ShaderRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            engine: HashMap::new(),
            game: HashMap::new()
        };

        reg.register_engine("MainTexture", GpuType::Texture2D);
        reg.register_engine("NormalMap", GpuType::Texture2D);
        reg.register_engine("ShadowMap", GpuType::Texture2D);
        reg.register_engine("MVP", GpuType::Mat4);
        reg.register_engine("Model", GpuType::Mat4);
        reg.register_engine("ViewProj", GpuType::Mat4);
        reg.register_engine("Time", GpuType::Float);
        reg.register_engine("CameraPos", GpuType::Vec3);

        reg
    }

    pub fn register(&mut self, key: &str, gpu_type: GpuType) -> Result<(), String> {
        if self.game.contains_key(key) { return Err(format!("Property Game.{} already registered", key)); }

        self.game.insert(key.to_string(), gpu_type);
        Ok(())
    }

    pub fn get_type(&self, domain: UniformType, key: &str) -> Option<GpuType> {
        match domain {
            UniformType::Engine => self.engine.get(key).copied(),
            UniformType::Game => self.game.get(key).copied()
        }
    }

    fn register_engine(&mut self, key: &str, gpu_type: GpuType) { self.engine.insert(key.to_string(), gpu_type); }
}