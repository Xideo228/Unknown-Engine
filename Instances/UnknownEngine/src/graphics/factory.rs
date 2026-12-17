use std::collections::HashMap;
use crate::graphics::GraphicsBackend;

use super::{
    shader::{
        Shader, ShaderId
    }, mesh::{
        MeshData, MeshHandle,
        VertexLayout, VertexAttribute
    }
};

pub struct GraphicsFactory {
    graphics: 

    shaders: HashMap<ShaderId, Shader>,
    next_shader_id: u64,

    mesh: HashMap<MeshHandle, MeshData>,
    next_mesh_id: u64
}

impl<'a> GraphicsFactory<'a> {
    pub fn new(graphics: &'a Box<dyn GraphicsBackend>) -> Self {
        Self {
            shaders: HashMap::new(),
            next_shader_id: 1,

            mesh: HashMap::new(),
            next_mesh_id: 1
        }
    }

    pub fn shader(&mut self) -> Shader {
        let id = ShaderId(self.next_shader_id);
        self.next_shader_id += 1;

        let shader = Shader::new(id);
        self.shaders.insert(id, shader.clone());

        shader
    }

    pub fn mesh(&mut self) -> MeshData {
        let vertices = vec![
            -0.5, -0.5, 0.0, 1.0, 0.0, 0.0,
             0.5, -0.5, 0.0, 0.0, 1.0, 0.0,
             0.5,  0.5, 0.0, 0.0, 0.0, 1.0,
            -0.5,  0.5, 0.0, 1.0, 1.0, 1.0
        ];

        let indices = vec![
            0, 1, 2,
            2, 3, 0
        ];

        let layout = VertexLayout::new(vec![
            VertexAttribute::new(3),
            VertexAttribute::new(3)
        ]);

        MeshData::new(vertices, Some(indices), layout)
            .expect("Failed to create mesh data");

        
    }

    pub fn get_shader(&self, id: ShaderId) -> Option<Shader> { self.shaders.get(&id).cloned() }
    pub fn shader_count(&self) -> usize { self.shaders.len() }
}