//! `buffer-deallocation-simplification` (upstream `BufferDeallocationSimplification.cpp`):
//! `bufferization.dealloc`s simplified by what the buffer origin analysis knows: memrefs the
//! retained ones surely are dropped (their conditions or-ed into the retained ones'), retained
//! memrefs that surely alias none of the freed ones dropped (false ownership), memrefs aliasing
//! no other freed one split into deallocs of their own, memrefs always freed and retained dropped;
//! with dealloc's canonicalizations, greedily

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::{arith, bufferization, memref};
use moremath::Executor;

use super::_view_flow::{same_allocation, view_base, ViewFlow, ViewFlowRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, BothPatterns, Canonicalize, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub(super) trait SimplifyRegistry<'a>: ViewFlowRegistry<'a> + Rewrites<'a> + super::_canonicalize::BufferizationRegistry<'a> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<arith::OrI<'a>> + Contains<arith::Constant<'a>> {}

impl<'a, O> SimplifyRegistry<'a> for O where O: ViewFlowRegistry<'a> + Rewrites<'a> + super::_canonicalize::BufferizationRegistry<'a> + Contains<bufferization::DeallocOp<'a>> + Contains<memref::ExtractStridedMetadataOp<'a>> + Contains<arith::OrI<'a>> + Contains<arith::Constant<'a>> {}

/// The analysis over the whole IR `op` is in (upstream computes it on the pass's op)
fn flow_of<'a, O: SimplifyRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> ViewFlow {
    let mut root = op;
    while let Some(p) = ssa.parent_op(root) {
        root = p;
    }
    ViewFlow::new(ssa, root)
}

/// A dealloc's memrefs, conditions, retained memrefs and updated conditions
fn parts<'a, O: SimplifyRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> (Vec<ValueId>, Vec<ValueId>, Vec<ValueId>, Vec<ValueId>) {
    (ssa.operand_group(op, 0).to_vec(), ssa.operand_group(op, 1).to_vec(), ssa.operand_group(op, 2).to_vec(), ssa.results(op).to_vec())
}

/// A new dealloc at the insertion point
fn dealloc<'a, O: SimplifyRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, memrefs: Vec<ValueId>, conditions: Vec<ValueId>, retained: Vec<ValueId>) -> Vec<ValueId> {
    let memrefs_ty = memrefs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let retained_ty = retained.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let n = retained.len();
    let p = bufferization::DeallocOpParts { memrefs, conditions, retained, memrefs_ty, conditions_ty: Type::I1, retained_ty, updated_conditions: vec![Type::I1; n] };
    let d = rw.create(bufferization::DeallocOp::default(), bufferization::DeallocOp::state(p, Vec::new(), None));
    rw.ssa().results(d).to_vec()
}

fn or<'a, O: SimplifyRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, lhs: ValueId, rhs: ValueId) -> ValueId {
    rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs, rhs, result: Type::I1 }, Vec::new(), None))
}

/// upstream's `updateDeallocIfChanged`
fn update<'a, O: SimplifyRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, memrefs: &[ValueId], conditions: &[ValueId]) -> bool {
    let (m, c, _, _) = parts(rw.ssa(), op);
    if m == memrefs && c == conditions {
        return false;
    }
    rw.modify(op, |s| {
        s.set_operand_group(op, 0, memrefs);
        s.set_operand_group(op, 1, conditions);
    });
    true
}

/// The memref an extract_strided_metadata of `v` is of
fn extracted<'a, O: SimplifyRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<ValueId> {
    let d = ssa.defining_op(v)?;
    ssa.is::<memref::ExtractStridedMetadataOp<'a>>(d).then(|| ssa.operand(d, 0))
}

/// upstream's `distinctAllocAndBlockArgument`
fn distinct_alloc_and_arg<'a, O: SimplifyRegistry<'a>>(ssa: &SSA<'a, O>, v1: ValueId, v2: ValueId) -> bool {
    let (b1, b2) = (view_base(ssa, v1), view_base(ssa, v2));
    let distinct = |a: ValueId, b: ValueId| {
        let Some(op) = ssa.defining_op(a) else { return false };
        let allocates = crate::effects(ssa, op).is_some_and(|es| es.iter().any(|e| e.kind == mlircontext::EffectKind::Allocate && matches!(e.on, mlircontext::EffectOn::Result(i) if ssa.results(op).get(i as usize) == Some(&a))));
        let mlircontext::Def::Arg(block, _) = ssa.def(b) else { return false };
        // the argument's block holds the allocation (findAncestorOpInBlock)
        allocates && {
            let mut at = Some(op);
            let mut found = false;
            while let Some(o) = at {
                if ssa.parent_block(o) == Some(block) {
                    found = true;
                    break;
                }
                at = ssa.parent_op(o);
            }
            found
        }
    };
    distinct(b1, b2) || distinct(b2, b1)
}

