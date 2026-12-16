//! ⭐ Dominator trees over any directed graph whose nodes are numbered `0..n`.
//!
//! A node `a` dominates `b` when every path from the entry to `b` passes through `a`. The graph is
//! the caller's: anything that can say how many nodes it has and list a node's successors
//! ([`Graph`]); a slice of successor lists already is one. What the nodes stand for (basic blocks,
//! states, …) is none of this module's business.
//!
//! [`DomTree::new`] computes the immediate dominators with the Cooper–Harvey–Kennedy iteration over
//! reverse postorder, then numbers the tree once (preorder / postorder), so that afterwards:
//!
//! * [`DomTree::dominates`] is O(1): two comparisons of those numbers;
//! * [`DomTree::nearest_common`] walks up by depth, O(depth);
//! * [`DomTree::children`] is a slice (no allocation per query).
//!
//! Nodes not reachable from the entry have no dominator, dominate nothing and are dominated by
//! nothing ([`DomTree::reachable`] tells them apart).
//!
//! ```
//! use moremath::DomTree;
//!
//! // 0 → 1, 0 → 2, 1 → 3, 2 → 3; node 4 is unreachable
//! let succs = vec![vec![1, 2], vec![3], vec![3], vec![], vec![3]];
//! let t = DomTree::new(&succs[..], 0);
//! assert_eq!(t.idom(3), Some(0));
//! assert!(t.dominates(0, 3) && !t.dominates(1, 3));
//! assert_eq!(t.nearest_common(1, 2), Some(0));
//! assert!(!t.reachable(4));
//! ```

use alloc::vec;
use alloc::vec::Vec;

/// A directed graph with nodes `0..len()`.
pub trait Graph {
    /// How many nodes.
    fn len(&self) -> usize;

    /// Whether there are no nodes.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The successors of `n`, in the graph's own order (repeats allowed).
    fn successors(&self, n: usize) -> impl Iterator<Item = usize> + '_;
}

/// A slice of successor lists: entry `n` lists the successors of node `n`.
impl<S: AsRef<[usize]>> Graph for [S] {
    fn len(&self) -> usize {
        <[S]>::len(self)
    }

    fn successors(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        self[n].as_ref().iter().copied()
    }
}

/// Marks a node with no dominator: the entry, or a node the entry cannot reach.
const NONE: usize = usize::MAX;

/// The dominator tree of a [`Graph`] from one entry node.
#[derive(Clone, Debug)]
pub struct DomTree {
    entry: usize,
    /// Immediate dominator of each node; the entry points to itself, an unreachable node is [`NONE`].
    idom: Vec<usize>,
    /// Reachable nodes in reverse postorder of the graph (the entry first).
    rpo: Vec<usize>,
    /// Preorder / postorder numbers in the tree ([`NONE`] when unreachable).
    pre: Vec<usize>,
    post: Vec<usize>,
    /// Depth in the tree (the entry is 0).
    depth: Vec<usize>,
    /// Children of node `n` are `kids[start[n]..start[n + 1]]`, in node order.
    start: Vec<usize>,
    kids: Vec<usize>,
}

