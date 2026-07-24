/// 统一搜索结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult<NodeId, Cost> {
    /// 最短距离，若不可达则为 None
    pub distance: Option<Cost>,
    /// 最短路径上的节点序列，包含 source 和 target，若不可达则为 None
    pub path: Option<Vec<NodeId>>,
}

impl<NodeId, Cost> SearchResult<NodeId, Cost> {
    pub fn unreachable() -> Self {
        SearchResult {
            distance: None,
            path: None,
        }
    }

    pub fn reachable(distance: Cost, path: Vec<NodeId>) -> Self {
        SearchResult {
            distance: Some(distance),
            path: Some(path),
        }
    }

    pub fn is_reachable(&self) -> bool {
        self.distance.is_some()
    }
}

impl<NodeId: std::fmt::Debug, Cost: std::fmt::Debug> std::fmt::Display
    for SearchResult<NodeId, Cost>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (&self.distance, &self.path) {
            (Some(dist), Some(path)) => write!(f, "distance: {:?}, path: {:?}", dist, path),
            _ => write!(f, "unreachable"),
        }
    }
}
