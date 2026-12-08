use super::property::*;

pub fn compile_shader(raw_source: &str, register: &ShaderRegistry) -> Result<CompiledShader, String> {
    let mut body_lines = Vec::new();
    let mut ubo_fields = Vec::new();
    let mut textures = Vec::new();

    let mut current_ubo_fields: u32 = 0;
    let mut next_texture_slot: u32 = 0;

    for (line_idx, line) in raw_source.lines().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("#prop ") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
        }
    }
}