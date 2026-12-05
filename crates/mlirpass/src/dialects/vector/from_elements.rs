//! `vector.from_elements`: its fold (upstream `FromElementsOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::FromElementsOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::FromElements)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::FromElementsOp<'a> {
    type Patterns = (FromElementsAsBroadcast, (FromElementsToShapeCast, ()));
}

// ---- canonicalization patterns ----

/// `FromElementsAsBroadcast` (upstream's canonicalization pattern of the name)
pub struct FromElementsAsBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FromElementsAsBroadcast {
    const NAME: &'static str = "FromElementsAsBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::FromElementsOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let e = b.operands(op);
        if e.is_empty() || !e.iter().all(|v| *v == e[0]) {
            return false;
        }
        let (s, rt) = (e[0], b.result_ty(op));
        replace_broadcast(rw, op, s, rt)
    }
}

/// `FromElementsToShapeCast` (upstream's canonicalization pattern of the name)
pub struct FromElementsToShapeCast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FromElementsToShapeCast {
    const NAME: &'static str = "FromElementsToShapeCast";

    fn matches(op: &O) -> bool {
        Contains::<vector::FromElementsOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = b.result_ty(op);
        let Some((rs, _)) = vshape(&rt) else { return false };
        let num: i64 = rs.iter().product();
        if num == 1 {
            return false;
        }
        let mut source = None;
        let mut combined = Vec::new();
        let mut expected = Vec::new();
        for (i, e) in b.operands(op).to_vec().iter().enumerate() {
            let Some(ex) = b.def_of::<vector::ExtractOp<'a>>(*e) else { return false };
            let src = b.operand(ex, 0);
            if i == 0 {
                source = Some(src);
            } else if Some(src) != source {
                return false;
            }
            let pos = b.static_position(ex);
            let Some((shape, _)) = vshape(b.value_type(src)).filter(|(shape, _)| shape.len() == pos.len()) else { return false };
            if i == 0 {
                let mut suffix = 1;
                let mut index = pos.len();
                while index > 0 && pos[index - 1] == 0 && suffix < num {
                    suffix *= shape[index - 1];
                    index -= 1;
                }
                if suffix != num {
                    return false;
                }
                expected = pos.clone();
                combined = pos[..index].to_vec();
            } else if expected != pos {
                return false;
            }
            for d in (0..expected.len()).rev() {
                expected[d] += 1;
                if expected[d] < shape[d] {
                    break;
                }
                expected[d] = 0;
            }
        }
        let Some(source) = source else { return false };
        rw.set_before(op);
        let x = vextract_or_fold(rw, source, &combined);
        replace_shape_cast(rw, op, x, rt)
    }
}
