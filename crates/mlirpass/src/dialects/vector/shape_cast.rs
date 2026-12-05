//! `vector.shape_cast`: its fold (upstream `ShapeCastOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type, ValueId, SSA};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::ShapeCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::ShapeCast)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ShapeCastOp<'a> {
    type Patterns = (FoldShapeCastOfFromElements, (ShapeCastCreateMaskFolderTrailingOneDim, (ShapeCastBroadcastFolder, ())));
}

// ---- canonicalization patterns ----

/// `FoldShapeCastOfFromElements` (upstream's canonicalization pattern of the name)
pub struct FoldShapeCastOfFromElements;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldShapeCastOfFromElements {
    const NAME: &'static str = "FoldShapeCastOfFromElements";

    fn matches(op: &O) -> bool {
        Contains::<vector::ShapeCastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(fe) = b.def_of::<vector::FromElementsOp<'a>>(b.operand(op, 0)) else { return false };
        let elems = b.operands(fe).to_vec().to_vec();
        let rt = b.result_ty(op);
        { let o_: &[ValueId] = &elems; { let new__ = (vector::FromElementsOp { ..Default::default() }, vector::FromElementsOp::state(vector::FromElementsOpParts { elements: o_[0..].to_vec(), elements_ty: types(rw.ssa(), &o_[0..]), dest: rt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}

/// `ShapeCastCreateMaskFolderTrailingOneDim` (upstream's canonicalization pattern of the name)
pub struct ShapeCastCreateMaskFolderTrailingOneDim;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ShapeCastCreateMaskFolderTrailingOneDim {
    const NAME: &'static str = "ShapeCastCreateMaskFolderTrailingOneDim";

    fn matches(op: &O) -> bool {
        Contains::<vector::ShapeCastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let def = b.defining_op(src).filter(|d| b.is::<vector::CreateMaskOp<'a>>(*d) || b.is::<vector::ConstantMaskOp<'a>>(*d));
        let Some(def) = def else { return false };
        let rt = b.result_ty(op);
        let Some((ss, ssc)) = vshape(b.value_type(src)) else { return false };
        let (mut ns, mut nsc) = (ss.clone(), ssc.clone());
        while ns.last() == Some(&1) && nsc.last() == Some(&false) {
            ns.pop();
            nsc.pop();
        }
        if ns.is_empty() {
            ns = vec![*ss.last().expect("rank > 0")];
            nsc = vec![*ssc.last().expect("rank > 0")];
        }
        if Type::vector(&ns, &nsc, elem(&rt).clone()) != rt {
            return false;
        }
        let drop = ss.len() - vrank(&rt).unwrap_or(0);
        if drop == 0 {
            return false;
        }
        if b.is::<vector::CreateMaskOp<'a>>(def) {
            let ops = b.operands(def).to_vec();
            if ops[ops.len() - drop..].iter().any(|o| b.def_of::<arith::Constant<'a>>(*o).is_none() || b.const_index(*o) != Some(1)) {
                return false;
            }
            { let o_: &[ValueId] = &ops[..ops.len() - drop]; replace_by(rw, op, (vector::CreateMaskOp { ..Default::default() }, vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt }, Vec::new(), None))) };
        } else {
            let dims = b.dense_array(def, "mask_dim_sizes");
            if dims[dims.len() - drop..].iter().any(|d| *d != 1) {
                return false;
            }
            replace_by(rw, op, (vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims[..dims.len() - drop]), ..Default::default() }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: rt }, Vec::new(), None)));
        }
        true
    }
}

/// `ShapeCastBroadcastFolder` (upstream's canonicalization pattern of the name)
pub struct ShapeCastBroadcastFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ShapeCastBroadcastFolder {
    const NAME: &'static str = "ShapeCastBroadcastFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ShapeCastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(bc) = b.def_of::<vector::BroadcastOp<'a>>(b.operand(op, 0)) else { return false };
        let src = b.operand(bc, 0);
        let rt = b.result_ty(op);
        if let Some((ss, _)) = vshape(b.value_type(src)) {
            let rn: i64 = vshape(&rt).map_or(1, |s| s.0.iter().product());
            if ss.iter().product::<i64>() == rn {
                return replace_shape_cast(rw, op, src, rt);
            }
        }
        if vrank(b.value_type(src)).is_none() || broadcastable(b.value_type(src), &rt) {
            return replace_broadcast(rw, op, src, rt);
        }
        false
    }
}
