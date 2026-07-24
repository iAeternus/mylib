/// 有向图的基本抽象，支持出边迭代和节点枚举
pub trait Graph {
    type NodeId;
    type Weight;

    /// 遍历所有节点的迭代器
    type NodeIter: Iterator<Item = Self::NodeId>;

    fn node_ids(&self) -> Self::NodeIter;

    /// 遍历从 `source` 出发的所有边的迭代器，返回 (邻居节点, 边权重)
    type OutEdgeIter<'a>: Iterator<Item = (Self::NodeId, Self::Weight)>
    where
        Self: 'a;

    fn out_edges(&self, source: &Self::NodeId) -> Self::OutEdgeIter<'_>;
}

/// 双向图，用于双向搜索算法
pub trait BiGraph: Graph {
    type InEdgeIter<'a>: Iterator<Item = (Self::NodeId, Self::Weight)>
    where
        Self: 'a;

    fn in_edges(&self, target: &Self::NodeId) -> Self::InEdgeIter<'_>;
}
