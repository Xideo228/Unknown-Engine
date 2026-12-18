use super::components::Component;

pub struct Instance {
    components: Vec<Box<dyn Component>>
}

impl Instance {
    pub(crate) fn new() -> Self {
        Self {
            components: Vec::new()
        }
    }

    pub fn add<T: Component + 'static>(&mut self, component: T) {
        self.components.push(Box::new(component));
    }

    pub(crate) fn initialize(&mut self) {
        for comp in &mut self.components {
            comp.initialize();
        }
    }

    pub(crate) fn update(&mut self) {
        for comp in &mut self.components {
            comp.update();
        }
    }

    pub(crate) fn render(&mut self) {
        for comp in &mut self.components {
            comp.render();
        }
    }
}