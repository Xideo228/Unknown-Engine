//use unknown_engine::graphics::shader::ShaderSource;
use unknown_engine::platforms::*;
use unknown_engine::logger::*;
use unknown_engine::graphics::{
    *, mesh::*, shader::*
};

fn main() {
    #[cfg(target_os = "android")]
    const SHADER_HEADER: &str = "#version 300 es\n";
    #[cfg(target_os = "android")]
    const SHADER_HEADER_FRAG: &str = "precision mediump float;\n\n";

    #[cfg(not(target_os = "android"))]
    const SHADER_HEADER: &str = "#version 450 core\n";
    #[cfg(not(target_os = "android"))]
    const SHADER_HEADER_FRAG: &str = "\n";

    let settings= WindowSettings::default();
    let mut window = WindowManager::create(settings);

    let mut renderer = GraphicsManager::create(GraphicsAPI::OpenGL, &window);
    let mut factory = GraphicsFactory::new(&renderer);

    log(LevelOfLog::Info, format!("{}", renderer.get_string(0x1F02)));
    renderer.set_clear_color(0.0, 0.0, 1.0, 1.0);

    //let shader_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

    let vertex = format!(
        "{}\n
        \nlayout (location = 0) in vec3 a_position;
        \nlayout (location = 1) in vec3 a_color;\n
        \nout vec3 v_color;
        \nvoid main() {{\n
        \tgl_Position = vec4(a_position, 1.0);\n
        \tv_color = a_color;
        \n}}",
        SHADER_HEADER
    );

    let fragment = format!(
        "{}{}
        \nin vec3 v_color;\n
        \nout vec4 FragColor;\n
        \nvoid main() {{\n
        \tFragColor = vec4(v_color, 1.0);
        \n}}",
        SHADER_HEADER, SHADER_HEADER_FRAG
    );
    //let fragment = ShaderSource::from_file(ShaderStage::Fragment, shader_path.join("./assets/shaders/basic.frag")).expect("Failed to load Fragment shader");

    let shader = factory.shader();
    shader.add_stage(vertex, ShaderStage::Vertex);
    shader.add_stage(fragment, ShaderStage::Fragment);

    log(LevelOfLog::Info, format!("{:?} {:?}: {:?}", shader.id(), shader.state(), shader.stage_count()));

    //let program = renderer.create_shader(&vertex, &fragment).expect("Failed to create shader");

    let vertices = vec![
        -0.5, -0.5, 0.0, 1.0, 0.0, 0.0,
         0.5, -0.5, 0.0, 0.0, 1.0, 0.0,
         0.5,  0.5, 0.0, 0.0, 0.0, 1.0,
        -0.5,  0.5, 0.0, 1.0, 1.0, 1.0
    ];

    let indices = vec![
        0, 1, 2,
        2, 3, 0
    ];

    let layout = VertexLayout::new(vec![
        VertexAttribute::new(3),
        VertexAttribute::new(3)
    ]);

    let data = MeshData::new(vertices, Some(indices), layout).expect("Failed to create data for Mesh");
    let mesh = renderer.create_mesh(&data).expect("Failed to create Mesh");

    while window.is_running() {
        renderer.begin_frame();

        //renderer.use_shader(program);
        renderer.draw_mesh(mesh);

        renderer.end_frame();
        window.poll_event();
    }

    renderer.destroy_mesh(mesh);
    //renderer.destroy_shader(program);
}