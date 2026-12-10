use crate::{
    logger::*,
    graphics::GraphicsAPI
};
use super::{
    registry::ShaderRegistry,
    property::*
};

// pub fn compile_shader(raw_source: &str, registry: &ShaderRegistry, backend: GraphicsAPI) -> Result<CompiledShader, String> {
//     let mut body_lines = Vec::new();
//     let mut ubo_fields = Vec::new();
//     let mut textures = Vec::new();

//     let mut current_ubo_offset: u32 = 0;
//     let mut next_texture_slot: u32 = 0;

//     for (line_idx, line) in raw_source.lines().enumerate() {
//         let trimmed = line.trim();

//         if trimmed.starts_with("#prop ") {
//             let parts: Vec<&str> = trimmed.split_whitespace().collect();
//             if parts.len() != 3 { return Err(format!("Line {}: invalid #prop syntax", line_idx + 1)); }

//             let mut path_parts = parts[1].splitn(2, ".");
//             let domain_str = path_parts.next().ok_or("Missing domain")?;
//             let key = path_parts.next().ok_or_else(|| format!("Line {}: missing property key", line_idx + 1))?;
//             let var_name = parts[2];

//             let domain = match domain_str {
//                 "Engine" => UniformType::Engine,
//                 "Game" => UniformType::Game,
//                 _ => return Err(format!("Line {}: unknown engine '{}'", line_idx + 1, domain_str))
//             };

//             let gpu_type = registry.get_type(domain, key)
//                 .ok_or_else(|| format!("Line {}: property '{}.{}' is not registered", line_idx + 1, domain_str, key))?;

//             if gpu_type.is_texture() {
//                 textures.push(TextureBinding {
//                     domain,
//                     key: key.to_string(),
//                     var_name: var_name.to_string(),
//                     slot: next_texture_slot
//                 });
//                 next_texture_slot += 1;
//             } else {
//                 let (size, align) = gpu_type.memory_layout();

//                 let remainder = current_ubo_offset % align;
//                 if remainder != 0 { current_ubo_offset += align - remainder; }

//                 ubo_fields.push(UboField {
//                     domain, key: key.to_string(),
//                     var_name: var_name.to_string(),
//                     gpu_type, offset: current_ubo_offset,
//                     size
//                 });

//                 current_ubo_offset += size;
//             }

//             log(LevelOfLog::Info, format!("{}.{} {}", domain_str, key.to_string(), var_name.to_string()))
//         } else { body_lines.push(line); }
//     }

//     let ubo_total_size = if current_ubo_offset > 0 { (current_ubo_offset + 15) % !15 }
//         else { 0 };
    
//     let header = generate_header(&ubo_fields, &textures, backend);
//     let source_code = format!("{}\n{}", header, body_lines.join("\n"));

//     Ok(CompiledShader {
//         source_code,
//         ubo_fields,
//         ubo_total_size,
//         textures
//     })
// }

pub fn parse_shader(raw_source: &str, registry: &ShaderRegistry) -> Result<ParsedShader, String> {
    let mut out_lines = Vec::new();
    let mut props = Vec::new();

    for (line_idx, line) in raw_source.lines().enumerate() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("#prop") {
            let valid_sep = rest.is_empty() || rest.starts_with(char::is_whitespace);
            if valid_sep {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() != 2 { return Err(format!("Line {}: invalid #prop syntax", line_idx + 1)); }

                let mut path = parts[0].splitn(2, ".");
                let domain_str = path.next().ok_or("Missing domain")?;
                let key = path.next()
                    .ok_or_else(|| format!("Line {}: missing property key", line_idx + 1))?;
                let var_name = parts[1];

                let domain = match domain_str {
                    "Engine" => UniformType::Engine,
                    "Game" => UniformType::Game,
                    _ => return Err(format!("Line {}: unknown domain '{}'", line_idx + 1, domain_str))
                };

                let gpu_type = registry.get_type(domain, key).ok_or_else(|| {
                    format!("Line {}: property '{}.{}' is not registered", line_idx + 1, domain_str, key)
                })?;

                props.push(PropBinding {
                    domain,
                    key: key.to_string(),
                    var_name: var_name.to_string(),
                    gpu_type
                });

                out_lines.push("");
                continue;
            }
        }

        out_lines.push(line);
    }

    let mut source_code = out_lines.join("\n");
    if raw_source.ends_with("\n") { source_code.push('\n'); }

    Ok(ParsedShader { source_code, props })
}