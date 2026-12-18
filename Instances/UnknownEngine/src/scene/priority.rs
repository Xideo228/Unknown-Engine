#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenePriority {
    High,
    Medium,
    Low
}

impl ScenePriority {
    pub fn to_string(&self) -> String {
        match self {
            Self::High => "High".to_string(),
            Self::Medium => "Medium".to_string(),
            Self::Low => "Low".to_string()
        }
    }
}