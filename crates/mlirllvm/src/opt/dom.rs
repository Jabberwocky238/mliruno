//! The dominator tree of a function's blocks (LLVM's `DominatorTree`), its dominance frontiers
//! and their iteration (LLVM's `IDFCalculator`): what places a promoted variable's `phi`s.
//!
//! A block is numbered by its `BlockId` (the order blocks were made in, as LLVM's
//! `BasicBlock::getNumber`); blocks the entry does not reach are in no tree.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use crate::ir::{BlockId, Function};

/// The dominator tree of a function.
pub struct DomTree {
    /// Each block's immediate dominator (the entry's is itself); `None` for a block the entry
    /// does not reach.
    idom: Vec<Option<BlockId>>,
    /// The reachable blocks in reverse post-order.
    rpo: Vec<BlockId>,
    /// Each block's place in `rpo`.
    order: Vec<Option<u32>>,
    /// Each block's predecessors (once per edge), by `BlockId`.
    preds: Vec<Vec<BlockId>>,
    /// Each reachable block's interval in a depth-first walk of the tree: it dominates the
    /// blocks whose intervals lie in its own.
    dfs: Vec<(u32, u32)>,
}

impl DomTree {
    pub fn of(f: &Function) -> DomTree {
        let n = f.blocks.len();
        let preds = f.predecessors();
        let mut rpo = Vec::new();
        if let Some(entry) = f.entry() {
            // post-order by an explicit stack: a block, and the successors it has left to visit
            let mut seen = vec![false; n];
            let mut stack: Vec<(BlockId, Vec<BlockId>)> = vec![(entry, f.successors(entry))];
            seen[entry.0 as usize] = true;
            while let Some((b, succs)) = stack.last_mut() {
                let b = *b;
                if succs.is_empty() {
                    rpo.push(b);
                    stack.pop();
                    continue;
                }
                let s = succs.remove(0);
                if !seen[s.0 as usize] {
                    seen[s.0 as usize] = true;
                    let next = f.successors(s);
                    stack.push((s, next));
                }
            }
            rpo.reverse();
        }
        let mut order = vec![None; n];
        for (k, b) in rpo.iter().enumerate() {
            order[b.0 as usize] = Some(k as u32);
        }
        // Cooper, Harvey and Kennedy, "A Simple, Fast Dominance Algorithm"
        let mut idom: Vec<Option<BlockId>> = vec![None; n];
        if let Some(&entry) = rpo.first() {
            idom[entry.0 as usize] = Some(entry);
            let mut changed = true;
            while changed {
                changed = false;
                for &b in &rpo[1..] {
                    let mut new: Option<BlockId> = None;
                    for &p in &preds[b.0 as usize] {
                        if idom[p.0 as usize].is_none() {
                            continue;
                        }
                        new = Some(match new {
                            None => p,
                            Some(q) => intersect(&idom, &order, p, q),
                        });
                    }
                    if new.is_some() && idom[b.0 as usize] != new {
                        idom[b.0 as usize] = new;
                        changed = true;
                    }
                }
            }
        }
        // a block's children in reverse post-order, then a depth-first numbering of the tree
        let mut children: Vec<Vec<BlockId>> = vec![Vec::new(); n];
        for &b in rpo.iter().skip(1) {
            if let Some(d) = idom[b.0 as usize] {
                children[d.0 as usize].push(b);
            }
        }
        let mut dfs = vec![(0, 0); n];
        if let Some(&entry) = rpo.first() {
            let mut clock = 0;
            let mut stack = vec![(entry, 0usize)];
            dfs[entry.0 as usize].0 = clock;
            while let Some((b, k)) = stack.last_mut() {
                let b = *b;
                if let Some(&c) = children[b.0 as usize].get(*k) {
                    *k += 1;
                    clock += 1;
                    dfs[c.0 as usize].0 = clock;
                    stack.push((c, 0));
                } else {
                    clock += 1;
                    dfs[b.0 as usize].1 = clock;
                    stack.pop();
                }
            }
        }
        DomTree { idom, rpo, order, preds, dfs }
    }

    pub fn is_reachable(&self, b: BlockId) -> bool {
        self.order[b.0 as usize].is_some()
    }

