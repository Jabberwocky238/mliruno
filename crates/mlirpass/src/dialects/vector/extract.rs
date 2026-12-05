//! `vector.extract`: its fold (upstream `ExtractOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, Dim, OpId, Scalar, Type, ValueId, SSA};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::ExtractOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Extract)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ExtractOp<'a> {
    type Patterns = (ExtractOpFromBroadcast, (ExtractOpFromCreateMask, (ExtractOpFromConstantMask, (ExtractToShapeCast, (FoldExtractFromInsertUnitDim, (ExtractFromShapeCastToShapeCast, (ExtractFromFromElements, ())))))));
}

// ---- canonicalization patterns ----

/// `ExtractOpFromBroadcast` (upstream's canonicalization pattern of the name)
pub struct ExtractOpFromBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractOpFromBroadcast {
    const NAME: &'static str = "ExtractOpFromBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(def) = b.defining_op(b.operand(op, 0)).filter(|d| b.broadcast_like(*d)) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let src = b.operand(def, 0);
        if !broadcastable(b.value_type(src), &rt) {
            return false;
        }
        replace_broadcast(rw, op, src, rt)
    }
}

/// `ExtractOpFromCreateMask` (upstream's canonicalization pattern of the name)
pub struct ExtractOpFromCreateMask;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractOpFromCreateMask {
    const NAME: &'static str = "ExtractOpFromCreateMask";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cm) = b.def_of::<vector::CreateMaskOp<'a>>(b.operand(op, 0)) else { return false };
        let rt = b.result_ty(op);
        if vrank(&rt).is_none() {
            return false;
        }
        let operands = b.operands(cm).to_vec();
        let pos = b.static_position(op);
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let mut unknown = false;
        let mut all_false = b.mask_format(b.operand(op, 0)) == Some(false);
        let mut i = 0;
        while !all_false && i < pos.len() {
            let Some(bound) = b.def_of::<arith::Constant<'a>>(operands[i]).and_then(|c| b.const_index(b.result(c, 0))) else {
                unknown = true;
                i += 1;
                continue;
            };
            if pos[i] != Dim::DYNAMIC {
                all_false |= pos[i] >= bound;
            } else if bound < mshape[i] {
                unknown = true;
            }
            i += 1;
        }
        if all_false {
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, 0)), rt.clone()).into();
            replace_by(rw, op, (arith::Constant { value: c, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: rt }, Vec::new(), None)));
        } else if !unknown {
            { let o_: &[ValueId] = &operands[pos.len()..]; replace_by(rw, op, (vector::CreateMaskOp { ..Default::default() }, vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt }, Vec::new(), None))) };
        } else {
            return false;
        }
        true
    }
}

/// `ExtractOpFromConstantMask` (upstream's canonicalization pattern of the name)
pub struct ExtractOpFromConstantMask;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractOpFromConstantMask {
    const NAME: &'static str = "ExtractOpFromConstantMask";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cm) = b.def_of::<vector::ConstantMaskOp<'a>>(b.operand(op, 0)) else { return false };
        let rt = b.result_ty(op);
        let pos = b.static_position(op);
        let sizes = b.dense_array(cm, "mask_dim_sizes");
        let (mshape, _) = vshape(&b.result_ty(cm)).unwrap_or_default();
        let constant = |rw: &mut Rewriter<'_, 'a, O>, v: bool| {
            let value: Attribute = match &rt {
                Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), rt.clone()).into(),
                _ => Attribute::Bool(v),
            };
            replace_by(rw, op, (arith::Constant { value, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: rt.clone() }, Vec::new(), None)));
        };
        for (i, p) in pos.iter().enumerate() {
            if *p == Dim::DYNAMIC {
                if sizes[i] == mshape[i] {
                    continue;
                }
                return false;
            }
            if *p >= sizes[i] {
                constant(rw, false);
                return true;
            }
        }
        if vrank(&rt).is_some() {
            let inner = sizes[pos.len()..].to_vec();
            replace_by(rw, op, (vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&inner), ..Default::default() }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: rt }, Vec::new(), None)));
        } else {
            constant(rw, true);
        }
        true
    }
}

