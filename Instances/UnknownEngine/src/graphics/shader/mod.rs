mod shader;
mod parser;
mod property;
mod registry;

pub(crate) use parser::parse_shader;
pub(crate) use registry::ShaderRegistry;

pub use shader::Shaders;
pub use property::ShaderStage;