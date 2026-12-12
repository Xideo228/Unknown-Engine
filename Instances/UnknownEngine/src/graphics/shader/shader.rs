// use std::collections::HashMap;
// use super::{
//     property::ParsedShader,
//     ShaderRegistry,
//     parse_shader
// };

// #[derive(Debug, Clone)]
// pub struct Shaders {
//     pub(crate) next_id: u32,
//     pub(crate) registry: ShaderRegistry,
//     pub(crate) shaders: HashMap<u32, ParsedShader>
// }

// impl Shaders {
//     pub(crate) fn new() -> Self { Self { next_id: 1, registry: ShaderRegistry::new(), shaders: HashMap::new() } }

//     pub(crate) fn push(&mut self, raw_source: &str) -> u32 {
//         let id = self.next_id;
//         self.next_id = self.next_id.checked_add(1).expect("Shader ID overflow");
//         let shader = parse_shader(raw_source, &self.registry)
//             .expect("Failed parse Shader");
//         self.shaders.insert(id, shader);
//         id
//     }

//     pub(crate) fn get(&mut self, id: u32) -> Option<&ParsedShader> {
//         self.shaders.get(&id)
//     }
// }

use std::sync::{
    Arc, Mutex
};

use super::property::{
    ShaderSource, ShaderHandle,
    ShaderState, ShaderStatus
};

#[derive(Debug, Clone)]
pub(crate) struct ShaderID(u32);

#[derive(Debug, Clone)]
pub struct Shader {
    id: ShaderID,
    source: ShaderSource,
    program: Option<ShaderHandle>,
    state: ShaderState
}

impl Shader {
    pub(crate) fn new() -> Self {
        Self {
            resource: Arc::new(ShaderResource {
                sources: Mutex::new(Vec::new()),
                state: Mutex::new(ShaderState::Uncompiled),
            }),
        }
    }

    pub fn add_stage(
        &self,
        source: ShaderSource,
    ) -> Result<(), String> {
        let mut state = self.resource.state
            .lock()
            .map_err(|_| "Shader state lock poisoned")?;

        if matches!(*state, ShaderState::Destroyed) {
            return Err("Shader has been destroyed".into());
        }

        let mut sources = self.resource.sources
            .lock()
            .map_err(|_| "Shader sources lock poisoned")?;

        if sources.iter().any(|src| src.stage() == source.stage()) {
            return Err("Shader stage already exists".into());
        }

        sources.push(source);
        *state = ShaderState::Uncompiled;

        Ok(())
    }

    pub fn status(&self) -> ShaderStatus {
        match self.resource.state.lock() {
            Ok(state) => match *state {
                ShaderState::Uncompiled => ShaderStatus::Uncompiled,
                ShaderState::Ready(_) => ShaderStatus::Ready,
                ShaderState::Destroyed => ShaderStatus::Destroyed,
            },
            Err(_) => ShaderStatus::Destroyed,
        }
    }

    pub fn clone(&self) -> Self { Self { resource: Arc::clone(&self.resource) } }
}