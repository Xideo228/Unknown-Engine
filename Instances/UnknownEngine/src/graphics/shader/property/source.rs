use std::path::PathBuf;

use super::ShaderStage;

#[derive(Debug, Clone)]
pub enum ShaderSourceData {
    File(PathBuf),
    String(String),
    SpirV(Vec<u32>)
}

#[derive(Debug, Clone)]
pub struct ShaderSource {
    stage: ShaderStage,
    data: ShaderSourceData
}

impl ShaderSource {
    pub fn from_file(stage: ShaderStage, path: impl Into<PathBuf>) -> Self {
        Self {
            stage,
            data: ShaderSourceData::File(path.into())
        }
    }

    pub fn from_string(stage: ShaderStage, src: impl Into<String>) -> Self {
        Self {
            stage,
            data: ShaderSourceData::String(src.into())
        }
    }

    pub fn from_spirv(stage: ShaderStage, src: Vec<u32>) -> Self {
        Self {
            stage,
            data: ShaderSourceData::SpirV(src.into())
        }
    }

    pub fn stage(&self) -> ShaderStage {
        self.stage
    }
}