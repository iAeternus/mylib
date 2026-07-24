use crate::{error::Error, graph::Graph, query::Query, result::SearchResult, traits::PathSearch};
use std::collections::{HashMap, HashSet, VecDeque};

pub struct Bfs;

impl<G> PathSearch<G> for Bfs
where
    G: Graph,
    G::NodeId: Eq + std::hash::Hash + Clone,
    G::Weight: From<u32>, // 跳数 -> 权重
{
    fn shortest_path(
        &self,
        graph: &G,
        query: Query<G::NodeId>,
    ) -> Result<SearchResult<G::NodeId, G::Weight>, Error> {
        let node_exists = |id: &G::NodeId| graph.node_ids().any(|n| n == *id);
        if !node_exists(&query.source) || !node_exists(&query.target) {
            return Err(Error::InvalidNode);
        }

        let mut visited: HashSet<G::NodeId> = HashSet::new();
        let mut parent: HashMap<G::NodeId, G::NodeId> = HashMap::new();
        let mut queue: VecDeque<G::NodeId> = VecDeque::new();

        visited.insert(query.source.clone());
        queue.push_back(query.source.clone());

        while let Some(current) = queue.pop_front() {
            if current == query.target {
                // 重构路径
                let mut path = vec![current.clone()];
                let mut curr = current;
                while let Some(p) = parent.get(&curr) {
                    path.push(p.clone());
                    curr = p.clone();
                }
                path.reverse();
                let dis = G::Weight::from((path.len() - 1) as u32);
                return Ok(SearchResult {
                    distance: Some(dis),
                    path: Some(path),
                });
            }

            for (neighbor, _weight) in graph.out_edges(&current) {
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor.clone());
                    parent.insert(neighbor.clone(), current.clone());
                    queue.push_back(neighbor);
                }
            }
        }

        Ok(SearchResult {
            distance: None,
            path: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use petgraph::graph::UnGraph;

    #[test]
    fn test_bfs() {
        let mut g = UnGraph::<(), u32>::new_undirected();
        let a = g.add_node(());
        let b = g.add_node(());
        let c = g.add_node(());
        g.add_edge(a, b, 0);
        g.add_edge(b, c, 0);

        let res = Bfs
            .shortest_path(
                &g,
                Query {
                    source: a,
                    target: c,
                },
            )
            .unwrap();
        assert_eq!(res.path, Some(vec![a, b, c]));
        assert_eq!(res.distance, Some(2));
    }
}