    /// The immediate dominator of `b`: `None` for the entry and an unreachable block.
    pub fn idom(&self, b: BlockId) -> Option<BlockId> {
        self.idom[b.0 as usize].filter(|&d| d != b)
    }

    /// Whether `a` dominates `b` (a block dominates itself; an unreachable `b` is dominated by
    /// every block, as LLVM has it).
    pub fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        if !self.is_reachable(b) {
            return true;
        }
        if !self.is_reachable(a) {
            return false;
        }
        let (x, y) = (self.dfs[a.0 as usize], self.dfs[b.0 as usize]);
        x.0 <= y.0 && y.1 <= x.1
    }

    /// The reachable blocks in reverse post-order.
    pub fn rpo(&self) -> &[BlockId] {
        &self.rpo
    }

    /// Each block's predecessors, once per edge.
    pub fn preds(&self, b: BlockId) -> &[BlockId] {
        &self.preds[b.0 as usize]
    }

    /// The dominance frontier of every block.
    fn frontiers(&self) -> Vec<BTreeSet<BlockId>> {
        let mut df = vec![BTreeSet::new(); self.idom.len()];
        for &b in &self.rpo {
            let preds: Vec<BlockId> = self.preds(b).iter().copied().filter(|&p| self.is_reachable(p)).collect();
            if preds.len() < 2 {
                continue;
            }
            let Some(d) = self.idom(b) else { continue };
            for p in preds {
                let mut runner = p;
                while runner != d {
                    df[runner.0 as usize].insert(b);
                    match self.idom(runner) {
                        Some(next) => runner = next,
                        None => break,
                    }
                }
            }
        }
        df
    }

    /// The iterated dominance frontier of `defs`, only blocks in `live_in` (LLVM's
    /// `IDFCalculator` with live-in blocks): where a variable defined in `defs` needs a `phi`.
    /// In no order.
    pub fn idf(&self, defs: &BTreeSet<BlockId>, live_in: &BTreeSet<BlockId>) -> Vec<BlockId> {
        let df = self.frontiers();
        let mut out = Vec::new();
        let mut added = BTreeSet::new();
        let mut work: Vec<BlockId> = defs.iter().copied().collect();
        while let Some(x) = work.pop() {
            for &y in &df[x.0 as usize] {
                if !live_in.contains(&y) || !added.insert(y) {
                    continue;
                }
                out.push(y);
                if !defs.contains(&y) {
                    work.push(y);
                }
            }
        }
        out
    }
}

fn intersect(idom: &[Option<BlockId>], order: &[Option<u32>], a: BlockId, b: BlockId) -> BlockId {
    let at = |x: BlockId| order[x.0 as usize].unwrap_or(u32::MAX);
    let (mut a, mut b) = (a, b);
    while a != b {
        while at(a) > at(b) {
            a = idom[a.0 as usize].unwrap_or(a);
        }
        while at(b) > at(a) {
            b = idom[b.0 as usize].unwrap_or(b);
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::DomTree;
    use crate::ir::{BlockId, parse};

    #[test]
    fn a_diamond_and_a_loop() {
        let m = parse(
            "define void @f(i1 %c) {\nentry:\n  br i1 %c, label %a, label %b\na:\n  br label %join\nb:\n  br label %join\njoin:\n  br label %loop\nloop:\n  br i1 %c, label %loop, label %exit\nexit:\n  ret void\ndead:\n  br label %join\n}\n",
        )
        .unwrap();
        let f = &m.functions[0];
        let dt = DomTree::of(f);
        let (entry, a, b, join, lp, exit, dead) = (BlockId(0), BlockId(1), BlockId(2), BlockId(3), BlockId(4), BlockId(5), BlockId(6));
        assert_eq!(dt.idom(a), Some(entry));
        assert_eq!(dt.idom(join), Some(entry));
        assert_eq!(dt.idom(exit), Some(lp));
        assert!(dt.dominates(join, exit) && !dt.dominates(a, join));
        assert!(!dt.is_reachable(dead) && dt.idom(dead).is_none());
        let defs = [a].into_iter().collect();
        let live = [join, lp, exit].into_iter().collect();
        assert_eq!(dt.idf(&defs, &live), [join]);
        let defs = [lp].into_iter().collect();
        assert_eq!(dt.idf(&defs, &live), [lp]);
        let _ = b;
    }
}
