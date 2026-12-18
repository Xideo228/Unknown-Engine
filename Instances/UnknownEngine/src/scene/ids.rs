#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SceneId(u64);

impl SceneId {
    pub(crate) fn new(id: u64) -> SceneId { SceneId(id) }
    pub(crate) fn id(id: SceneId) -> u64 { id.0 }
}