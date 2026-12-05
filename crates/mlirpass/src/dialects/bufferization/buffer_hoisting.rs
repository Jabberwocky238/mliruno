//! `buffer-hoisting` and `buffer-loop-hoisting` (upstream `BufferOptimizations.cpp`): an
//! allocation moved up to the block dominating its aliases' uses, out of nested regions but never
//! out of a loop (`buffer-hoisting`), or out of the sequential loops none of its aliases leave
//! (`buffer-loop-hoisting`)
//!
//! Which allocations may move (`AllocationOpInterface::getHoistingKind`, not dispatched yet):
//! `memref.alloc` up to a dominator and out of loops, `memref.alloca` out of loops alone.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use mlircontext::{BlockId, Contains, Def, Error, OpId, RegionId, ValueId, SSA};
use mlirformat::memref;
use moremath::Executor;

use super::_view_flow::{find_dealloc, heap_allocations, is_loop, known_control_flow, ViewFlow, ViewFlowRegistry};
use crate::analysis::Dominance;
use crate::pass::{Options, Pass};

/// The ops the passes look at
pub(crate) trait HoistingRegistry<'a>: ViewFlowRegistry<'a> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> {}

impl<'a, O> HoistingRegistry<'a> for O where O: ViewFlowRegistry<'a> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> {}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Block,
    Loop,
}

/// Dominance between blocks of any regions inside the function, with each region's dominator
/// tree as parents
struct Doms {
    dom: Dominance,
    idoms: BTreeMap<RegionId, BTreeMap<BlockId, BlockId>>,
}

impl Doms {
    fn new<'a, O: HoistingRegistry<'a>>(ssa: &SSA<'a, O>, root: OpId) -> Self {
        Self { dom: Dominance::new(ssa, root), idoms: BTreeMap::new() }
    }

    fn idom<'a, O: HoistingRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, b: BlockId) -> Option<BlockId> {
        let r = ssa.block_parent(b)?;
        let dom = &self.dom;
        let map = self.idoms.entry(r).or_insert_with(|| {
            let mut m = BTreeMap::new();
            for p in ssa.blocks(r) {
                for c in dom.children(r, *p) {
                    m.insert(c, *p);
                }
            }
            m
        });
        map.get(&b).copied()
    }

    fn reachable<'a, O: HoistingRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, b: BlockId) -> bool {
        ssa.block_parent(b).is_some_and(|r| ssa.blocks(r).first() == Some(&b)) || self.idom(ssa, b).is_some()
    }

    fn dominates<'a, O: HoistingRegistry<'a>>(&self, ssa: &SSA<'a, O>, a: BlockId, x: BlockId) -> bool {
        self.dom.dominates_block(ssa, a, x)
    }

    fn properly_dominates<'a, O: HoistingRegistry<'a>>(&self, ssa: &SSA<'a, O>, a: BlockId, x: BlockId) -> bool {
        a != x && self.dominates(ssa, a, x)
    }

    /// `blk`, or the block of region `r` an op holding it is in
    fn ancestor_in<'a, O: HoistingRegistry<'a>>(ssa: &SSA<'a, O>, mut blk: BlockId, r: RegionId) -> Option<BlockId> {
        loop {
            let reg = ssa.block_parent(blk)?;
            if reg == r {
                return Some(blk);
            }
            blk = ssa.region_parent(reg).and_then(|o| ssa.parent_block(o))?;
        }
    }

    /// The nearest block dominating `a` and `x`, in the innermost region holding both
    fn common<'a, O: HoistingRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, a: BlockId, x: BlockId) -> Option<BlockId> {
        let mut at = Some(a);
        while let Some(blk) = at {
            let r = ssa.block_parent(blk)?;
            if let Some(y) = Self::ancestor_in(ssa, x, r) {
                let mut ups = BTreeSet::new();
                let mut u = Some(blk);
                while let Some(c) = u {
                    ups.insert(c);
                    u = self.idom(ssa, c);
                }
                let mut v = Some(y);
                while let Some(c) = v {
                    if ups.contains(&c) {
                        return Some(c);
                    }
                    v = self.idom(ssa, c);
                }
                return None;
            }
            at = ssa.region_parent(r).and_then(|o| ssa.parent_block(o));
        }
        None
    }
}

fn block_of<'a, O: HoistingRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<BlockId> {
    match ssa.def(v) {
        Def::Arg(b, _) => Some(b),
        Def::Result(o, _) => ssa.parent_block(o),
        Def::Forward => None,
    }
}

/// `op`, or the op holding it, of block `blk` (`Block::findAncestorOpInBlock`)
fn ancestor_op_in<'a, O: HoistingRegistry<'a>>(ssa: &SSA<'a, O>, mut op: OpId, blk: BlockId) -> Option<OpId> {
    loop {
        let at = ssa.parent_block(op)?;
        if at == blk {
            return Some(op);
        }
        op = ssa.block_parent_op(at)?;
    }
}

