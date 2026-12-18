use unknown_engine::*;
use unknown_engine::scene::ScenePriority;
use unknown_engine::logger::*;

fn main() {
    println!("Unknown Engine Test Application");
    println!("--------------------------------------------");

    let settings = EngineSettings::default();
    let mut engine = Engine::new(settings)
        .expect("Failed in initialize Engine");

    engine.renderer.set_clear_color(0.5, 0.0, 1.0, 1.0);

    let mesh = engine.graphics.mesh(&mut *engine.renderer);
    
    let vertex = "#version 330 core\n
        \nlayout (location = 0) in vec3 a_position;
        \nlayout (location = 1) in vec3 a_color;\n
        \nout vec3 v_color;
        \nvoid main() {{\n
        \tgl_Position = vec4(a_position, 1.0);\n
        \tv_color = a_color;
        \n}}";

    let fragment = "#version 330 core\n
        \nin vec3 v_color;\n
        \nout vec4 FragColor;\n
        \nvoid main() {{\n
        \tFragColor = vec4(v_color, 1.0);
        \n}}";

    let program = engine.renderer.create_shader(&vertex, &fragment)
        .expect("Failed create Shader");

    let scene = engine.scene.create("TestScene", ScenePriority::Medium);

    log(LevelOfLog::Info, format!("{}: {}", scene.name, scene.priority.to_string()));

    while engine.window.is_running() {
        engine.renderer.begin_frame();
        engine.renderer.use_shader(&program);

        if engine.window.is_focused() {
            engine.renderer.draw_mesh(mesh);
        }

        engine.renderer.end_frame();
        engine.window.poll_event();
    }

    engine.renderer.destroy_mesh(mesh);
    engine.renderer.destroy_shader(&program);

    println!("GOODBYE!!!")
}