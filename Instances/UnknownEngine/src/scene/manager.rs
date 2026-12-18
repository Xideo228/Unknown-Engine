use std::collections::HashMap;
use super::{
    SceneId, Scene,
    ScenePriority
};

pub struct SceneManager {
    scenes: HashMap<SceneId, Scene>,

    next_scene_id: u64
}

impl SceneManager {
    pub(crate) fn new() -> Self {
        SceneManager {
            scenes: HashMap::new(),

            next_scene_id: 1
        }
    }

    pub fn create(&mut self, name: &str, priority: ScenePriority) -> &Scene {
        let scene = Scene::new(name, priority);

        let id = SceneId::new(self.next_scene_id);
        self.next_scene_id += 1;
        
        self.scenes.insert(id, scene);

        return self.scenes.get(&id).unwrap();
    }
}