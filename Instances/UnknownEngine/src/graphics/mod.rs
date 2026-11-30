mod enums;
#[cfg(target_os = "windows")]
mod opengl;
#[cfg(target_os = "windows")]
mod factory;
mod backend;
mod asset;

pub use enums::GraphicsAPI;
pub use backend::GraphicsBackend;
#[cfg(target_os = "windows")]
pub use factory::GraphicsFactory;

pub mod mesh;
pub mod shader;