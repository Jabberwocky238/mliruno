//! A function's natural loops (LLVM's `LoopInfo`): a header, the blocks that reach a back edge
//! to it without passing it, the loop around it; and what LLVM's `LoopSimplify` form asks of
//! one (a preheader, one latch, exits only the loop leads to).

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use crate::ir::{BlockId, Function};

pub struct Loop {
    pub header: BlockId,
    /// Its blocks (those of the loops in it too), in reverse post-order.
    pub blocks: Vec<BlockId>,
    set: BTreeSet<BlockId>,
    /// The loop it is in (an index of [`Loops::all`]).
    pub parent: Option<usize>,
    /// The blocks with a back edge to the header.
    pub latches: Vec<BlockId>,
}

impl Loop {
    pub fn contains(&self, b: BlockId) -> bool {
        self.set.contains(&b)
    }
}

pub struct Loops {
    /// Inner loops before the loops they are in.
    pub all: Vec<Loop>,
    /// The innermost loop of each block.
    of: Vec<Option<usize>>,
}

impl Loops {
    pub fn of(f: &Function, dt: &DomTree) -> Loops {
        let mut all: Vec<Loop> = Vec::new();
        // headers in post-order: an inner loop's header comes after its outer's in RPO, so in
        // reverse RPO inner loops are found first
        for &h in dt.rpo().iter().rev() {
            let latches: Vec<BlockId> = dt.preds(h).iter().copied().filter(|&p| dt.is_reachable(p) && dt.dominates(h, p)).collect();
            if latches.is_empty() {
                continue;
            }
            let mut set = BTreeSet::new();
            set.insert(h);
            let mut work: Vec<BlockId> = latches.clone();
            while let Some(b) = work.pop() {
                if set.insert(b) {
                    work.extend(dt.preds(b).iter().copied().filter(|&p| dt.is_reachable(p)));
                }
            }
            let blocks = dt.rpo().iter().copied().filter(|b| set.contains(b)).collect();
            let mut unique = Vec::new();
            for l in latches {
                if !unique.contains(&l) {
                    unique.push(l);
                }
            }
            all.push(Loop { header: h, blocks, set, parent: None, latches: unique });
        }
        // the parent: the smallest other loop holding the header
        for k in 0..all.len() {
            let h = all[k].header;
            let parent = (0..all.len()).filter(|&j| j != k && all[j].contains(h) && all[j].set.len() > all[k].set.len()).min_by_key(|&j| all[j].set.len());
            all[k].parent = parent;
        }
        let mut of = vec![None; f.blocks.len()];
        // inner loops first, so the first loop to claim a block is its innermost
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|&k| all[k].set.len());
        for &k in &order {
            for &b in &all[k].blocks {
                if of[b.0 as usize].is_none() {
                    of[b.0 as usize] = Some(k);
                }
            }
        }
        // inner before outer
        let mut sorted: Vec<usize> = (0..all.len()).collect();
        sorted.sort_by_key(|&k| (all[k].set.len(), dt.rpo().iter().position(|&b| b == all[k].header)));
        let remap: Vec<usize> = {
            let mut r = vec![0; all.len()];
            for (new, &old) in sorted.iter().enumerate() {
                r[old] = new;
            }
            r
        };
        let mut slots: Vec<Option<Loop>> = all.into_iter().map(Some).collect();
        let mut all: Vec<Loop> = sorted.iter().map(|&k| slots[k].take().expect("each loop once")).collect();
        for l in &mut all {
            l.parent = l.parent.map(|p| remap[p]);
        }
        let of = of.into_iter().map(|o| o.map(|k| remap[k])).collect();
        Loops { all, of }
    }

    /// The innermost loop `b` is in.
    pub fn loop_of(&self, b: BlockId) -> Option<usize> {
        self.of[b.0 as usize]
    }

    /// The loop's preheader: its header's one predecessor from outside, jumping only there.
    pub fn preheader(&self, f: &Function, dt: &DomTree, k: usize) -> Option<BlockId> {
        let l = &self.all[k];
        let outside: Vec<BlockId> = dt.preds(l.header).iter().copied().filter(|&p| !l.contains(p)).collect();
        match outside[..] {
            [p] if f.successors(p) == [l.header] => Some(p),
            _ => None,
        }
    }

    /// The blocks outside the loop its blocks branch to, each once, in the loop's block order.
    pub fn exits(&self, f: &Function, k: usize) -> Vec<BlockId> {
        let l = &self.all[k];
        let mut out = Vec::new();
        for &b in &l.blocks {
            for s in f.successors(b) {
                if !l.contains(s) && !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        out
    }

    /// Whether the loop is in LLVM's `LoopSimplify` form: a preheader, one latch, and exits
    /// only the loop leads to.
    pub fn simple(&self, f: &Function, dt: &DomTree, k: usize) -> bool {
        let l = &self.all[k];
        self.preheader(f, dt, k).is_some() && l.latches.len() == 1 && self.exits(f, k).iter().all(|&x| dt.preds(x).iter().all(|&p| l.contains(p)))
    }
}
