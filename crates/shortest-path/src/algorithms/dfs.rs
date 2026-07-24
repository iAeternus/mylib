use std::collections::{HashMap, HashSet};

use crate::{error::Error, graph::Graph, query::Query, result::SearchResult, traits::PathSearch};

pub struct Dfs;

impl<G> PathSearch<G> for Dfs
where
    G: Graph,
    G::NodeId: Eq + std::hash::Hash + Clone,
{
    fn shortest_path(
        &self,
        graph: &G,
        query: Query<<G as Graph>::NodeId>,
    ) -> Result<SearchResult<<G as Graph>::NodeId, <G as Graph>::Weight>, Error> {
        let node_exists = |id: &G::NodeId| graph.node_ids().any(|n| n == *id);
        if !node_exists(&query.source) || !node_exists(&query.target) {
            return Err(Error::InvalidNode);
        }

        let mut visited = HashSet::new();
        let mut parent: HashMap<G::NodeId, G::NodeId> = HashMap::new();
        let mut stack = vec![query.source.clone()];

        visited.insert(query.source.clone());

        while let Some(current) = stack.pop() {
            if current == query.target {
                // 重构路径
                let mut path = vec![current.clone()];
                let mut cur = current;
                while let Some(p) = parent.get(&cur) {
                    path.push(p.clone());
                    cur = p.clone();
                }
                path.reverse();
                return Ok(SearchResult {
                    distance: None,
                    path: Some(path),
                });
            }

            for (neighbor, _) in graph.out_edges(&current) {
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor.clone());
                    parent.insert(neighbor.clone(), current.clone());
                    stack.push(neighbor);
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

    use petgraph::graph::DiGraph;

    #[test]
    fn test_dfs() {
        let mut g = DiGraph::<(), ()>::new();
        let a = g.add_node(());
        let b = g.add_node(());
        let c = g.add_node(());
        g.add_edge(a, b, ());
        g.add_edge(b, c, ());
        let res = Dfs
            .shortest_path(
                &g,
                Query {
                    source: a,
                    target: c,
                },
            )
            .unwrap();
        assert_eq!(res.path, Some(vec![a, b, c]));
        assert!(res.distance.is_none());
    }
}
