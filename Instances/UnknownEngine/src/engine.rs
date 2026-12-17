use crate::{
    EngineState, EngineSettings,
    EngineError,
    graphics::{
        GraphicsBackend, GraphicsFactory,
        GraphicsManager, GraphicsAPI,
    },
    platforms::{
        Window, Platform,
        WindowManager
    }
};

pub struct Engine {
    pub window: Window,
    pub renderer: Box<dyn GraphicsBackend>,
    pub graphics: GraphicsFactory,
    
    pub state: EngineState
}

impl Engine {
    pub fn new(config: EngineSettings) -> Result<Self, EngineError> {
        let window = WindowManager::create(config);
        let renderer = GraphicsManager::create(GraphicsAPI::OpenGL, &window);
        let graphics = GraphicsFactory::new();

        Ok(
            Self {
                window, renderer, graphics,
                state: EngineState::Created
            }
        )
    }
}