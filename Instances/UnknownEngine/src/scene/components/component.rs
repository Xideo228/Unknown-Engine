pub trait Component {
    fn initialize(&mut self);
    fn update(&self);
    fn render(&self);
}