/// upstream's `potentiallyAliasesMemref`
fn may_alias<'a, O: SimplifyRegistry<'a>>(ssa: &SSA<'a, O>, flow: &ViewFlow, others: &[ValueId], memref: ValueId) -> bool {
    others.iter().any(|o| !distinct_alloc_and_arg(ssa, *o, memref) && same_allocation(ssa, flow, *o, memref) != Some(false))
}

/// upstream's `RemoveDeallocMemrefsContainedInRetained`
pub struct RemoveDeallocMemrefsContainedInRetained;

impl<'a, O: SimplifyRegistry<'a>> Pattern<'a, O> for RemoveDeallocMemrefsContainedInRetained {
    const NAME: &'static str = "RemoveDeallocMemrefsContainedInRetained";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let flow = flow_of(rw.ssa(), op);
        let (memrefs, conds, retained, updated) = parts(rw.ssa(), op);
        if retained.iter().collect::<BTreeSet<_>>().len() != retained.len() {
            return false;
        }
        let (mut nm, mut nc) = (Vec::new(), Vec::new());
        for (m, c) in memrefs.iter().zip(&conds) {
            let mut handled = false;
            for candidate in core::iter::once(*m).chain(extracted(rw.ssa(), *m)) {
                // handleOneMemref
                let answers: Vec<Option<bool>> = retained.iter().map(|r| same_allocation(rw.ssa(), &flow, *r, candidate)).collect();
                if answers.iter().any(Option::is_none) || !answers.iter().any(|a| *a == Some(true)) {
                    continue;
                }
                rw.set_after(op);
                for (i, a) in answers.iter().enumerate() {
                    if *a == Some(true) {
                        let u = updated[i];
                        let d = or(rw, u, *c);
                        let dop = rw.ssa().defining_op(d);
                        rw.replace_uses_if(u, d, |use_| Some(use_.op) != dop);
                    }
                }
                handled = true;
                break;
            }
            if !handled {
                nm.push(*m);
                nc.push(*c);
            }
        }
        update(rw, op, &nm, &nc)
    }
}

/// upstream's `RemoveRetainedMemrefsGuaranteedToNotAlias`
pub struct RemoveRetainedMemrefsGuaranteedToNotAlias;

impl<'a, O: SimplifyRegistry<'a>> Pattern<'a, O> for RemoveRetainedMemrefsGuaranteedToNotAlias {
    const NAME: &'static str = "RemoveRetainedMemrefsGuaranteedToNotAlias";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let flow = flow_of(rw.ssa(), op);
        let (memrefs, conds, retained, _) = parts(rw.ssa(), op);
        rw.set_before(op);
        let mut kept = Vec::new();
        let mut repl: Vec<Option<ValueId>> = Vec::new();
        for r in &retained {
            if may_alias(rw.ssa(), &flow, &memrefs, *r) {
                kept.push(*r);
                repl.push(None);
            } else {
                let f = rw.put(arith::Constant { value: Attribute::Bool(false) }, arith::Constant::state(arith::ConstantParts { result: Type::I1 }, Vec::new(), None));
                repl.push(Some(f));
            }
        }
        if kept.len() == retained.len() {
            // the constants made go: nothing changed
            for f in repl.into_iter().flatten() {
                if let Some(d) = rw.ssa().defining_op(f) {
                    rw.erase_op(d);
                }
            }
            return false;
        }
        let news = dealloc(rw, memrefs, conds, kept);
        let mut k = 0;
        let vals: Vec<ValueId> = repl
            .into_iter()
            .map(|r| {
                r.unwrap_or_else(|| {
                    k += 1;
                    news[k - 1]
                })
            })
            .collect();
        rw.replace_op(op, &vals);
        true
    }
}

/// upstream's `SplitDeallocWhenNotAliasingAnyOther`
pub struct SplitDeallocWhenNotAliasingAnyOther;

