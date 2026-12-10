use std::{
    marker::PhantomData, rc::Rc, sync::Arc
};
use crate::platforms::{
    android::{
        AndroidWindow,
        native_window::NativeWindow
    }, Window
};

use super::{
    constants::*,
    egl::*, types::*
};

pub struct EglContext {
    display: EGLDisplay,
    config: EGLConfig,

    surface: EGLSurface,
    context: EGLContext,

    window: Option<Arc<NativeWindow>>,
    initialize: bool,

    _thread_bound: PhantomData<Rc<()>>
}

impl EglContext {
    pub(crate) fn new(win: &Window) -> Result<Self, String> {
        let mut result = Self {
            display: EGL_NO_DISPLAY,
            config: std::ptr::null_mut(),

            surface: EGL_NO_SURFACE,
            context: EGL_NO_CONTEXT,

            window: None,
            initialize: false,

            _thread_bound: PhantomData
        };

        result.initialize_display()?;
        result.choose_config()?;
        result.create_context()?;
        result.create_surface(&win.window);

        Ok(result)
    }

    pub(crate) fn create_surface(&mut self, window: &AndroidWindow) -> Result<(), String> {
        if !self.has_context() { return Err("EGL Context is not available".to_string()); }

        let native_window = window
            .get_window()
            .ok_or_else(|| "Android NativeWindow is unavailable".to_string())?;
        let mut visual_id = 0;

        if self.surface != EGL_NO_SURFACE && self.window.as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, &native_window)) { return self.make_current(); }
        if self.has_surface() { self.destroy_surface(); }

        unsafe {
            if eglGetConfigAttrib(
                self.display,
                self.config,
                EGL_NATIVE_VISUAL_ID,
                &mut visual_id) == EGL_FALSE {
                    return Err(Self::error("eglGetConfigAttrib"));
            }
        }

        if !native_window.set_buffers_geometry(visual_id) { return Err("ANativeWindow_setBuffersGeometry failed".into()); }

        let surface = unsafe {
            eglCreateWindowSurface(
                self.display,
                self.config,
                native_window.as_ptr().cast(),
                [EGL_NONE].as_ptr()
            )
        };

        if surface == EGL_NO_SURFACE { return Err(Self::error("eglCreateWindowSurface")); }

        self.surface = surface;
        self.window = Some(native_window);

        if let Err(error) = self.make_current() {
            self.destroy_surface();
            return Err(error);
        }

        /*if unsafe {
            eglMakeCurrent(
                self.display,
                self.surface,
                self.surface,
                self.context
            )
        } == EGL_FALSE {
            let error = Self::error("eglMakeCurrent");
            self.destroy_surface();
            return Err(error);
        }*/

        Ok(())
    }

    pub(crate) fn destroy_surface(&mut self) {
        if self.surface == EGL_NO_SURFACE { return; }

        unsafe {
            eglMakeCurrent(
                self.display,
                EGL_NO_SURFACE,
                EGL_NO_SURFACE,
                EGL_NO_CONTEXT
            );

            eglDestroySurface(self.display, self.surface);
        }

        self.surface = EGL_NO_SURFACE;
        self.window = None;
    }

    pub(crate) fn swap_buffers(&self) -> Result<(), String> {
        if self.context == EGL_NO_CONTEXT { return Err("EGL Context is not available".into()); }
        if self.surface == EGL_NO_SURFACE { return Err("EGL Surface is not available".into()); }

        if unsafe { eglSwapBuffers(self.display, self.surface) } == EGL_FALSE
            { return Err(Self::error("eglSwapBuffers")); }

        Ok(())
    }

    pub(crate) fn make_current(&self) -> Result<(), String> {
        if !self.has_surface() { return Err("EGL Surface is not available".to_string()); }
        if !self.has_context() { return Err("EGL Context is not available".to_string()); }

        if unsafe { eglMakeCurrent(self.display, self.surface, self.surface, self.context) } == EGL_FALSE
            { return Err(Self::error("eglMakeCurrent")); }

        Ok(())
    }

    pub(crate) fn has_surface(&self) -> bool { self.surface != EGL_NO_SURFACE }
    pub(crate) fn has_context(&self) -> bool { self.context != EGL_NO_CONTEXT }

    fn initialize_display(&mut self) -> Result<(), String> {
        unsafe {
            self.display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
            if self.display == EGL_NO_DISPLAY { return Err(Self::error("eglGetDisplay")); }

            let mut major = 0;
            let mut minor = 0;

            if eglInitialize(self.display, &mut major, &mut minor) == EGL_FALSE { return Err(Self::error("eglInitialize")); }

            self.initialize = true;

            if eglBindAPI(EGL_OPENGL_ES_API) == EGL_FALSE { return Err(Self::error("eglBindAPI")); }
        }

        Ok(())
    }

    fn choose_config(&mut self) -> Result<(), String> {
        let attributes = [
            EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
            EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT_KHR,

            EGL_RED_SIZE, 8,
            EGL_GREEN_SIZE, 8,
            EGL_BLUE_SIZE, 8,
            EGL_ALPHA_SIZE, 8,

            EGL_DEPTH_SIZE, 16,
            EGL_STENCIL_SIZE, 8,

            EGL_NONE
        ];

        let mut config = std::ptr::null_mut();
        let mut count = 0;

        unsafe {
            if eglChooseConfig(
                self.display, attributes.as_ptr(), &mut config, 1, &mut count) == EGL_FALSE
                { return Err(Self::error("eglChooseConfig")); }
        }

        if count == 0 || config.is_null() { return Err("No compatible OpenGL ES 3 configuration".into()) }

        self.config = config;
        Ok(())
    }

    fn create_context(&mut self) -> Result<(), String> {
        let attributes = [
            EGL_CONTEXT_CLIENT_VERSION, 3,
            EGL_NONE
        ];

        unsafe {
            self.context = eglCreateContext(
                self.display, 
                self.config,
                EGL_NO_CONTEXT,
                attributes.as_ptr()
            );
        }

        if self.context == EGL_NO_CONTEXT { return Err(Self::error("eglCreateContext")); }
        Ok(())
    }

    fn error(operation: &str) -> String {
        let error = unsafe { eglGetError() };
        format!("{} failed with EGL error 0x{:04X}",
            operation, error)
    }
}

impl Drop for EglContext {
    fn drop(&mut self) {
        self.destroy_surface();

        unsafe {
            if self.context != EGL_NO_CONTEXT {
                eglDestroyContext(self.display, self.context);
                self.context = EGL_NO_CONTEXT;
            }

            if self.initialize {
                eglTerminate(self.display);
                self.initialize = false;
            }
        }
    }
}