// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{HashMap, HashSet};

use petgraph::{
    algo::toposort,
    graph::EdgeIndex,
    visit::{EdgeFiltered, EdgeRef, IntoEdges, IntoNeighbors},
};

use crate::graph::{Edge, Graph};

/// Find rendered Uses edges with another Uses-only path to the same target.
pub(super) fn hidden_edges<N>(graph: &Graph<N, Edge>) -> HashSet<EdgeIndex> {
    let uses = EdgeFiltered::from_fn(graph, |edge| *edge.weight() == Edge::Uses);
    let Ok(nodes) = toposort(&uses, None) else {
        // Do not remove any Uses edges when this view contains a cycle.
        return HashSet::new();
    };
    let ranks: HashMap<_, _> = nodes
        .iter()
        .enumerate()
        .map(|(i, &node)| (node, i))
        .collect();

    let mut hidden = HashSet::new();
    let mut reachable = HashSet::new();
    let mut stack = Vec::new();
    let mut edges = Vec::new();
    for source in nodes {
        edges.extend(uses.edges(source).map(|edge| (edge.id(), edge.target())));
        if edges.len() > 1 {
            // Any alternate path must begin at an earlier direct target in
            // topological order. Visit each descendant only once per source.
            edges.sort_unstable_by_key(|&(_, target)| ranks[&target]);
            let last = ranks[&edges.last().unwrap().1];
            for &(edge, target) in &edges {
                if reachable.contains(&target) {
                    hidden.insert(edge);
                    continue;
                }
                stack.extend(uses.neighbors(target));
                while let Some(node) = stack.pop() {
                    if ranks[&node] <= last && reachable.insert(node) {
                        stack.extend(uses.neighbors(node));
                    }
                }
            }
            reachable.clear();
        }
        edges.clear();
    }
    hidden
}

#[cfg(test)]
mod tests {
    use super::{Edge, Graph, HashSet, hidden_edges};

    #[test]
    fn hides_only_uses_edges_implied_by_uses_paths() {
        let mut graph = Graph::default();
        let [a, b, c, d] = [(); 4].map(|()| graph.add_node(()));
        graph.add_edge(a, b, Edge::Uses);
        graph.add_edge(b, c, Edge::Uses);
        graph.add_edge(c, d, Edge::Uses);
        let ac = graph.add_edge(a, c, Edge::Uses);
        let ad = graph.add_edge(a, d, Edge::Uses);
        graph.add_edge(a, c, Edge::Owns);
        graph.add_edge(d, a, Edge::Owns);

        assert_eq!(hidden_edges(&graph), HashSet::from([ac, ad]));
    }

    #[test]
    fn keeps_uses_edges_not_implied_by_uses_paths_in_this_view() {
        let mut graph = Graph::default();
        let [a, b, c] = [(); 3].map(|()| graph.add_node(()));
        graph.add_edge(a, b, Edge::Owns);
        graph.add_edge(b, c, Edge::Uses);
        graph.add_edge(a, c, Edge::Uses);
        assert!(hidden_edges(&graph).is_empty());

        graph.add_edge(a, b, Edge::Uses);
        assert_eq!(hidden_edges(&graph).len(), 1);
        graph.remove_node(b);
        assert!(hidden_edges(&graph).is_empty());
    }

    #[test]
    fn parallel_edges_do_not_make_a_transitive_path() {
        let mut graph = Graph::default();
        let [a, b, c] = [(); 3].map(|()| graph.add_node(()));
        graph.add_edge(a, b, Edge::Uses);
        graph.add_edge(a, b, Edge::Uses);
        graph.add_edge(a, c, Edge::Uses);
        assert!(hidden_edges(&graph).is_empty());
    }

    #[test]
    fn keeps_cycles_and_other_uses_edges_in_cyclic_views() {
        let mut graph = Graph::default();
        let [a, b, c, d] = [(); 4].map(|()| graph.add_node(()));
        graph.add_edge(a, b, Edge::Uses);
        graph.add_edge(b, c, Edge::Uses);
        graph.add_edge(a, c, Edge::Uses);
        graph.add_edge(c, d, Edge::Uses);
        graph.add_edge(d, c, Edge::Uses);

        assert!(hidden_edges(&graph).is_empty());
    }
}
