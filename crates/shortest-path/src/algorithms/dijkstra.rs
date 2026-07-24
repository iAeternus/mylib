use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::{error::Error, graph::Graph, query::Query, result::SearchResult, traits::PathSearch};

pub struct Dijkstra;

impl<G> PathSearch<G> for Dijkstra
where
    G: Graph,
    G::NodeId: Eq + std::hash::Hash + Clone + Ord,
    G::Weight: std::ops::Add<Output = G::Weight> + Ord + Copy + Default,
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

        let mut dist = HashMap::new();
        let mut parent: HashMap<G::NodeId, G::NodeId> = HashMap::new();
        let mut heap = BinaryHeap::new();

        dist.insert(query.source.clone(), G::Weight::default());
        heap.push(Reverse((G::Weight::default(), query.source.clone())));

        while let Some(Reverse((cost, node))) = heap.pop() {
            if node == query.target {
                // 重构路径
                let mut path = vec![node.clone()];
                let mut cur = node;
                while let Some(p) = parent.get(&cur) {
                    path.push(p.clone());
                    cur = p.clone();
                }
                path.reverse();
                return Ok(SearchResult {
                    distance: Some(cost),
                    path: Some(path),
                });
            }

            if let Some(&best) = dist.get(&node) {
                if cost > best {
                    continue;
                }
            }

            for (next, weight) in graph.out_edges(&node) {
                let next_cost = cost + weight;
                let is_shorter = match dist.get(&next) {
                    Some(&d) => next_cost < d,
                    None => true,
                };
                if is_shorter {
                    dist.insert(next.clone(), next_cost);
                    parent.insert(next.clone(), node.clone());
                    heap.push(Reverse((next_cost, next.clone())));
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
    fn test_dijkstra() {
        let mut g = UnGraph::<(), u32>::new_undirected();
        let a = g.add_node(());
        let b = g.add_node(());
        let c = g.add_node(());
        g.add_edge(a, b, 10);
        g.add_edge(b, c, 20);
        g.add_edge(a, c, 25);
        let res = Dijkstra
            .shortest_path(
                &g,
                Query {
                    source: a,
                    target: c,
                },
            )
            .unwrap();
        assert_eq!(res.distance, Some(25));
        assert_eq!(res.path, Some(vec![a, c]));
    }
}
