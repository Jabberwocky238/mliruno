//! `vector.extract_strided_slice`: its fold (upstream `ExtractStridedSliceOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type, ValueId, SSA};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::ExtractStridedSliceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::ExtractStridedSlice)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ExtractStridedSliceOp<'a> {
    type Patterns = (StridedSliceFolder, (StridedSliceCreateMaskFolder, (StridedSliceConstantMaskFolder, (StridedSliceBroadcast, (StridedSliceSplat, (ContiguousExtractStridedSliceToExtract, ()))))));
}

// ---- canonicalization patterns ----

/// `StridedSliceFolder` (upstream's canonicalization pattern of the name)
pub struct StridedSliceFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StridedSliceFolder {
    const NAME: &'static str = "StridedSliceFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(first) = b.def_of::<vector::ExtractStridedSliceOp<'a>>(b.operand(op, 0)) else { return false };
        if [op, first].iter().any(|o| b.ints(*o, "strides").iter().any(|s| *s != 1)) {
            return false;
        }
        let (o1, s1, o2, s2) = (b.ints(first, "offsets"), b.ints(first, "sizes"), b.ints(op, "offsets"), b.ints(op, "sizes"));
        let src = b.operand(first, 0);
        let Some(shape) = b.value_type(src).shape().map(|d| d.iter().map(|x| if let mlircontext::Dim::Static(n) | mlircontext::Dim::Scalable(n) = x { *n } else { 0 }).collect::<Vec<i64>>()) else { return false };
        let rank = o1.len().max(o2.len());
        let offsets: Vec<i64> = (0..rank).map(|i| o1.get(i).copied().unwrap_or(0) + o2.get(i).copied().unwrap_or(0)).collect();
        let sizes: Vec<i64> = (0..rank).map(|i| s2.get(i).or(s1.get(i)).copied().unwrap_or(shape[i])).collect();
        let rt = b.result_ty(op);
        let st = b.value_type(src).clone();
        replace_by(rw, op, (vector::ExtractStridedSliceOp { offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&vec![1; rank]), ..Default::default() }, vector::ExtractStridedSliceOp::state(vector::ExtractStridedSliceOpParts { source: src, source_ty: st, result: rt }, Vec::new(), None)));
        true
    }
}

/// `StridedSliceCreateMaskFolder` (upstream's canonicalization pattern of the name)
pub struct StridedSliceCreateMaskFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StridedSliceCreateMaskFolder {
    const NAME: &'static str = "StridedSliceCreateMaskFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cm) = b.def_of::<vector::CreateMaskOp<'a>>(b.operand(op, 0)) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let sizes = b.operands(cm).to_vec();
        let offsets = b.ints(op, "offsets");
        let n = offsets.len().min(b.ints(op, "sizes").len()).min(sizes.len());
        let rt = b.result_ty(op);
        rw.set_before(op);
        let mut new = Vec::new();
        for i in 0..n {
            let ty = rw.ssa().value_type(sizes[i]).clone();
            let c = emit(rw, (arith::Constant { value: Attribute::Int { lit: alloc::format!("{}", offsets[i]).into(), ty: Some(ty.clone()) }, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: ty.clone() }, Vec::new(), None)));
            let cv = rw.ssa().result(c, 0);
            let s = emit(rw, (arith::SubI { ..Default::default() }, arith::SubI::state(arith::SubIParts { lhs: sizes[i], rhs: cv, result: ty }, Vec::new(), None)));
            new.push(rw.ssa().result(s, 0));
        }
        new.extend(&sizes[n..]);
        { let o_: &[ValueId] = &new; replace_by(rw, op, (vector::CreateMaskOp { ..Default::default() }, vector::CreateMaskOp::state(vector::CreateMaskOpParts { mask_dim_sizes: o_[0..].to_vec(), mask_dim_sizes_ty: Type::Index, result: rt }, Vec::new(), None))) };
        true
    }
}

