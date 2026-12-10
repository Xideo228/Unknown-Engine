#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuType {
    Float, Int,
    Vec2, Vec3, Vec4,
    Mat4, Texture2D
}

impl GpuType {
    pub fn memory_layout(&self) -> (u32, u32) {
        match self {
            GpuType::Float | GpuType::Int => (4, 4),
            GpuType::Vec2 => (8, 8),
            GpuType::Vec3 => (12, 16),
            GpuType::Vec4 => (16, 16),
            GpuType::Mat4 => (64, 16),
            GpuType::Texture2D => (0, 0)
        }
    }
}