impl<'a, O: SimplifyRegistry<'a>> Pattern<'a, O> for SplitDeallocWhenNotAliasingAnyOther {
    const NAME: &'static str = "SplitDeallocWhenNotAliasingAnyOther";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (memrefs, conds, retained, _) = parts(rw.ssa(), op);
        if memrefs.len() <= 1 {
            return false;
        }
        let flow = flow_of(rw.ssa(), op);
        let alone: Vec<bool> = (0..memrefs.len())
            .map(|i| {
                let others: Vec<ValueId> = memrefs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| *v).collect();
                !may_alias(rw.ssa(), &flow, &others, memrefs[i])
            })
            .collect();
        if !alone.iter().any(|a| *a) {
            return false;
        }
        rw.set_before(op);
        let (mut rm, mut rc) = (Vec::new(), Vec::new());
        let mut extra: Vec<Vec<ValueId>> = Vec::new();
        for i in 0..memrefs.len() {
            if alone[i] {
                extra.push(dealloc(rw, vec![memrefs[i]], vec![conds[i]], retained.clone()));
            } else {
                rm.push(memrefs[i]);
                rc.push(conds[i]);
            }
        }
        let mut repl = dealloc(rw, rm, rc, retained.clone());
        for e in extra {
            for i in 0..repl.len() {
                repl[i] = or(rw, repl[i], e[i]);
            }
        }
        rw.replace_op(op, &repl);
        true
    }
}

/// upstream's `RetainedMemrefAliasingAlwaysDeallocatedMemref`
pub struct RetainedMemrefAliasingAlwaysDeallocatedMemref;

impl<'a, O: SimplifyRegistry<'a>> Pattern<'a, O> for RetainedMemrefAliasingAlwaysDeallocatedMemref {
    const NAME: &'static str = "RetainedMemrefAliasingAlwaysDeallocatedMemref";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let flow = flow_of(rw.ssa(), op);
        let (memrefs, conds, retained, updated) = parts(rw.ssa(), op);
        let is_true = |ssa: &SSA<'a, O>, v: ValueId| ssa.defining_op(v).and_then(|d| ssa.get::<arith::Constant<'a>>(d)).is_some_and(|c| matches!(c.value, Attribute::Bool(true)) || c.value.int().ok() == Some(1));
        // the plan first: which retained ones alias an always-freed memref
        let mut aliases = vec![false; retained.len()];
        let mut replace: Vec<(usize, ValueId)> = Vec::new();
        let (mut nm, mut nc) = (Vec::new(), Vec::new());
        for (m, c) in memrefs.iter().zip(&conds) {
            let mut drop = false;
            if is_true(rw.ssa(), *c) {
                for (i, r) in retained.iter().enumerate() {
                    let same = same_allocation(rw.ssa(), &flow, *r, *m) == Some(true) || extracted(rw.ssa(), *m).is_some_and(|e| same_allocation(rw.ssa(), &flow, *r, e) == Some(true));
                    if same {
                        replace.push((i, *c));
                        aliases[i] = true;
                        drop = true;
                    }
                }
            }
            if !drop {
                nm.push(*m);
                nc.push(*c);
            }
        }
        if !aliases.iter().all(|a| *a) {
            return false;
        }
        let replaced = !replace.is_empty();
        for (i, c) in replace {
            rw.replace_all_uses(updated[i], c);
        }
        update(rw, op, &nm, &nc) || replaced
    }
}

type SimplifyPatterns<'a, O> = BothPatterns<(RemoveDeallocMemrefsContainedInRetained, (RemoveRetainedMemrefsGuaranteedToNotAlias, (SplitDeallocWhenNotAliasingAnyOther, (RetainedMemrefAliasingAlwaysDeallocatedMemref, ())))), <bufferization::DeallocOp<'a> as Canonicalize<'a, O>>::Patterns>;

/// `buffer-deallocation-simplification`, on any op
pub struct BufferDeallocationSimplification;

impl<'a, O: SimplifyRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for BufferDeallocationSimplification {
    const NAME: &'static str = "buffer-deallocation-simplification";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, SimplifyPatterns<'a, O>> = Selection::all();
        apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default()).map_err(|_| Error(alloc::string::String::from("buffer-deallocation-simplification did not converge")))?;
        Ok(())
    }
}
