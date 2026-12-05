use crate::{
    graphics::{
        GraphicsAPI, GraphicsBackend,
        opengl::gl::GL
    }, platforms::Window
};

#[cfg(target_os = "windows")]
use super::opengl::windows::*;

#[cfg(target_os = "android")]
use super::opengl::android::*;

pub struct GraphicsFactory;

impl GraphicsFactory {
    pub fn create(api: GraphicsAPI, win: &Window) -> Box<dyn GraphicsBackend> {
        match api {
            GraphicsAPI::OpenGL => {
                #[cfg(target_os = "windows")]
                wgl::init(&win);
                Box::new(GL::new(win.clone()))
            }

            GraphicsAPI::Vulkan => {
                panic!("In current time Vulkan API not support");
                //Box::new(Vulkan::new(win).expect("Failed to initialize Vulkan backend"))
            },
            GraphicsAPI::DirectX11 => todo!()
        }
    }
}