//! `vector.insert`: its fold (upstream `InsertOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::InsertOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Insert)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::InsertOp<'a> {
    type Patterns = (InsertToBroadcast, (InsertSplatToSplat, (InsertChainFullyInitialized, ())));
}

// ---- canonicalization patterns ----

/// `InsertToBroadcast` (upstream's canonicalization pattern of the name)
pub struct InsertToBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for InsertToBroadcast {
    const NAME: &'static str = "InsertToBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let vt = b.operand_ty(op, 0);
        let Some((vs, _)) = vshape(&vt) else { return false };
        let dt = b.operand_ty(op, 1);
        let dn: i64 = vshape(&dt).map_or(1, |s| s.0.iter().product());
        if dn != vs.iter().product::<i64>() {
            return false;
        }
        let v = b.operand(op, 0);
        replace_broadcast(rw, op, v, dt)
    }
}

/// `InsertSplatToSplat` (upstream's canonicalization pattern of the name)
pub struct InsertSplatToSplat;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for InsertSplatToSplat {
    const NAME: &'static str = "InsertSplatToSplat";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = splat_source(b, b.operand(op, 0)) else { return false };
        if splat_source(b, b.operand(op, 1)) != Some(s) {
            return false;
        }
        let rt = b.result_ty(op);
        replace_broadcast(rw, op, s, rt)
    }
}

/// `InsertChainFullyInitialized` (upstream's canonicalization pattern of the name)
pub struct InsertChainFullyInitialized;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for InsertChainFullyInitialized {
    const NAME: &'static str = "InsertChainFullyInitialized";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let dt = b.operand_ty(op, 1);
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let r = b.result(op, 0);
        if b.uses(r).iter().any(|u| b.is::<vector::InsertOp<'a>>(u.op) && u.index == 1) {
            return false;
        }
        let mut chain = Vec::new();
        let mut current = Some(op);
        while let Some(c) = current {
            if b.has_dynamic_position(c) {
                return false;
            }
            chain.push(c);
            current = b.def_of::<vector::InsertOp<'a>>(b.operand(c, 1));
            if let Some(n) = current && b.uses(b.result(n, 0)).len() != 1 {
                return false;
            }
        }
        let size: i64 = ds.iter().product();
        let st = strides(&ds);
        let mut init = vec![false; size as usize];
        let mut count = 0;
        let mut pending = Vec::new();
        for c in chain {
            let pos = b.static_position(c);
            if pos.contains(&POISON) {
                return false;
            }
            let mut full = vec![0; ds.len()];
            full[..pos.len()].copy_from_slice(&pos);
            let begin = linearize(&full, &st);
            let v = b.operand(c, 0);
            let n: i64 = vshape(b.value_type(v)).map_or(1, |s| s.0.iter().product());
            for i in begin..begin + n {
                if !init[i as usize] {
                    init[i as usize] = true;
                    count += 1;
                }
            }
            pending.push((begin, n, v));
            if count == size {
                break;
            }
        }
        if count != size {
            return false;
        }
        let mut elements = vec![None; size as usize];
        rw.set_before(op);
        for (begin, n, v) in pending.into_iter().rev() {
            let vt = rw.ssa().value_type(v).clone();
            if vrank(&vt).is_none() {
                elements[begin as usize] = Some(v);
                continue;
            }
            let o = { let new__ = (vector::ToElementsOp { ..Default::default() }, vector::ToElementsOp::state(vector::ToElementsOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), elements: (vec![elem(&vt).clone(); n as usize]).to_vec() }, Vec::new(), None)); emit(rw, new__) };
            for (i, e) in rw.ssa().results(o).to_vec().into_iter().enumerate() {
                elements[begin as usize + i] = Some(e);
            }
        }
        let elements: Vec<ValueId> = elements.into_iter().map(|e| e.expect("fully initialized")).collect();
        { let o_: &[ValueId] = &elements; { let new__ = (vector::FromElementsOp { ..Default::default() }, vector::FromElementsOp::state(vector::FromElementsOpParts { elements: o_[0..].to_vec(), elements_ty: types(rw.ssa(), &o_[0..]), dest: dt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}
