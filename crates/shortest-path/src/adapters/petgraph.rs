use petgraph::Direction;
use petgraph::graph::Graph as PetGraph;
use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

use crate::graph::{BiGraph, Graph};

impl<N, E, Ty> Graph for PetGraph<N, E, Ty>
where
    Ty: petgraph::EdgeType,
    E: Clone,
{
    type NodeId = NodeIndex<petgraph::graph::DefaultIx>;
    type Weight = E;

    type NodeIter = petgraph::graph::NodeIndices<petgraph::graph::DefaultIx>;

    fn node_ids(&self) -> Self::NodeIter {
        self.node_indices()
    }

    type OutEdgeIter<'a>
        = std::iter::Map<
        petgraph::graph::Edges<'a, E, Ty>,
        fn(petgraph::graph::EdgeReference<'a, E>) -> (Self::NodeId, E),
    >
    where
        N: 'a,
        E: 'a,
        Ty: 'a;

    fn out_edges(&self, source: &Self::NodeId) -> Self::OutEdgeIter<'_> {
        self.edges(*source)
            .map(|e| (e.target(), e.weight().clone()))
    }
}

impl<N, E, Ty> BiGraph for PetGraph<N, E, Ty>
where
    Ty: petgraph::EdgeType,
    E: Clone,
{
    type InEdgeIter<'a>
        = std::iter::Map<
        petgraph::graph::Edges<'a, E, Ty>,
        fn(petgraph::graph::EdgeReference<'a, E>) -> (Self::NodeId, E),
    >
    where
        N: 'a,
        E: 'a,
        Ty: 'a;

    fn in_edges(&self, target: &Self::NodeId) -> Self::InEdgeIter<'_> {
        self.edges_directed(*target, Direction::Incoming)
            .map(|e| (e.source(), e.weight().clone()))
    }
}
