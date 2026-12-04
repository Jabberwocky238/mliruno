//! RootOrdering.cpp: the optimal branching (Edmonds' algorithm) over the candidate roots of a
//! pattern, the edges weighted by the depth of the connector one root reaches another through

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use crate::ValueId;

/// An edge: its cost (the connector's depth, then a tie-breaking id) and connector
#[derive(Clone, Copy, Default)]
pub struct Entry {
    pub cost: (u32, u32),
    pub connector: Option<ValueId>,
}

/// target -> source -> edge
pub type Graph = BTreeMap<ValueId, BTreeMap<ValueId, Entry>>;

pub struct OptimalBranching {
    graph: Graph,
    root: ValueId,
    parents: BTreeMap<ValueId, Option<ValueId>>,
}

fn cycle_of(parents: &BTreeMap<ValueId, Option<ValueId>>, rep: ValueId) -> Vec<ValueId> {
    let mut cycle = Vec::new();
    let mut node = rep;
    loop {
        cycle.push(node);
        node = parents.get(&node).copied().flatten().expect("an empty value in the cycle");
        if node == rep {
            return cycle;
        }
    }
}

fn contract(graph: &mut Graph, cycle: &[ValueId], depths: &BTreeMap<ValueId, u32>, actual_source: &mut BTreeMap<ValueId, ValueId>, actual_target: &mut BTreeMap<ValueId, ValueId>) {
    let rep = cycle[0];
    let set: BTreeSet<ValueId> = cycle.iter().copied().collect();
    let mut rep_entries: BTreeMap<ValueId, Entry> = BTreeMap::new();
    for (target, edges) in graph.iter_mut() {
        if set.contains(target) {
            let depth = depths.get(target).copied().unwrap_or(0);
            for (source, e) in edges.iter() {
                if set.contains(source) {
                    continue;
                }
                let cost = (e.cost.0 - depth, e.cost.1);
                if rep_entries.get(source).is_none_or(|x| x.cost > cost) {
                    actual_target.insert(*source, *target);
                    rep_entries.entry(*source).or_default().cost = cost;
                }
            }
        } else {
            let mut best: Option<(ValueId, (u32, u32))> = None;
            edges.retain(|source, e| {
                if !set.contains(source) {
                    return true;
                }
                if best.is_none_or(|(_, c)| c > e.cost) {
                    best = Some((*source, e.cost));
                }
                false
            });
            if let Some((source, cost)) = best {
                edges.entry(rep).or_default().cost = cost;
                actual_source.insert(*target, source);
            }
        }
    }
    for n in cycle {
        graph.remove(n);
    }
    graph.insert(rep, rep_entries);
}

impl OptimalBranching {
    pub fn new(graph: Graph, root: ValueId) -> Self {
        Self { graph, root, parents: BTreeMap::new() }
    }

    /// The cost of the optimal branching rooted at the root, its parents found
    pub fn solve(&mut self) -> u32 {
        self.parents.clear();
        self.parents.insert(self.root, None);
        let mut total = 0;
        let mut depths: BTreeMap<ValueId, u32> = BTreeMap::new();
        let nodes: Vec<ValueId> = self.graph.keys().copied().collect();
        for start in nodes {
            if self.parents.contains_key(&start) {
                continue;
            }
            depths.clear();
            let mut node = start;
            loop {
                let edges = self.graph.get(&node).expect("the graph is not strongly connected");
                let mut best: Option<(ValueId, (u32, u32))> = None;
                for (source, e) in edges {
                    if best.is_none_or(|(_, c)| c > e.cost) {
                        best = Some((*source, e.cost));
                    }
                }
                let (source, cost) = best.expect("the graph is not strongly connected");
                self.parents.insert(node, Some(source));
                depths.insert(node, cost.0);
                node = source;
                total += cost.0;
                if self.parents.contains_key(&node) {
                    break;
                }
            }
            if depths.contains_key(&node) {
                let mut cycle = cycle_of(&self.parents, node);
                let (mut actual_source, mut actual_target) = (BTreeMap::new(), BTreeMap::new());
                contract(&mut self.graph, &cycle, &depths, &mut actual_source, &mut actual_target);
                total = self.solve();
                for (k, p) in self.parents.iter_mut() {
                    if *p == Some(node) {
                        *p = actual_source.get(k).copied();
                    }
                }
                let parent = self.parents.get(&node).copied().flatten();
                let entry = parent.and_then(|p| actual_target.get(&p).copied());
                cycle.push(node);
                for i in 0..cycle.len() - 1 {
                    total += depths.get(&cycle[i]).copied().unwrap_or(0);
                    let p = if Some(cycle[i]) == entry { parent } else { Some(cycle[i + 1]) };
                    self.parents.insert(cycle[i], p);
                }
                break;
            }
        }
        total
    }

    /// The edges (node, parent) of the branching in pre-order (breadth first from the root)
    pub fn pre_order(&self, nodes: &[ValueId]) -> Vec<(ValueId, Option<ValueId>)> {
        let mut children: BTreeMap<ValueId, Vec<ValueId>> = BTreeMap::new();
        for n in nodes {
            if *n != self.root {
                let p = self.parents.get(n).copied().flatten().expect("invalid parent");
                children.entry(p).or_default().push(*n);
            }
        }
        let mut result = vec![(self.root, None)];
        let mut i = 0;
        while i < result.len() {
            let node = result[i].0;
            for c in children.get(&node).cloned().unwrap_or_default() {
                result.push((c, Some(node)));
            }
            i += 1;
        }
        result
    }
}
