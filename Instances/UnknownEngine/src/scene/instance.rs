use super::components::Component;

pub struct Instance {
    components: Vec<Box<dyn Component>>
}

impl Instance {
    pub(crate) fn add() -> Self {
        Self {
            components: Vec::new()
        }
    }
}