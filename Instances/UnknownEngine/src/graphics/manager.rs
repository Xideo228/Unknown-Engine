use std::sync::{
    Arc, Mutex,
    atomic::{
        AtomicU32, Ordering
    }
};

use super::shader::Shader;

pub struct GraphicsFactory {
    next_shader_id: AtomicU32,
    shader_destruction_queue: Arc<Mutex<Vec<u32>>>  
}