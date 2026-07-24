use std::fmt;

/// 统一错误类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 图中不存在该节点
    InvalidNode,
    /// 源点和目标之间不存在路径
    NoPath,
    /// 图中存在负权边
    NegativeWeight,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidNode => write!(f, "invalid node: node not found in graph"),
            Error::NoPath => write!(f, "no path exists between source and target"),
            Error::NegativeWeight => write!(f, "graph contains negative weight edge"),
        }
    }
}

impl std::error::Error for Error {}
