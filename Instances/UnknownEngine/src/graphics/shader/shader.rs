use std::collections::HashMap;
use super::{
    property::ParsedShader,
    ShaderRegistry,
    parse_shader
};

#[derive(Debug, Clone)]
pub struct Shaders {
    pub(crate) next_id: u32,
    pub(crate) registry: ShaderRegistry,
    pub(crate) shaders: HashMap<u32, ParsedShader>
}

impl Shaders {
    pub(crate) fn new() -> Self { Self { next_id: 1, registry: ShaderRegistry::new(), shaders: HashMap::new() } }

    pub(crate) fn push(&mut self, raw_source: &str) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).expect("Shader ID overflow");
        let shader = parse_shader(raw_source, &self.registry)
            .expect("Failed parse Shader");
        self.shaders.insert(id, shader);
        id
    }

    pub(crate) fn get(&mut self, id: u32) -> Option<&ParsedShader> {
        self.shaders.get(&id)
    }
}