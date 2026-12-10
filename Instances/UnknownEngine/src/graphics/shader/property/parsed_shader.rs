use super::PropBinding;

#[derive(Debug, Clone)]
pub struct ParsedShader {
    pub source_code: String,
    pub props: Vec<PropBinding>
}