/// `StridedSliceConstantMaskFolder` (upstream's canonicalization pattern of the name)
pub struct StridedSliceConstantMaskFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StridedSliceConstantMaskFolder {
    const NAME: &'static str = "StridedSliceConstantMaskFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cm) = b.def_of::<vector::ConstantMaskOp<'a>>(b.operand(op, 0)) else { return false };
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let dims = b.dense_array(cm, "mask_dim_sizes");
        let (offsets, sizes) = (b.ints(op, "offsets"), b.ints(op, "sizes"));
        let mut new: Vec<i64> = dims.iter().zip(offsets.iter().zip(&sizes)).map(|(m, (o, s))| 0.max((o + s).min(*m) - o)).collect();
        new.extend(&dims[new.len()..]);
        if new.contains(&0) {
            new = vec![0; dims.len()];
        }
        let rt = b.result_ty(op);
        replace_by(rw, op, (vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&new), ..Default::default() }, vector::ConstantMaskOp::state(vector::ConstantMaskOpParts { result: rt }, Vec::new(), None)));
        true
    }
}

/// `StridedSliceBroadcast` (upstream's canonicalization pattern of the name)
pub struct StridedSliceBroadcast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StridedSliceBroadcast {
    const NAME: &'static str = "StridedSliceBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(bc) = b.def_of::<vector::BroadcastOp<'a>>(b.operand(op, 0)) else { return false };
        let src = b.operand(bc, 0);
        let (ss, ssc) = vshape(b.value_type(src)).unwrap_or_default();
        let rt = b.result_ty(op);
        let Some((ds, _)) = vshape(&rt) else { return false };
        let diff = ds.len() - ss.len();
        let needs = (0..ss.len()).any(|i| ss[i] != 1 && ss[i] != ds[i + diff]);
        let mut source = src;
        if needs {
            let mut offsets: Vec<i64> = b.ints(op, "offsets").into_iter().skip(diff).collect();
            let mut sizes: Vec<i64> = b.ints(op, "sizes").into_iter().skip(diff).collect();
            let st: Vec<i64> = b.ints(op, "strides").into_iter().skip(diff).collect();
            for i in 0..ss.len() {
                if ss[i] == 1 {
                    offsets[i] = 0;
                    sizes[i] = 1;
                }
            }
            let mut shape = ss.clone();
            shape[..sizes.len()].copy_from_slice(&sizes);
            let t = Type::vector(&shape, &ssc, elem(b.value_type(src)).clone());
            rw.set_before(op);
            let o = { let new__ = (vector::ExtractStridedSliceOp { offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&st), ..Default::default() }, vector::ExtractStridedSliceOp::state(vector::ExtractStridedSliceOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), result: t }, Vec::new(), None)); emit(rw, new__) };
            source = rw.ssa().result(o, 0);
        }
        replace_broadcast(rw, op, source, rt)
    }
}

/// `StridedSliceSplat` (upstream's canonicalization pattern of the name)
pub struct StridedSliceSplat;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StridedSliceSplat {
    const NAME: &'static str = "StridedSliceSplat";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(s) = splat_source(b, b.operand(op, 0)) else { return false };
        let rt = b.result_ty(op);
        replace_broadcast(rw, op, s, rt)
    }
}

/// `ContiguousExtractStridedSliceToExtract` (upstream's canonicalization pattern of the name)
pub struct ContiguousExtractStridedSliceToExtract;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ContiguousExtractStridedSliceToExtract {
    const NAME: &'static str = "ContiguousExtractStridedSliceToExtract";

    fn matches(op: &O) -> bool {
        Contains::<vector::ExtractStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let src = b.operand(op, 0);
        let Some((ss, ssc)) = vshape(b.value_type(src)) else { return false };
        if ssc.contains(&true) || ss.is_empty() {
            return false;
        }
        let sizes = b.ints(op, "sizes");
        let mut n = sizes.len();
        while n > 0 && sizes[n - 1] == ss[n - 1] {
            n -= 1;
        }
        if n == 0 || (n == ss.len() && sizes.len() == ss.len()) || sizes[..n].iter().any(|s| *s != 1) {
            return false;
        }
        while n + 1 < sizes.len() && sizes[n] == 1 {
            n += 1;
        }
        let offsets = b.ints(op, "offsets");
        let rt = b.result_ty(op);
        rw.set_before(op);
        let x = vextract(rw, src, &offsets[..n]);
        replace_shape_cast(rw, op, x, rt)
    }
}
