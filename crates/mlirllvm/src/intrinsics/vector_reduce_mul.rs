//! `llvm.vector.reduce.mul`: the lanes folded with `mul`, in order.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error};

pub struct VectorReduceMul;

impl Intrinsic for VectorReduceMul {
    fn name(&self) -> &str {
        "llvm.vector.reduce.mul"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::VectorElementType(0)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyVectorInt]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.reduce(0, None, |x, a, b| x.bin(BinOp::Mul, a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VectorReduceMul);
    }

    #[test]
    fn lane_by_lane() {
        expect("llvm.vector.reduce.mul::lane_by_lane", &lower("declare i32 @llvm.vector.reduce.mul.v4i32(<4 x i32>)\n\ndefine i32 @t(<4 x i32> %v) {\n  %1 = call i32 @llvm.vector.reduce.mul.v4i32(<4 x i32> %v)\n  ret i32 %1\n}\n", &x86_64()), "define i32 @t(<4 x i32> %v) {\n  %1 = extractelement <4 x i32> %v, i64 0\n  %2 = extractelement <4 x i32> %v, i64 1\n  %3 = mul i32 %1, %2\n  %4 = extractelement <4 x i32> %v, i64 2\n  %5 = mul i32 %3, %4\n  %6 = extractelement <4 x i32> %v, i64 3\n  %7 = mul i32 %5, %6\n  ret i32 %7\n}\n");
    }

    #[test]
    fn a_scalar_is_an_error() {
        expect("llvm.vector.reduce.mul::a_scalar_is_an_error", &check_err("declare i32 @llvm.vector.reduce.mul.i32(i32)\n"), "@llvm.vector.reduce.mul.i32: its type i32 (i32) is not one of llvm.vector.reduce.mul");
    }
}