impl DomTree {
    /// The dominator tree of `g` from `entry`.
    ///
    /// # Panics
    /// `entry` is not a node of `g`, or a successor is out of range.
    pub fn new<G: Graph + ?Sized>(g: &G, entry: usize) -> Self {
        let n = g.len();
        assert!(entry < n, "entry {entry} is not a node (the graph has {n})");
        let succs: Vec<Vec<usize>> = (0..n).map(|v| g.successors(v).collect()).collect();
        let rpo = reverse_postorder(&succs, entry);
        let mut order = vec![NONE; n];
        for (i, &v) in rpo.iter().enumerate() {
            order[v] = i;
        }
        let preds = predecessors(&succs);
        let mut idom = vec![NONE; n];
        idom[entry] = entry;
        let intersect = |idom: &[usize], mut a: usize, mut b: usize| {
            while a != b {
                while order[a] > order[b] {
                    a = idom[a];
                }
                while order[b] > order[a] {
                    b = idom[b];
                }
            }
            a
        };
        let mut changed = true;
        while changed {
            changed = false;
            for &v in rpo.iter().skip(1) {
                let mut new = NONE;
                for &p in &preds[v] {
                    if idom[p] != NONE {
                        new = if new == NONE {
                            p
                        } else {
                            intersect(&idom, p, new)
                        };
                    }
                }
                if new != idom[v] {
                    idom[v] = new;
                    changed = true;
                }
            }
        }
        let mut start = vec![0usize; n + 1];
        for (v, &d) in idom.iter().enumerate() {
            if d != NONE && v != entry {
                start[d + 1] += 1;
            }
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut kids = vec![0usize; start[n]];
        let mut fill = start.clone();
        for (v, &d) in idom.iter().enumerate() {
            if d != NONE && v != entry {
                kids[fill[d]] = v;
                fill[d] += 1;
            }
        }
        let (mut pre, mut post, mut depth) = (vec![NONE; n], vec![NONE; n], vec![0usize; n]);
        let (mut clock_pre, mut clock_post) = (0usize, 0usize);
        let mut stack = vec![(entry, 0usize)];
        pre[entry] = clock_pre;
        clock_pre += 1;
        while let Some(&mut (v, ref mut i)) = stack.last_mut() {
            if let Some(&c) = kids[start[v]..start[v + 1]].get(*i) {
                *i += 1;
                pre[c] = clock_pre;
                clock_pre += 1;
                depth[c] = depth[v] + 1;
                stack.push((c, 0));
            } else {
                post[v] = clock_post;
                clock_post += 1;
                stack.pop();
            }
        }
        Self {
            entry,
            idom,
            rpo,
            pre,
            post,
            depth,
            start,
            kids,
        }
    }

    /// How many nodes the graph has (reachable or not).
    pub fn len(&self) -> usize {
        self.idom.len()
    }

    /// Whether the graph has no nodes (never true: there is always the entry).
    pub fn is_empty(&self) -> bool {
        self.idom.is_empty()
    }

    /// The entry node.
    pub fn entry(&self) -> usize {
        self.entry
    }

    /// The entry reaches `n`.
    pub fn reachable(&self, n: usize) -> bool {
        self.idom[n] != NONE
    }

    /// The immediate dominator of `n`; `None` for the entry and for unreachable nodes.
    pub fn idom(&self, n: usize) -> Option<usize> {
        let d = self.idom[n];
        (d != NONE && n != self.entry).then_some(d)
    }

    /// `a` dominates `b` (every node dominates itself; nothing involving an unreachable node).
    pub fn dominates(&self, a: usize, b: usize) -> bool {
        self.reachable(a)
            && self.reachable(b)
            && self.pre[a] <= self.pre[b]
            && self.post[b] <= self.post[a]
    }

    /// `a` dominates `b` and `a != b`.
    pub fn strictly_dominates(&self, a: usize, b: usize) -> bool {
        a != b && self.dominates(a, b)
    }

    /// The nearest node dominating both `a` and `b`; `None` when either is unreachable.
    pub fn nearest_common(&self, mut a: usize, mut b: usize) -> Option<usize> {
        if !self.reachable(a) || !self.reachable(b) {
            return None;
        }
        while self.depth[a] > self.depth[b] {
            a = self.idom[a];
        }
        while self.depth[b] > self.depth[a] {
            b = self.idom[b];
        }
        while a != b {
            a = self.idom[a];
            b = self.idom[b];
        }
        Some(a)
    }

    /// Depth of `n` in the tree (the entry is 0); `None` when unreachable.
    pub fn depth(&self, n: usize) -> Option<usize> {
        self.reachable(n).then(|| self.depth[n])
    }

    /// The preorder number of `n` in the tree (children visited in node order; the entry is 0):
    /// sorting by it puts every node after its dominators. `None` when unreachable.
    pub fn preorder(&self, n: usize) -> Option<usize> {
        self.reachable(n).then(|| self.pre[n])
    }

    /// The nodes `n` immediately dominates, in node order.
    pub fn children(&self, n: usize) -> &[usize] {
        &self.kids[self.start[n]..self.start[n + 1]]
    }

    /// The reachable nodes in reverse postorder of the graph (the entry first; a node's
    /// dominators always come before it).
    pub fn reverse_postorder(&self) -> &[usize] {
        &self.rpo
    }

    /// The dominance frontier of every node (reachable predecessors only), each in the order the
    /// nodes are met: by node, then by predecessor in successor-list order.
    pub fn frontiers<G: Graph + ?Sized>(&self, g: &G) -> Vec<Vec<usize>> {
        let n = self.len();
        let succs: Vec<Vec<usize>> = (0..n).map(|v| g.successors(v).collect()).collect();
        let preds = predecessors(&succs);
        let mut df: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (b, ps) in preds.iter().enumerate() {
            if !self.reachable(b) {
                continue;
            }
            let ib = self.idom[b];
            let ps: Vec<usize> = ps.iter().copied().filter(|&p| self.reachable(p)).collect();
            if ps.len() < 2 {
                continue;
            }
            for p in ps {
                let mut r = p;
                while r != ib {
                    if !df[r].contains(&b) {
                        df[r].push(b);
                    }
                    if r == self.entry {
                        break;
                    }
                    r = self.idom[r];
                }
            }
        }
        df
    }
}

/// Predecessor lists: for each node, the nodes listing it as a successor, in node order.
fn predecessors(succs: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); succs.len()];
    for (v, ss) in succs.iter().enumerate() {
        for &s in ss {
            preds[s].push(v);
        }
    }
    preds
}

