#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuType {
    Float, Int,
    Vec2, Vec3, Vec4,
    Mat4, Texture2D
}

impl GpuType {
    pub fn memory_layout(&self) -> (usize, usize) {
        match self {
            GpuType::Float | GpuType::Int => (4, 4),
            GpuType::Vec2 => (8, 8),
            GpuType::Vec3 => (12, 16),
            GpuType::Vec4 => (16, 16),
            GpuType::Mat4 => (64, 16),
            GpuType::Texture2D => (0, 0)
        }
    }

    pub fn glsl_name(&self) -> &'static str {
        match self {
            GpuType::Float => "float",
            GpuType::Int => "int",
            GpuType::Vec2 => "vec2",
            GpuType::Vec3 => "vec3",
            GpuType::Vec4 => "vec4",
            GpuType::Mat4 => "mat4",
            GpuType::Texture2D => "sampler2D"
        }
    }

    pub fn hlsl_name(&self) -> &'static str {
        match self {
            GpuType::Float => "float",
            GpuType::Int => "int",
            GpuType::Vec2 => "float2",
            GpuType::Vec3 => "float3",
            GpuType::Vec4 => "float4",
            GpuType::Mat4 => "float4x4",
            GpuType::Texture2D => "Texture2D"
        }
    }

    pub fn is_texture(&self) -> bool { matches!(self, GpuType::Texture2D) }
}