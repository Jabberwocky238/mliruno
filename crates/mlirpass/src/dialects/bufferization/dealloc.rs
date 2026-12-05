//! `bufferization.dealloc`: its canonicalization patterns (upstream
//! `DeallocOp::getCanonicalizationPatterns`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, EffectKind, OpId, Type, ValueId};
use mlirformat::{arith, bufferization, memref};

use super::_canonicalize::{const_int, def_of, effect_on, single_effect_on, BufferizationRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: BufferizationRegistry<'a>> Canonicalize<'a, O> for bufferization::DeallocOp<'a> {
    type Patterns = (DeallocRemoveDuplicateDeallocMemrefs, (DeallocRemoveDuplicateRetainedMemrefs, (EraseEmptyDealloc, (EraseAlwaysFalseDealloc, (SkipExtractMetadataOfAlloc, (RemoveAllocDeallocPairWhenNoOtherUsers, ()))))));
}

/// Gives dealloc `op` the memrefs `memrefs` with conditions `conditions`; `false` if it has them
fn update<'a, O: BufferizationRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, memrefs: Vec<ValueId>, conditions: Vec<ValueId>) -> bool {
    let b = rw.ssa();
    let old = bufferization::DeallocOp::parts(b, op);
    if old.memrefs == memrefs && old.conditions == conditions {
        return false;
    }
    let memrefs_ty = memrefs.iter().map(|v| b.value_type(*v).clone()).collect();
    let parts = bufferization::DeallocOpParts { memrefs, memrefs_ty, conditions, ..old };
    rw.replace_with(op, bufferization::DeallocOp::default(), bufferization::DeallocOp::state(parts, Vec::new(), None));
    true
}

fn pairs<'a, O: BufferizationRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, op: OpId) -> (Vec<ValueId>, Vec<ValueId>) {
    let p = bufferization::DeallocOp::parts(rw.ssa(), op);
    (p.memrefs, p.conditions)
}

/// A memref given twice once, its conditions or-ed
pub struct DeallocRemoveDuplicateDeallocMemrefs;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for DeallocRemoveDuplicateDeallocMemrefs {
    const NAME: &'static str = "DeallocRemoveDuplicateDeallocMemrefs";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (ms, cs) = pairs(rw, op);
        let (mut memrefs, mut conditions): (Vec<ValueId>, Vec<ValueId>) = (Vec::new(), Vec::new());
        rw.set_before(op);
        for (m, c) in ms.iter().zip(&cs) {
            match memrefs.iter().position(|x| x == m) {
                Some(k) if conditions[k] != *c => {
                    let ty = rw.ssa().value_type(*c).clone();
                    let parts = arith::OrIParts { lhs: conditions[k], rhs: *c, result: ty };
                    conditions[k] = rw.put(arith::OrI::default(), arith::OrI::state(parts, Vec::new(), None));
                }
                Some(_) => {}
                None => {
                    memrefs.push(*m);
                    conditions.push(*c);
                }
            }
        }
        update(rw, op, memrefs, conditions)
    }
}

/// A retained memref given twice once, its result given for both
pub struct DeallocRemoveDuplicateRetainedMemrefs;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for DeallocRemoveDuplicateRetainedMemrefs {
    const NAME: &'static str = "DeallocRemoveDuplicateRetainedMemrefs";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let old = bufferization::DeallocOp::parts(b, op);
        let mut retained: Vec<ValueId> = Vec::new();
        let mut index = Vec::new();
        for r in &old.retained {
            match retained.iter().position(|x| x == r) {
                Some(k) => index.push(k),
                None => {
                    index.push(retained.len());
                    retained.push(*r);
                }
            }
        }
        if retained.len() == old.retained.len() {
            return false;
        }
        let retained_ty = retained.iter().map(|v| b.value_type(*v).clone()).collect();
        let updated_conditions = alloc::vec![Type::int(1); retained.len()];
        let parts = bufferization::DeallocOpParts { retained, retained_ty, updated_conditions, ..old };
        rw.set_before(op);
        let n = rw.create(bufferization::DeallocOp::default(), bufferization::DeallocOp::state(parts, Vec::new(), None));
        let results: Vec<ValueId> = index.iter().map(|k| rw.ssa().result(n, *k)).collect();
        rw.replace_op(op, &results);
        true
    }
}

/// A dealloc of no memref goes, its results false
pub struct EraseEmptyDealloc;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for EraseEmptyDealloc {
    const NAME: &'static str = "EraseEmptyDealloc";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        if !pairs(rw, op).0.is_empty() {
            return false;
        }
        let n = rw.ssa().results(op).len();
        rw.set_before(op);
        let parts = arith::ConstantParts { result: Type::int(1) };
        let v = rw.put(arith::Constant { value: Attribute::Bool(false) }, arith::Constant::state(parts, Vec::new(), None));
        rw.replace_op(op, &alloc::vec![v; n]);
        true
    }
}

/// A memref of a constant false condition is not freed
pub struct EraseAlwaysFalseDealloc;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for EraseAlwaysFalseDealloc {
    const NAME: &'static str = "EraseAlwaysFalseDealloc";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (ms, cs) = pairs(rw, op);
        let b = rw.ssa();
        let (memrefs, conditions): (Vec<ValueId>, Vec<ValueId>) = ms.iter().zip(&cs).filter(|(_, c)| const_int(b, **c) != Some(0)).map(|(m, c)| (*m, *c)).unzip();
        update(rw, op, memrefs, conditions)
    }
}

/// A memref the base buffer of `memref.extract_strided_metadata` of an allocation that allocation
pub struct SkipExtractMetadataOfAlloc;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for SkipExtractMetadataOfAlloc {
    const NAME: &'static str = "SkipExtractMetadataOfAlloc";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (ms, cs) = pairs(rw, op);
        let b = rw.ssa();
        let memrefs = ms
            .iter()
            .map(|m| match def_of::<O, memref::ExtractStridedMetadataOp<'a>>(b, *m) {
                Some(e) => {
                    let a = b.operand(e, 0);
                    match b.defining_op(a) {
                        Some(alloc) if effect_on(b, alloc, EffectKind::Allocate, a) => a,
                        _ => *m,
                    }
                }
                None => *m,
            })
            .collect();
        update(rw, op, memrefs, cs)
    }
}

/// A memref only allocated and freed here: the allocation goes, and the memref from the dealloc
pub struct RemoveAllocDeallocPairWhenNoOtherUsers;

impl<'a, O: BufferizationRegistry<'a>> Pattern<'a, O> for RemoveAllocDeallocPairWhenNoOtherUsers {
    const NAME: &'static str = "RemoveAllocDeallocPairWhenNoOtherUsers";

    fn matches(op: &O) -> bool {
        Contains::<bufferization::DeallocOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (ms, cs) = pairs(rw, op);
        let b = rw.ssa();
        let (mut memrefs, mut conditions, mut erase) = (Vec::new(), Vec::new(), Vec::new());
        for (m, c) in ms.iter().zip(&cs) {
            if let Some(alloc) = b.defining_op(*m)
                && single_effect_on(b, alloc, EffectKind::Allocate, *m)
                && b.uses(*m).len() == 1
            {
                erase.push(alloc);
                continue;
            }
            memrefs.push(*m);
            conditions.push(*c);
        }
        if !update(rw, op, memrefs, conditions) {
            return false;
        }
        for a in erase {
            rw.erase_op(a);
        }
        true
    }
}
