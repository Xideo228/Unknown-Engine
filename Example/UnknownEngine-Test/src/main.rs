use unknown_engine::*;

fn main() {
    println!("Unknown Engine Test Application");
    println!("--------------------------------------------");

    let settings = EngineSettings::default();
    let mut engine = Engine::new(settings)
        .expect("Failed in initialize Engine");

    engine.renderer.set_clear_color(0.5, 0.0, 1.0, 1.0);

    engine.graphics

    while engine.window.is_running() {
        engine.renderer.begin_frame();

        if engine.window.is_focused() {

        }

        engine.renderer.end_frame();
        engine.window.poll_event();
    }
}