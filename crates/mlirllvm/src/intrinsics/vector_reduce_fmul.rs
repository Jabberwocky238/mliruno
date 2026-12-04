//! `llvm.vector.reduce.fmul`: the lanes folded with `fmul` from the start value, in order (right
//! whatever `reassoc` says).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error};

pub struct VectorReduceFmul;

impl Intrinsic for VectorReduceFmul {
    fn name(&self) -> &str {
        "llvm.vector.reduce.fmul"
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
        x.reduce(1, Some(start), |x, a, b| x.bin(BinOp::FMul, a, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VectorReduceFmul);
    }

    #[test]
    fn in_order_from_the_start() {
        expect("llvm.vector.reduce.fmul::in_order_from_the_start", &lower("declare float @llvm.vector.reduce.fmul.v4f32(float, <4 x float>)\n\ndefine float @t(<4 x float> %v) {\n  %1 = call float @llvm.vector.reduce.fmul.v4f32(float -0.000000e+00, <4 x float> %v)\n  ret float %1\n}\n", &x86_64()), "define float @t(<4 x float> %v) {\n  %1 = extractelement <4 x float> %v, i64 0\n  %2 = fmul float -0.000000e+00, %1\n  %3 = extractelement <4 x float> %v, i64 1\n  %4 = fmul float %2, %3\n  %5 = extractelement <4 x float> %v, i64 2\n  %6 = fmul float %4, %5\n  %7 = extractelement <4 x float> %v, i64 3\n  %8 = fmul float %6, %7\n  ret float %8\n}\n");
    }
}
