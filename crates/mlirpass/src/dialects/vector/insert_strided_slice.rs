//! `vector.insert_strided_slice`: its fold (upstream `InsertStridedSliceOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, OpId, Scalar, SSA};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::InsertStridedSliceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::InsertStridedSlice)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::InsertStridedSliceOp<'a> {
    type Patterns = (FoldInsertStridedSliceSplat, (FoldInsertStridedSliceOfExtract, (InsertStridedSliceConstantFolder, ())));
}

// ---- canonicalization patterns ----

/// `FoldInsertStridedSliceSplat` (upstream's canonicalization pattern of the name)
pub struct FoldInsertStridedSliceSplat;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldInsertStridedSliceSplat {
    const NAME: &'static str = "FoldInsertStridedSliceSplat";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let dst = b.operand(op, 1);
        let Some(s) = splat_source(b, b.operand(op, 0)) else { return false };
        if splat_source(b, dst) != Some(s) {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }
}

/// `FoldInsertStridedSliceOfExtract` (upstream's canonicalization pattern of the name)
pub struct FoldInsertStridedSliceOfExtract;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for FoldInsertStridedSliceOfExtract {
    const NAME: &'static str = "FoldInsertStridedSliceOfExtract";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(es) = b.def_of::<vector::ExtractStridedSliceOp<'a>>(b.operand(op, 0)) else { return false };
        let dst = b.operand(op, 1);
        if b.operand(es, 0) != dst || b.prop(es, "strides") != b.prop(op, "strides") || b.prop(es, "offsets") != b.prop(op, "offsets") {
            return false;
        }
        rw.replace_op(op, &[dst]);
        true
    }
}

/// `InsertStridedSliceConstantFolder` (upstream's canonicalization pattern of the name)
pub struct InsertStridedSliceConstantFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for InsertStridedSliceConstantFolder {
    const NAME: &'static str = "InsertStridedSliceConstantFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::InsertStridedSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (src, dst) = (b.operand(op, 0), b.operand(op, 1));
        let (Some(da), Some(sa)) = (b.constant_of(dst), b.constant_of(src)) else { return false };
        let dt = b.value_type(dst).clone();
        let Some((ds, dsc)) = vshape(&dt) else { return false };
        if dsc.contains(&true) {
            return false;
        }
        let dn: i64 = ds.iter().product();
        if dn > 256 && b.uses(dst).len() != 1 {
            return false;
        }
        if da.is_poison() || sa.is_poison() || b.ints(op, "strides").iter().any(|s| *s != 1) {
            return false;
        }
        let (Ok(dc), Ok(sc)) = (Const::try_from(&da), Const::try_from(&sa)) else { return false };
        let Some((ss, _)) = vshape(b.value_type(src)) else { return false };
        let rank_diff = ds.len() - ss.len();
        let offsets = b.ints(op, "offsets");
        let dst_st = strides(&ds);
        let mut values: Vec<Scalar> = (0..dn as usize).map(|i| dc.values[if dc.is_splat() { 0 } else { i }]).collect();
        let sn: i64 = ss.iter().product();
        let mut pos = offsets.clone();
        let mut k = 0usize;
        loop {
            values[linearize(&pos, &dst_st) as usize] = sc.values[if sc.is_splat() { 0 } else { k }];
            k += 1;
            if k as i64 >= sn {
                break;
            }
            let mut d = pos.len();
            loop {
                if d == rank_diff {
                    break;
                }
                d -= 1;
                pos[d] += 1;
                if pos[d] < ss[d - rank_diff] + offsets[d] {
                    break;
                }
                pos[d] = offsets[d];
            }
        }
        let c: Attribute = Const { ty: dt.clone(), values, elements: true }.into();
        replace_by(rw, op, (arith::Constant { value: c, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: dt }, Vec::new(), None)));
        true
    }
}