/// `findPlacementBlock`: up the dominators and the parents of `home` while `upper` properly
/// dominates it, through known control flow the kind allows
fn placement<'a, O: HoistingRegistry<'a>>(ssa: &SSA<'a, O>, doms: &mut Doms, kind: Kind, home: BlockId, upper: Option<BlockId>, alias_dominator: Option<BlockId>) -> BlockId {
    let (mut current, mut placement) = (home, home);
    loop {
        let Some(region) = ssa.block_parent(current) else { break };
        let Some(parent) = ssa.region_parent(region) else { break };
        let Some(parent_block) = ssa.parent_block(parent) else { break };
        if upper.is_some_and(|u| !doms.properly_dominates(ssa, u, current)) {
            break;
        }
        let entry = ssa.blocks(region).first() == Some(&current);
        let idom = if entry { None } else { doms.idom(ssa, current) };
        if let Some(d) = idom.filter(|d| doms.properly_dominates(ssa, parent_block, *d)) {
            current = d;
            if kind == Kind::Block {
                placement = d;
            }
            continue;
        }
        let legal = match kind {
            Kind::Block => !is_loop(ssa, parent),
            Kind::Loop => !ssa.spec(parent).traits.set.has_parallel_region && is_loop(ssa, parent) && !alias_dominator.is_some_and(|d| doms.dominates(ssa, d, parent_block)),
        };
        if !known_control_flow(ssa, parent) || !legal {
            break;
        }
        current = parent_block;
        placement = parent_block;
    }
    placement
}

fn hoist<'a, O: HoistingRegistry<'a>>(ssa: &mut SSA<'a, O>, root: OpId, kind: Kind) {
    let flow = ViewFlow::new(ssa, root);
    let mut allocs: Vec<ValueId> = Vec::new();
    for o in ssa.preorder(root) {
        if let [v] = heap_allocations(ssa, o)[..]
            && find_dealloc(ssa, v).is_some()
        {
            allocs.push(v);
        }
    }
    allocs.extend(ssa.preorder(root).filter(|o| ssa.get::<memref::AllocaOp<'a>>(*o).is_some()).map(|o| ssa.result(o, 0)));
    let mut doms = Doms::new(ssa, root);
    for v in allocs {
        let Some(def) = ssa.defining_op(v) else { continue };
        // getHoistingKind: an alloc may go up to a dominator and out of loops, an alloca out of
        // loops alone
        let may = if ssa.get::<memref::AllocOp<'a>>(def).is_some() {
            true
        } else {
            ssa.get::<memref::AllocaOp<'a>>(def).is_some() && kind == Kind::Loop
        };
        if !may {
            continue;
        }
        let Some(home) = ssa.parent_block(def) else { continue };
        if !doms.reachable(ssa, home) {
            continue;
        }
        // findCommonDominator: the block of the alloc and of each alias and its users
        let mut blocks = BTreeSet::from([home]);
        for a in flow.resolve(v) {
            blocks.extend(ssa.uses(a).iter().filter_map(|u| ssa.parent_block(u.op)));
            blocks.extend(block_of(ssa, a));
        }
        let mut dominator = None;
        for blk in blocks {
            dominator = match dominator {
                None => Some(blk),
                Some(d) => doms.common(ssa, d, blk),
            };
            if dominator.is_none() {
                break;
            }
        }
        // the block the last of its operands is defined in bounds it from above
        let mut dependency: Option<BlockId> = None;
        for o in ssa.operands(def) {
            let Some(blk) = block_of(ssa, *o) else { continue };
            if dependency.is_none_or(|d| doms.dominates(ssa, d, blk)) {
                dependency = Some(blk);
            }
        }
        let upper = match kind {
            Kind::Block => match (dependency, dominator) {
                (None, d) => d,
                (Some(dep), Some(d)) if doms.properly_dominates(ssa, d, dep) => Some(dep),
                (_, d) => d,
            },
            Kind::Loop => dependency,
        };
        let place = placement(ssa, &mut doms, kind, home, upper, dominator);
        let Some(start) = ancestor_op_in(ssa, def, place) else { continue };
        if start != def {
            ssa.detach(def);
            ssa.insert(def, mlircontext::At::Before(start));
        }
    }
}

/// `buffer-hoisting`, on a `func.func`
pub struct BufferHoisting;

impl<'a, O: HoistingRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for BufferHoisting {
    const NAME: &'static str = "buffer-hoisting";
    const ANCHOR: Option<&'static str> = Some("func.func");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        hoist(ssa, op, Kind::Block);
        Ok(())
    }
}

/// `buffer-loop-hoisting`, on a `func.func`
pub struct BufferLoopHoisting;

impl<'a, O: HoistingRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for BufferLoopHoisting {
    const NAME: &'static str = "buffer-loop-hoisting";
    const ANCHOR: Option<&'static str> = Some("func.func");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        hoist(ssa, op, Kind::Loop);
        Ok(())
    }
}
