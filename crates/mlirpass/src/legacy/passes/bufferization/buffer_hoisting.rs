use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlirformat::interfaces::allocation_op_interface::AllocationOpInterface;
use mlirformat::interfaces::types::{HoistingKind, Resource};
use mlirformat::{EffectKind, Error, Trait};

use super::promote_buffers::ViewFlow;
use crate::{pass, Body, BodyCx, BlockId, Def, DomTree, OpId, RegionId, Run, ValueId};

/// `buffer-hoisting` (BufferOptimizations.cpp): moves each allocation that may move up to a
/// dominator (`HoistingKind::Block`) to the block dominating its aliases' uses, out of nested
/// regions but never out of a loop
#[pass("buffer-hoisting", on = "func.func")]
pub struct BufferHoisting;

/// `buffer-loop-hoisting`: moves each allocation that may leave a loop (`HoistingKind::Loop`)
/// out of the sequential loops none of its aliases leave
#[pass("buffer-loop-hoisting", on = "func.func")]
pub struct BufferLoopHoisting;

impl Run for BufferHoisting {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        Hoisting::new(body, op).hoist(body, Kind::Block);
        Ok(())
    }
}

impl Run for BufferLoopHoisting {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        Hoisting::new(body, op).hoist(body, Kind::Loop);
        Ok(())
    }
}

/// Which pass: `BufferAllocationHoistingState` or `BufferAllocationLoopHoistingState`
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Block,
    Loop,
}

/// Dominance between blocks of any regions (`DominanceInfo`): a block dominates the blocks of the
/// regions nested in the ops of the blocks it dominates
#[derive(Default)]
struct Doms {
    trees: BTreeMap<RegionId, DomTree>,
}

impl Doms {
    fn tree(&mut self, b: &Body<'_>, r: RegionId) -> &DomTree {
        self.trees.entry(r).or_insert_with(|| b.dom_tree(r))
    }

    /// `blk`, or the block of region `r` an op holding it is in
    fn ancestor_in(b: &Body<'_>, mut blk: BlockId, r: RegionId) -> Option<BlockId> {
        loop {
            let reg = b[blk].parent?;
            if reg == r {
                return Some(blk);
            }
            blk = b[b[reg].parent].parent?;
        }
    }

    fn dominates(&mut self, b: &Body<'_>, a: BlockId, x: BlockId) -> bool {
        let Some(r) = b[a].parent else { return false };
        match Self::ancestor_in(b, x, r) {
            Some(y) => self.tree(b, r).dominates(a, y),
            None => false,
        }
    }

    fn properly_dominates(&mut self, b: &Body<'_>, a: BlockId, x: BlockId) -> bool {
        a != x && self.dominates(b, a, x)
    }

    fn reachable(&mut self, b: &Body<'_>, blk: BlockId) -> bool {
        let Some(r) = b[blk].parent else { return false };
        self.tree(b, r).reachable(blk)
    }

    fn idom(&mut self, b: &Body<'_>, blk: BlockId) -> Option<BlockId> {
        let r = b[blk].parent?;
        self.tree(b, r).idom(blk)
    }

    /// The nearest block dominating `a` and `x`: in the innermost region holding both
    fn common(&mut self, b: &Body<'_>, a: BlockId, x: BlockId) -> Option<BlockId> {
        let mut at = Some(a);
        while let Some(blk) = at {
            let r = b[blk].parent?;
            if let Some(y) = Self::ancestor_in(b, x, r) {
                let tree = self.tree(b, r);
                let mut ups = BTreeSet::new();
                let mut u = Some(blk);
                while let Some(c) = u {
                    ups.insert(c);
                    u = tree.idom(c);
                }
                let mut v = Some(y);
                while let Some(c) = v {
                    if ups.contains(&c) {
                        return Some(c);
                    }
                    v = tree.idom(c);
                }
                return None;
            }
            at = b[b[r].parent].parent;
        }
        None
    }
}

struct Hoisting {
    flow: ViewFlow,
    /// The allocations of one result (the ops of a memory effect allocating it, not on the
    /// stack) that have one dealloc at most, then the `memref.alloca`s
    allocs: Vec<ValueId>,
}

impl Hoisting {
    fn new(b: &Body<'_>, root: OpId) -> Self {
        let mut allocs = Vec::new();
        for o in b.ops_in(root) {
            let Some(es) = b.effects_of(o) else { continue };
            let heap: Vec<ValueId> = es.iter().filter(|e| e.kind == EffectKind::Allocate && e.resource != Resource::AutomaticAllocationScope).filter_map(|e| e.value).filter(|v| b[o].results.contains(v)).collect();
            if let [v] = heap[..]
                && b.find_dealloc(v).is_some()
            {
                allocs.push(v);
            }
        }
        allocs.extend(b.ops_in(root).into_iter().filter(|o| b[*o].is::<mlirformat::memref::AllocaOp>()).map(|o| b[o].results[0]));
        Self { flow: ViewFlow::new(b, root), allocs }
    }

