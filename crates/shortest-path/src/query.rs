/// 统一查询结构
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Query<NodeId> {
    pub source: NodeId,
    pub target: NodeId,
}

impl<NodeId> Query<NodeId> {
    pub fn new(source: NodeId, target: NodeId) -> Self {
        Self { source, target }
    }
}

impl<NodeId: std::fmt::Display> std::fmt::Display for Query<NodeId> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Query({} -> {})", self.source, self.target)
    }
}
