//! `loop-invariant-code-motion` (upstream `LoopInvariantCodeMotion.cpp`,
//! `LoopInvariantCodeMotionUtils.cpp`): the ops of a loop's regions that have no memory effect,
//! can run where they may not have and use only values from outside the loop go before it, each
//! loop after those nested in it

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use mlircontext::{Def, Error, OpId, RegionId, ValueId, SSA};
use mlirformat::{LoopLikeOpInterface, LoopLikeOpInterfaceOps, LoopLikeOpInterfaceVisitor};
use moremath::Executor;

use crate::analysis::{is_memory_effect_free, is_speculatable};
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// `loop-invariant-code-motion`
pub struct LoopInvariantCodeMotion;

impl<'a, O: mlirformat::Registry<'a> + LoopLikeOpInterfaceOps<'a> + mlirformat::ConditionallySpeculatableOps<'a>, X: Executor + Sync> Pass<'a, O, X> for LoopInvariantCodeMotion {
    const NAME: &'static str = "loop-invariant-code-motion";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let loops: Vec<OpId> = ssa.postorder(op).into_iter().filter(|l| loop_regions(ssa, *l).is_some()).collect();
        let mut rw = Rewriter::new(ssa);
        for l in loops {
            move_loop_invariant_code(&mut rw, l);
        }
        Ok(())
    }
}

/// The regions of loop `op` (`getLoopRegions`); `None` when it is no loop
fn loop_regions<'a, O: mlirformat::Registry<'a> + LoopLikeOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<RegionId>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: mlirformat::Registry<'a>> LoopLikeOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = Vec<RegionId>;
        fn visit<T: LoopLikeOpInterface<'a>>(self, x: &T) -> Vec<RegionId> {
            x.get_loop_regions(self.0, self.1)
        }
    }
    ssa.op(op).visit_loop_like_op_interface(Get(ssa, op))
}

/// The op whose region holds `v`'s definition
fn owner<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    match ssa.def(v) {
        Def::Result(o, _) => ssa.parent_op(o),
        Def::Arg(b, _) => ssa.block_parent(b).and_then(|r| ssa.region_parent(r)),
        Def::Forward => None,
    }
}

/// Whether `a` is `b` or holds it
fn is_ancestor<O: mlircontext::Registry>(ssa: &SSA<'_, O>, a: OpId, b: OpId) -> bool {
    let mut at = Some(b);
    while let Some(o) = at {
        if o == a {
            return true;
        }
        at = ssa.parent_op(o);
    }
    false
}

/// The region `op` is in
fn op_region<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Option<RegionId> {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b))
}

/// Whether `op` (no terminator) and the ops in it use only values from outside loop `l` or
/// defined inside `op` itself (`canBeHoisted`; `isDefinedOutsideOfLoop` as upstream's default)
fn can_be_hoisted<O: mlircontext::Registry>(ssa: &SSA<'_, O>, l: OpId, op: OpId) -> bool {
    if ssa.spec(op).traits.set.is_terminator {
        return false;
    }
    ssa.preorder(op).all(|child| {
        ssa.operands(child).iter().all(|v| {
            let o = owner(ssa, *v);
            o.is_some_and(|o| is_ancestor(ssa, op, o)) || !o.is_some_and(|o| is_ancestor(ssa, l, o))
        })
    })
}

/// Moves the invariant ops of loop `l` before it, those that become invariant with them too
/// (`moveLoopInvariantCode`); how many
fn move_loop_invariant_code<'a, O: mlirformat::Registry<'a> + LoopLikeOpInterfaceOps<'a> + mlirformat::ConditionallySpeculatableOps<'a>>(rw: &mut Rewriter<'_, 'a, O>, l: OpId) -> usize {
    let mut moved = 0;
    for region in loop_regions(rw.ssa(), l).unwrap_or_default() {
        let mut work: VecDeque<OpId> = rw.ssa().blocks(region).iter().flat_map(|b| rw.ssa().block_ops(*b)).collect();
        while let Some(op) = work.pop_front() {
            let ssa = rw.ssa();
            if op_region(ssa, op) != Some(region) {
                continue;
            }
            if !(is_memory_effect_free(ssa, op) && is_speculatable(ssa, op)) || !can_be_hoisted(ssa, l, op) {
                continue;
            }
            rw.move_op(op, mlircontext::At::Before(l));
            moved += 1;
            let ssa = rw.ssa();
            for r in ssa.results(op) {
                work.extend(ssa.uses(*r).iter().rev().map(|u| u.op).filter(|u| op_region(ssa, *u) == Some(region)));
            }
        }
    }
    moved
}