/// `ExtractToShapeCast` (upstream's canonicalization pattern of the name)
pub struct ExtractToShapeCast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractToShapeCast {
    const NAME: &'static str = "ExtractToShapeCast";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = b.result_ty(op);
        let (Some(n), Some(m)) = (vshape(&rt).map(|(s, _)| s.iter().product::<i64>()), vshape(&b.operand_ty(op, 0)).map(|(s, _)| s.iter().product::<i64>())) else { return false };
        if vrank(&rt).is_none() || n != m {
            return false;
        }
        if !b.mixed_position(op).iter().all(|p| *p == Ok(0) || p.err().is_some_and(|v| b.const_index(v) == Some(0))) {
            return false;
        }
        let src = b.operand(op, 0);
        { let new__ = (vector::ShapeCastOp { ..Default::default() }, vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `FoldExtractFromInsertUnitDim` (upstream's canonicalization pattern of the name)
pub struct FoldExtractFromInsertUnitDim;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldExtractFromInsertUnitDim {
    const NAME: &'static str = "FoldExtractFromInsertUnitDim";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.has_dynamic_position(op) {
            return false;
        }
        let Some(ins) = b.def_of::<vector::InsertOp<'a>>(b.operand(op, 0)) else { return false };
        if b.has_dynamic_position(ins) {
            return false;
        }
        let (ep, ip) = (b.static_position(op), b.static_position(ins));
        if ep.len() >= ip.len() || ep[..] != ip[..ep.len()] {
            return false;
        }
        let Some((ss, _)) = vshape(&b.operand_ty(op, 0)) else { return false };
        if ss[ep.len()..].iter().any(|d| *d != 1) {
            return false;
        }
        let value = b.operand(ins, 0);
        let rt = b.result_ty(op);
        if vrank(b.value_type(value)).is_some() { replace_shape_cast(rw, op, value, rt) } else { replace_broadcast(rw, op, value, rt) }
    }
}

/// `ExtractFromShapeCastToShapeCast` (upstream's canonicalization pattern of the name)
pub struct ExtractFromShapeCastToShapeCast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractFromShapeCastToShapeCast {
    const NAME: &'static str = "ExtractFromShapeCastToShapeCast";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(sc) = b.def_of::<vector::ShapeCastOp<'a>>(b.operand(op, 0)) else { return false };
        let rt = b.result_ty(op);
        let (Some((ts, _)), Some((ss, _))) = (vshape(&rt), vshape(&b.operand_ty(sc, 0))) else { return false };
        if ts.iter().product::<i64>() != ss.iter().product::<i64>() {
            return false;
        }
        let s = b.operand(sc, 0);
        replace_shape_cast(rw, op, s, rt)
    }
}

/// `ExtractFromFromElements` (upstream's canonicalization pattern of the name)
pub struct ExtractFromFromElements;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ExtractFromFromElements {
    const NAME: &'static str = "ExtractFromFromElements";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.has_dynamic_position(op) {
            return false;
        }
        let rt = b.result_ty(op);
        let Some((rs, rsc)) = vshape(&rt) else { return false };
        let Some(fe) = b.def_of::<vector::FromElementsOp<'a>>(b.operand(op, 0)) else { return false };
        let Some((is, isc)) = vshape(&b.result_ty(fe)) else { return false };
        if rsc.contains(&true) || isc.contains(&true) {
            return false;
        }
        let mut first = b.static_position(op);
        first.extend(core::iter::repeat_n(0, rs.len()));
        let flat = linearize(&first, &strides(&is)) as usize;
        let n: i64 = rs.iter().product();
        let elems = b.operands(fe).to_vec()[flat..flat + n as usize].to_vec();
        { let o_: &[ValueId] = &elems; { let new__ = (vector::FromElementsOp { ..Default::default() }, vector::FromElementsOp::state(vector::FromElementsOpParts { elements: o_[0..].to_vec(), elements_ty: types(rw.ssa(), &o_[0..]), dest: rt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}
