use std::collections::HashMap;

use super::{
    backend::GraphicsBackend,
    shader::{Shader, ShaderId}
};

pub struct GraphicsFactory<'a> {
    graphics: &'a dyn GraphicsBackend,
    
    shaders: HashMap<ShaderId, Shader>,
    next_shader_id: u64
}

impl<'a> GraphicsFactory<'a> {
    pub fn new(graphics: &'a Box<dyn GraphicsBackend>) -> Self {
        Self {
            graphics: graphics.as_ref(),
            shaders: HashMap::new(),
            next_shader_id: 1
        }
    }

    pub fn shader(&mut self) -> Shader {
        let id = ShaderId(self.next_shader_id);
        self.next_shader_id += 1;

        let shader = Shader::new(id);
        self.shaders.insert(id, shader.clone());

        shader
    }

    pub fn get_shader(&self, id: ShaderId) -> Option<Shader> { self.shaders.get(&id).cloned() }
    pub fn shader_count(&self) -> usize { self.shaders.len() }
}