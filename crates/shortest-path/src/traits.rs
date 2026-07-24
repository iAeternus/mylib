use crate::{error::Error, graph::Graph, query::Query, result::SearchResult};

/// 在线最短路径算法统一接口
pub trait PathSearch<G: Graph> {
    fn shortest_path(
        &self,
        graph: &G,
        query: Query<G::NodeId>,
    ) -> Result<SearchResult<G::NodeId, G::Weight>, Error>;
}

/// 预处理算法接口
pub trait Preprocess<G: Graph> {
    type Prepared;
    fn preprocess(&self, graph: &G) -> Self::Prepared;
}

/// 预处理后查询接口
pub trait PreparedPathSearch {
    type NodeId;
    type Weight;

    fn shortest_path(&self, query: Query<Self::NodeId>)
    -> SearchResult<Self::NodeId, Self::Weight>;
}

/// 启发式函数接口
pub trait Heuristic<G: Graph> {
    fn estimate(&self, graph: &G, current: G::NodeId, target: G::NodeId) -> G::Weight;
}
