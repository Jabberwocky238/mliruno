//! `memref.dim` / `tensor.dim` 的整数范围（MLIR `inferShapedDimOpInterface`）：维的下标范围内各维长度的并，
//! 动态维取 `[0, 有符号最大]`。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::ApInt;
use StaticSingleAssignment;
use mlirformat::dialects::{memref, tensor};

use super::{ConstantIntRanges, Handler, InferIntRange, Table};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    t.add::<memref::DimOp>();
    t.add::<tensor::DimOp>();
}

fn dim(ssa: &StaticSingleAssignment<'_>, source: ValueId, result: Ty, index: Option<ConstantIntRanges>) -> ConstantIntRanges {
    let w = ConstantIntRanges::storage_width(result);
    let zero = ApInt::zero(w);
    let top = ApInt::signed_max(w);
    let any = ConstantIntRanges::from_signed(zero, top);
    let Some(shape) = ssa.value(source).ty().dims() else { return any };
    let rank = shape.len() as i64;
    let (mut lo, mut hi) = (0i64, rank - 1);
    if let Some(d) = index {
        lo = lo.max(d.smin.signed() as i64);
        hi = hi.min(d.smax.signed() as i64);
    }
    let mut out: Option<ConstantIntRanges> = None;
    for i in lo..=hi {
        let n = shape[i as usize];
        let r = if n == i64::MIN { any } else { ConstantIntRanges::constant(ApInt::new(w, i128::from(n))) };
        out = Some(out.map_or(r, |o| o.union(&r)));
    }
    out.unwrap_or(any)
}

impl<'a> InferIntRange<'a> for memref::DimOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![Some(dim(ssa, self.source, ssa.cfg().interners().legacy_type(self.result), args[1]))]
    }
}

impl<'a> InferIntRange<'a> for tensor::DimOp {
    fn infer(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, args: &[Option<ConstantIntRanges>]) -> Vec<Option<ConstantIntRanges>> {
        vec![Some(dim(ssa, self.source, ssa.cfg().interners().legacy_type(self.result), args[1]))]
    }
}
