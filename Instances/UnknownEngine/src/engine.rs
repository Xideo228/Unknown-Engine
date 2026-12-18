use crate::{
    EngineError, EngineSettings, EngineState, graphics::{
        GraphicsAPI, GraphicsBackend, GraphicsFactory, GraphicsManager,
    }, platforms::{
        Platform, Window, WindowManager
    }, scene::{Scene, SceneManager}
};

use std::{os::raw, sync::{
    Arc, Mutex
}};

pub struct Engine {
    pub window: Window,
    pub renderer: Box<dyn GraphicsBackend>,
    pub graphics: GraphicsFactory,
    pub scene: SceneManager,
    
    pub state: EngineState
}

impl Engine {
    pub fn new(config: EngineSettings) -> Result<Self, EngineError> {
        let window = WindowManager::create(config);
        let renderer = GraphicsManager::create(GraphicsAPI::OpenGL, &window);
        let graphics = GraphicsFactory::new();
        let scene = SceneManager::new();

        Ok(
            Self {
                window, renderer, graphics, scene,
                state: EngineState::Created
            }
        )
    }
}