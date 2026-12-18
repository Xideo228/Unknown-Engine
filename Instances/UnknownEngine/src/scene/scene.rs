use super::ScenePriority;

#[derive(Debug, Clone)]
pub struct Scene {
    pub name: String,
    pub priority: ScenePriority
}

impl Scene {
    pub(crate) fn new(name: &str, priority: ScenePriority) -> Self {
        Self {
            name: name.to_string(),
            priority
        }
    }
}