//! `llvm.vector.reduce.fadd`: the lanes folded with `fadd` from the start value, in order (right
//! whatever `reassoc` says).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error};

pub struct VectorReduceFadd;

impl Intrinsic for VectorReduceFadd {
    fn name(&self) -> &str {
        "llvm.vector.reduce.fadd"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::VectorElementType(0)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::VectorElementType(0), Sig::AnyVectorFloat]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let start = x.arg(0);
        x.reduce(1, Some(start), |x, a, b| x.bin(BinOp::FAdd, a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VectorReduceFadd);
    }

    #[test]
    fn in_order_from_the_start() {
        expect("llvm.vector.reduce.fadd::in_order_from_the_start", &lower("declare float @llvm.vector.reduce.fadd.v4f32(float, <4 x float>)\n\ndefine float @t(<4 x float> %v) {\n  %1 = call float @llvm.vector.reduce.fadd.v4f32(float -0.000000e+00, <4 x float> %v)\n  ret float %1\n}\n", &x86_64()), "define float @t(<4 x float> %v) {\n  %1 = extractelement <4 x float> %v, i64 0\n  %2 = fadd float -0.000000e+00, %1\n  %3 = extractelement <4 x float> %v, i64 1\n  %4 = fadd float %2, %3\n  %5 = extractelement <4 x float> %v, i64 2\n  %6 = fadd float %4, %5\n  %7 = extractelement <4 x float> %v, i64 3\n  %8 = fadd float %6, %7\n  ret float %8\n}\n");
    }
}
