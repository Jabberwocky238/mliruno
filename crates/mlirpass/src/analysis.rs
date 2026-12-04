//! Analyses: memory effect queries and dominance (upstream `mlir/Analysis`,
//! `SideEffectInterfaces`, `Dominance`)

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{BlockId, Def, Effect, EffectKind, Effects, OpId, RegionId, Registry, ValueId, SSA};

/// Whether `op` has no memory effect of its own, as its declaration says (`effects(..)` empty, or
/// recursive effects and nothing inside with one). An op whose effects are `Custom` or `Unknown`
/// is taken to have some.
pub fn has_no_effect<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    let traits = &ssa.spec(op).traits;
    let own = match traits.effects {
        Effects::Known(e) => e.is_empty(),
        Effects::Unknown | Effects::Custom => traits.set.has_recursive_memory_effects,
    };
    if !own {
        return false;
    }
    if !traits.set.has_recursive_memory_effects {
        return ssa.regions(op).is_empty();
    }
    ssa.preorder(op).skip(1).all(|o| {
        let t = &ssa.spec(o).traits;
        t.set.has_recursive_memory_effects || matches!(t.effects, Effects::Known(e) if e.is_empty())
    })
}

/// The memory effects of `op`, as declared, with those of the ops inside when its effects are
/// recursive (upstream `getEffectsRecursively`); `None` when they are not known
pub fn effects<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<Vec<Effect>> {
    let mut out = Vec::new();
    let mut stack = alloc::vec![op];
    while let Some(o) = stack.pop() {
        let t = &ssa.spec(o).traits;
        match t.effects {
            Effects::Known(e) => out.extend_from_slice(e),
            Effects::Unknown | Effects::Custom if t.set.has_recursive_memory_effects => {}
            Effects::Unknown | Effects::Custom => return None,
        }
        // what is inside an op whose effects are not recursive is its own business
        if t.set.has_recursive_memory_effects {
            for &r in ssa.regions(o) {
                for &b in ssa.blocks(r) {
                    stack.extend(ssa.block_ops(b));
                }
            }
        }
    }
    Some(out)
}

/// Whether every effect of `op` (recursively) is of kind `kind`; an op of unknown effects has
/// others
pub fn has_only_effect<O: Registry>(ssa: &SSA<'_, O>, op: OpId, kind: EffectKind) -> bool {
    effects(ssa, op).is_some_and(|e| e.iter().all(|x| x.kind == kind))
}

/// Whether two effects can touch the same thing: the same resource (an effect on a value of
/// unknown place may alias any of its resource)
pub fn may_conflict(a: &Effect, b: &Effect) -> bool {
    a.resource == b.resource
}

/// Whether the values in `region` follow SSA dominance: not a graph region (upstream
/// `RegionKindInterface`: an op with `HasOnlyGraphRegion` has graph regions)
pub fn has_ssa_dominance<O: Registry>(ssa: &SSA<'_, O>, region: RegionId) -> bool {
    ssa.region_parent(region).is_none_or(|p| !ssa.spec(p).traits.set.has_only_graph_region)
}

/// Whether `op` can go with nothing changing: no result used, not a terminator, no memory effect
/// (upstream `isOpTriviallyDead`)
pub fn is_trivially_dead<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    if ssa.parent_block(op).is_none() || ssa.spec(op).traits.set.is_terminator {
        return false;
    }
    if ssa.results(op).iter().any(|v| ssa.has_uses(*v)) {
        return false;
    }
    has_no_effect(ssa, op)
}

/// Which blocks dominate which, region by region (upstream `DominanceInfo`). Built once for the
/// IR as it is; a change to the blocks of a region makes it stale.
#[derive(Debug, Clone, Default)]
pub struct Dominance {
    /// Each region's blocks, by their place in reverse postorder from the entry block, with the
    /// immediate dominator's place (the entry is its own; a block not reached has none)
    regions: BTreeMap<RegionId, RegionDom>,
}

#[derive(Debug, Clone, Default)]
struct RegionDom {
    order: BTreeMap<BlockId, usize>,
    idom: Vec<usize>,
}