/// Reverse postorder of the nodes reachable from `entry` (depth first, successors in order).
fn reverse_postorder(succs: &[Vec<usize>], entry: usize) -> Vec<usize> {
    let n = succs.len();
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut stack: Vec<(usize, usize)> = vec![(entry, 0)];
    seen[entry] = true;
    while let Some((v, i)) = stack.pop() {
        if let Some(&s) = succs[v].get(i) {
            stack.push((v, i + 1));
            if !seen[s] {
                seen[s] = true;
                stack.push((s, 0));
            }
        } else {
            order.push(v);
        }
    }
    order.reverse();
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Diamond with an unreachable node pointing into it
    #[test]
    fn diamond() {
        let g = [vec![1, 2], vec![3], vec![3], vec![], vec![3]];
        let t = DomTree::new(&g[..], 0);
        assert_eq!(
            (0..5).map(|n| t.idom(n)).collect::<Vec<_>>(),
            vec![None, Some(0), Some(0), Some(0), None]
        );
        assert!(
            t.dominates(0, 3) && !t.dominates(1, 3) && !t.dominates(4, 3) && !t.dominates(0, 4)
        );
        assert_eq!(t.children(0), &[1, 2, 3]);
        assert_eq!(t.nearest_common(1, 2), Some(0));
        assert_eq!(t.nearest_common(1, 4), None);
        assert_eq!(
            t.frontiers(&g[..]),
            vec![vec![], vec![3], vec![3], vec![], vec![]]
        );
    }

    /// Loop 1 → 2 → 1 with exit 2 → 3
    #[test]
    fn looping() {
        let g = [vec![1], vec![2], vec![1, 3], vec![]];
        let t = DomTree::new(&g[..], 0);
        assert_eq!(
            (0..4).map(|n| t.idom(n)).collect::<Vec<_>>(),
            vec![None, Some(0), Some(1), Some(2)]
        );
        assert!(t.strictly_dominates(1, 3) && !t.strictly_dominates(3, 3) && t.dominates(3, 3));
        assert_eq!(t.depth(3), Some(3));
        assert_eq!(t.reverse_postorder(), &[0, 1, 2, 3]);
        assert_eq!(t.frontiers(&g[..])[2], vec![1]);
    }

    /// An entry other than 0, and a self loop on it
    #[test]
    fn other_entry() {
        let g = [vec![], vec![1, 0, 2], vec![0]];
        let t = DomTree::new(&g[..], 1);
        assert_eq!(t.idom(1), None);
        assert_eq!(t.idom(0), Some(1));
        assert_eq!(t.idom(2), Some(1));
        assert_eq!(t.nearest_common(0, 2), Some(1));
    }
}
