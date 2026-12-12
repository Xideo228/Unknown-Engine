use std::hash::Hash;



#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderSourceFormat {
    Glsl,
    SpirV
}