impl RegionDom {
    fn of<O: Registry>(ssa: &SSA<'_, O>, r: RegionId) -> Self {
        let blocks = ssa.blocks(r);
        let Some(&entry) = blocks.first() else { return Self::default() };
        // reverse postorder over the successors of each block's terminator
        let mut post = Vec::new();
        let mut seen = alloc::collections::BTreeSet::new();
        let mut stack: Vec<(BlockId, usize)> = alloc::vec![(entry, 0)];
        seen.insert(entry);
        while let Some((b, i)) = stack.pop() {
            let succs: &[BlockId] = ssa.last_op(b).map_or(&[], |t| ssa.successors(t));
            if i < succs.len() {
                stack.push((b, i + 1));
                let s = succs[i];
                if seen.insert(s) {
                    stack.push((s, 0));
                }
            } else {
                post.push(b);
            }
        }
        post.reverse();
        let order: BTreeMap<BlockId, usize> = post.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        let preds: Vec<Vec<usize>> = post.iter().map(|b| ssa.preds(*b).iter().filter_map(|u| ssa.parent_block(u.op)).filter_map(|p| order.get(&p).copied()).collect()).collect();
        // Cooper, Harvey, Kennedy: "A Simple, Fast Dominance Algorithm"
        const NONE: usize = usize::MAX;
        let mut idom = alloc::vec![NONE; post.len()];
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for b in 1..post.len() {
                let mut new = NONE;
                for &p in &preds[b] {
                    if idom[p] == NONE {
                        continue;
                    }
                    new = if new == NONE { p } else { Self::meet(&idom, p, new) };
                }
                if new != idom[b] {
                    idom[b] = new;
                    changed = true;
                }
            }
        }
        Self { order, idom }
    }

    fn meet(idom: &[usize], mut a: usize, mut b: usize) -> usize {
        while a != b {
            while a > b {
                a = idom[a];
            }
            while b > a {
                b = idom[b];
            }
        }
        a
    }

    /// Whether `a` dominates `b` (both of this region; a block not reached dominates nothing and
    /// is dominated by everything, as upstream)
    fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let (Some(&ia), Some(&ib)) = (self.order.get(&a), self.order.get(&b)) else {
            return !self.order.contains_key(&b);
        };
        let mut x = ib;
        loop {
            if x == ia {
                return true;
            }
            if x == 0 || self.idom[x] == usize::MAX {
                return false;
            }
            x = self.idom[x];
        }
    }
}

impl Dominance {
    /// The dominance of every region inside `root`
    pub fn new<O: Registry>(ssa: &SSA<'_, O>, root: OpId) -> Self {
        let mut regions = BTreeMap::new();
        for op in ssa.preorder(root) {
            for &r in ssa.regions(op) {
                regions.insert(r, RegionDom::of(ssa, r));
            }
        }
        Self { regions }
    }

    /// The blocks of `region` that block `b` immediately dominates, in the region's reverse
    /// postorder (the children of `b` in the dominator tree)
    pub fn children(&self, region: RegionId, b: BlockId) -> Vec<BlockId> {
        let Some(d) = self.regions.get(&region) else { return Vec::new() };
        let Some(&ib) = d.order.get(&b) else { return Vec::new() };
        let mut out: Vec<(usize, BlockId)> = d.order.iter().filter(|(_, i)| **i != ib && d.idom[**i] == ib).map(|(blk, i)| (*i, *blk)).collect();
        out.sort_unstable();
        out.into_iter().map(|(_, blk)| blk).collect()
    }

    /// Whether block `a` dominates block `b`: `b`'s region, or a region around it, is `a`'s,
    /// and there `a` dominates the block holding `b`
    pub fn dominates_block<O: Registry>(&self, ssa: &SSA<'_, O>, a: BlockId, b: BlockId) -> bool {
        let Some(ra) = ssa.block_parent(a) else { return false };
        let mut b = b;
        loop {
            let Some(rb) = ssa.block_parent(b) else { return false };
            if rb == ra {
                return self.regions.get(&ra).is_none_or(|d| d.dominates(a, b));
            }
            let Some(owner) = ssa.region_parent(rb) else { return false };
            let Some(up) = ssa.parent_block(owner) else { return false };
            b = up;
        }
    }

    /// Whether op `a` comes before op `b` on every path to it, `b` not being `a` nor inside it
    /// (upstream `properlyDominates`)
    pub fn properly_dominates<O: Registry>(&self, ssa: &SSA<'_, O>, a: OpId, b: OpId) -> bool {
        let Some(ba) = ssa.parent_block(a) else { return false };
        // `b`, or the op around it that is in `a`'s region
        let mut b = b;
        loop {
            if b == a {
                return false;
            }
            let Some(bb) = ssa.parent_block(b) else { return false };
            if ssa.block_parent(bb) == ssa.block_parent(ba) {
                return if bb == ba { ssa.is_before(a, b) } else { self.dominates_block(ssa, ba, bb) };
            }
            match ssa.block_parent_op(bb) {
                Some(up) => b = up,
                None => return false,
            }
        }
    }

    /// Whether value `v` is available at op `user`: it is defined before it on every path
    pub fn dominates_use<O: Registry>(&self, ssa: &SSA<'_, O>, v: ValueId, user: OpId) -> bool {
        match ssa.def(v) {
            Def::Result(d, _) => self.properly_dominates(ssa, d, user),
            Def::Arg(b, _) => ssa.parent_block(user).is_some_and(|ub| self.dominates_block(ssa, b, ub)),
            // a placeholder a reader has not defined yet: defined nowhere, so before nothing
            Def::Forward => false,
        }
    }
}
