//! `optimize-allocation-liveness` (upstream `OptimizeAllocationLiveness.cpp`): the one op freeing
//! an allocation, in the allocation's block, moved right after the last op (of that block) using
//! the allocation or a value flowing from it

use alloc::vec::Vec;
use mlircontext::{At, BlockId, Effects, EffectKind, EffectOn, Error, OpId, ValueId, SSA};
use moremath::Executor;

use super::_view_flow::{ViewFlow, ViewFlowRegistry};
use crate::pass::{Options, Pass};

/// The op of `block` that `op` is or is inside (upstream `findAncestorOpInBlock`)
fn ancestor_in<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, block: BlockId, op: OpId) -> Option<OpId> {
    core::iter::once(op).chain(ssa.ancestors(op)).find(|o| ssa.parent_block(*o) == Some(block))
}

/// upstream's `happensBefore`
fn happens_before<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, a: OpId, b: OpId) -> bool {
    let mut at = Some(a);
    while let Some(a) = at {
        if ssa.ancestors(b).any(|o| o == a) {
            return false;
        }
        if let Some(block) = ssa.parent_block(a) {
            if let Some(anc) = ancestor_in(ssa, block, b) {
                return a != anc && ssa.is_before(a, anc);
            }
        }
        at = ssa.parent_op(a);
    }
    false
}

/// The values `op` allocates (an allocate effect on one of its results)
fn allocations<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
    let Effects::Known(es) = ssa.spec(op).traits.effects else { return None };
    if !es.iter().any(|e| e.kind == EffectKind::Allocate) {
        return None;
    }
    Some(
        es.iter()
            .filter(|e| e.kind == EffectKind::Allocate)
            .filter_map(|e| match e.on {
                EffectOn::Result(i) => ssa.results(op).get(i as usize).copied(),
                _ => None,
            })
            .collect(),
    )
}

/// upstream's `findUserWithFreeSideEffect`: the one user of `v` with a free effect
fn free_user<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<OpId> {
    let mut found = None;
    for u in ssa.uses(v) {
        let Effects::Known(es) = ssa.spec(u.op).traits.effects else { continue };
        for _ in es.iter().filter(|e| e.kind == EffectKind::Free) {
            if found.is_some() {
                return None;
            }
            found = Some(u.op);
        }
    }
    found
}

/// `optimize-allocation-liveness`, on a `func.func`
pub struct OptimizeAllocationLiveness;

impl<'a, O: ViewFlowRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for OptimizeAllocationLiveness {
    const NAME: &'static str = "optimize-allocation-liveness";
    const ANCHOR: Option<&'static str> = Some("func.func");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        // an external function: nothing to do
        if ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty()) {
            return Ok(());
        }
        let flow = ViewFlow::new(ssa, op);
        let ops: Vec<OpId> = ssa.preorder(op).into_iter().collect();
        for alloc in ops {
            let Some(values) = allocations(ssa, alloc) else { continue };
            let [value] = values[..] else { continue };
            let Some(dealloc) = free_user(ssa, value) else { continue };
            let Some(block) = ssa.parent_block(alloc) else { continue };
            if ssa.parent_block(dealloc) != Some(block) {
                continue;
            }
            let mut last: Option<OpId> = None;
            for dep in flow.resolve(value) {
                let users: Vec<OpId> = ssa.uses(dep).iter().map(|u| u.op).collect();
                for user in users {
                    if user == dealloc {
                        continue;
                    }
                    let Some(top) = ancestor_in(ssa, block, user) else { continue };
                    if last.is_none_or(|l| happens_before(ssa, l, top)) {
                        last = Some(top);
                    }
                }
            }
            let Some(last) = last else { continue };
            if last != dealloc {
                ssa.move_op(dealloc, At::After(last));
            }
        }
        Ok(())
    }
}
