//! `llvm.vector.reduce.smax`: the lanes folded with `llvm.smax`'s compare and select, in order.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, IPred};

pub struct VectorReduceSmax;

impl Intrinsic for VectorReduceSmax {
    fn name(&self) -> &str {
        "llvm.vector.reduce.smax"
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
        x.reduce(0, None, |x, a, b| x.pick(IPred::Sgt, a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VectorReduceSmax);
    }

    #[test]
    fn lane_by_lane() {
        expect("llvm.vector.reduce.smax::lane_by_lane", &lower("declare i32 @llvm.vector.reduce.smax.v4i32(<4 x i32>)\n\ndefine i32 @t(<4 x i32> %v) {\n  %1 = call i32 @llvm.vector.reduce.smax.v4i32(<4 x i32> %v)\n  ret i32 %1\n}\n", &x86_64()), "define i32 @t(<4 x i32> %v) {\n  %1 = extractelement <4 x i32> %v, i64 0\n  %2 = extractelement <4 x i32> %v, i64 1\n  %3 = icmp sgt i32 %1, %2\n  %4 = select i1 %3, i32 %1, i32 %2\n  %5 = extractelement <4 x i32> %v, i64 2\n  %6 = icmp sgt i32 %4, %5\n  %7 = select i1 %6, i32 %4, i32 %5\n  %8 = extractelement <4 x i32> %v, i64 3\n  %9 = icmp sgt i32 %7, %8\n  %10 = select i1 %9, i32 %7, i32 %8\n  ret i32 %10\n}\n");
    }

    #[test]
    fn a_scalar_is_an_error() {
        expect("llvm.vector.reduce.smax::a_scalar_is_an_error", &check_err("declare i32 @llvm.vector.reduce.smax.i32(i32)\n"), "@llvm.vector.reduce.smax.i32: its type i32 (i32) is not one of llvm.vector.reduce.smax");
    }
}