    fn hoisting_kind(b: &Body<'_>, op: OpId) -> HoistingKind {
        b.iface::<dyn AllocationOpInterface<'static, BodyCx>>(op).map_or(HoistingKind::NONE, |i| i.get_hoisting_kind(b, op))
    }

    fn block_of(b: &Body<'_>, v: ValueId) -> Option<BlockId> {
        match b[v].def {
            Def::Arg(blk, _) => Some(blk),
            Def::Result(o, _) => b[o].parent,
        }
    }

    /// `op`, or the op holding it, of block `blk` (`Block::findAncestorOpInBlock`)
    fn ancestor_op_in(b: &Body<'_>, mut op: OpId, blk: BlockId) -> Option<OpId> {
        loop {
            let at = b[op].parent?;
            if at == blk {
                return Some(op);
            }
            op = b[b[at].parent?].parent;
        }
    }

    fn hoist(&self, b: &mut Body<'_>, kind: Kind) {
        let mut doms = Doms::default();
        for &v in &self.allocs {
            let Some(def) = b.def_op(v) else { continue };
            let wanted = if kind == Kind::Block { HoistingKind::BLOCK } else { HoistingKind::LOOP };
            if !Self::hoisting_kind(b, def).contains(wanted) {
                continue;
            }
            let Some(home) = b[def].parent else { continue };
            if !doms.reachable(b, home) {
                continue;
            }
            // findCommonDominator: the block of the alloc and of each alias and its users
            let mut blocks = BTreeSet::from([home]);
            for a in self.flow.resolve(v) {
                blocks.extend(b[a].uses.iter().filter_map(|u| b[u.op].parent));
                blocks.extend(Self::block_of(b, a));
            }
            let mut dominator = None;
            for blk in blocks {
                dominator = match dominator {
                    None => Some(blk),
                    Some(d) => doms.common(b, d, blk),
                };
                if dominator.is_none() {
                    break;
                }
            }
            // the block the last of its operands is defined in bounds it from above
            let mut dependency: Option<BlockId> = None;
            for o in b[def].operands() {
                let Some(blk) = Self::block_of(b, o) else { continue };
                if dependency.is_none_or(|d| doms.dominates(b, d, blk)) {
                    dependency = Some(blk);
                }
            }
            let upper = match kind {
                Kind::Block => match (dependency, dominator) {
                    (None, d) => d,
                    (Some(dep), Some(d)) if doms.properly_dominates(b, d, dep) => Some(dep),
                    (_, d) => d,
                },
                Kind::Loop => dependency,
            };
            let placement = self.placement(b, &mut doms, kind, home, upper, dominator);
            // before the op of `placement` holding the alloc
            let Some(start) = Self::ancestor_op_in(b, def, placement) else { continue };
            if start != def {
                b.detach(def);
                b.insert_before(def, start);
            }
        }
    }

    /// `findPlacementBlock`: up the dominators and the parents of `home` while `upper` properly
    /// dominates it, through known control flow the kind allows
    fn placement(&self, b: &Body<'_>, doms: &mut Doms, kind: Kind, home: BlockId, upper: Option<BlockId>, alias_dominator: Option<BlockId>) -> BlockId {
        let (mut current, mut placement) = (home, home);
        loop {
            let Some(region) = b[current].parent else { break };
            let parent = b[region].parent;
            let Some(parent_block) = b[parent].parent else { break };
            if upper.is_some_and(|u| !doms.properly_dominates(b, u, current)) {
                break;
            }
            let entry = b[region].blocks.first() == Some(&current);
            let idom = if entry { None } else { doms.idom(b, current) };
            if let Some(d) = idom.filter(|d| doms.properly_dominates(b, parent_block, *d)) {
                current = d;
                if kind == Kind::Block {
                    placement = d;
                }
                continue;
            }
            let known = b.has(parent, Trait::LoopLikeOpInterface) || b.is_region_branch(parent);
            let legal = match kind {
                Kind::Block => !b.is_loop(parent),
                Kind::Loop => !b.has(parent, Trait::HasParallelRegion) && b.is_loop(parent) && !alias_dominator.is_some_and(|d| doms.dominates(b, d, parent_block)),
            };
            if !known || !legal {
                break;
            }
            current = parent_block;
            placement = parent_block;
        }
        placement
    }
}
