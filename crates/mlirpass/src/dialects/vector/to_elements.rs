//! `vector.to_elements`: its fold (upstream `ToElementsOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::ToElementsOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::ToElements)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ToElementsOp<'a> {
    type Patterns = (ToElementsOfBroadcast, ());
}

// ---- canonicalization patterns ----

/// `ToElementsOfBroadcast` (upstream's canonicalization pattern of the name)
pub struct ToElementsOfBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ToElementsOfBroadcast {
    const NAME: &'static str = "ToElementsOfBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::ToElementsOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(bc) = b.def_of::<vector::BroadcastOp<'a>>(b.operand(op, 0)) else { return false };
        let src = b.operand(bc, 0);
        let Some((ss, _)) = vshape(b.value_type(src)) else { return false };
        let Some((ds, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        let et = elem(b.value_type(src)).clone();
        let n: i64 = ss.iter().product();
        rw.set_before(op);
        let o = { let new__ = (vector::ToElementsOp { ..Default::default() }, vector::ToElementsOp::state(vector::ToElementsOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), elements: (vec![et; n as usize]).to_vec() }, Vec::new(), None)); emit(rw, new__) };
        let elems = rw.ssa().results(o).to_vec();
        let (dst_st, src_st) = (strides(&ds), strides(&ss));
        let count: i64 = ds.iter().product();
        let mut repl = Vec::new();
        for lin in 0..count {
            let mut rest = lin;
            let idx: Vec<i64> = dst_st.iter().map(|s| { let q = rest / s; rest %= s; q }).collect();
            let si: Vec<i64> = (0..ss.len()).map(|k| if ss[k] == 1 { 0 } else { idx[ds.len() - ss.len() + k] }).collect();
            repl.push(elems[linearize(&si, &src_st) as usize]);
        }
        rw.replace_op(op, &repl);
        true
    }
}
