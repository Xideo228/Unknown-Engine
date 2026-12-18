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
    ShaderError, ShaderSource,
    ShaderState, ShaderStateSource,
    ShaderStage, ShaderHandle
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderId(pub(crate) u64);

#[derive(Clone)]
pub struct Shader {
    id: ShaderId,
    data: Arc<Mutex<ShaderSource>>
}

impl Shader {
    pub(crate) fn new(id: ShaderId) -> Self {
        Self {
            id, data: Arc::new(Mutex::new(ShaderSource {
                stages: Vec::new(),
                program: None,
                state: ShaderState::Uncompiled
            }))
        }
    }

    pub fn add_stage(&self, source: impl Into<String>, stage: ShaderStage) -> Result<(), ShaderError> {
        let mut data = self.data.lock()
            .map_err(|_| ShaderError::LockError)?;

        if data.state == ShaderState::Destroyed { return Err(ShaderError::Destroyed) }
        if data.stages.iter().any(|s| s.stage == stage) { return Err(ShaderError::DuplicatedStage(stage)) }

        data.stages.push(ShaderStateSource {
            stage, source: source.into()
        });

        data.state = if data.program.is_some() {
            ShaderState::Dirty
        } else {
            ShaderState::Uncompiled
        };

        Ok(())
    }

    pub(crate) fn set_stage_program(&self, program: ShaderHandle) -> Result<(), ShaderError> {
        let mut data = self.data.lock()
            .map_err(|_| ShaderError::LockError)?;

        data.program = Some(program);

        return Ok(());
    }

    pub(crate) fn get_program(&self) -> Result<ShaderHandle, ShaderError> {
        let data = self.data.lock()
            .map_err(|_| ShaderError::LockError)?;

        return Ok(data.program.unwrap());
    }

    pub fn state(&self) -> Result<ShaderState, ShaderError> {
        let data = self.data.lock()
            .map_err(|_| ShaderError::LockError)?;

        Ok(data.state)
    }

    pub fn stage_count(&self) -> Result<usize, ShaderError> {
        let data = self.data.lock()
            .map_err(|_| ShaderError::LockError)?;

        Ok(data.stages.len())
    }

    pub fn id(&self) -> ShaderId { self.id }
}