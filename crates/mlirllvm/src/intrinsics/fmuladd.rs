//! `llvm.fmuladd`: `a * b + c`, fused or not: kept, of a scalar `float` / `double`, for a target
//! with a fused multiply-add ([`Legal::fma`]), and of a vector it keeps whole ([`Legal::keeps`]);
//! otherwise an `fmul` and an `fadd`.

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::lir::{Math, Op};
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error, FloatKind, Type};

pub struct Fmuladd;

impl Intrinsic for Fmuladd {
    fn name(&self) -> &str {
        "llvm.fmuladd"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyFloat]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn machine(&self) -> Option<Op> {
        Some(Op::Math(Math::Fma))
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let t = x.ret_type();
        let legal = *x.legal();
        if legal.fma && !legal.soft_float && (matches!(t, Type::Float(FloatKind::Float | FloatKind::Double)) || legal.keeps(&t)) {
            return Ok(Lowering::Keep);
        }
        let (a, b, c) = (x.arg(0), x.arg(1), x.arg(2));
        let m = x.bin(BinOp::FMul, a, b);
        let r = x.bin(BinOp::FAdd, m, c);
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{arm64_neon, arm64, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Fmuladd);
    }

    #[test]
    fn fmul_and_fadd() {
        expect("llvm.fmuladd::fmul_and_fadd", &lower("declare double @llvm.fmuladd.f64(double, double, double)\n\ndefine double @t(double %a, double %b, double %c) {\n  %1 = call double @llvm.fmuladd.f64(double %a, double %b, double %c)\n  ret double %1\n}\n", &x86_64()), "define double @t(double %a, double %b, double %c) {\n  %1 = fmul double %a, %b\n  %2 = fadd double %1, %c\n  ret double %2\n}\n");
    }

    #[test]
    fn kept_with_fma() {
        expect("llvm.fmuladd::kept_with_fma", &lower("declare double @llvm.fmuladd.f64(double, double, double)\n\ndefine double @t(double %a, double %b, double %c) {\n  %1 = call double @llvm.fmuladd.f64(double %a, double %b, double %c)\n  ret double %1\n}\n", &arm64()), "define double @t(double %a, double %b, double %c) {\n  %1 = call double @llvm.fmuladd.f64(double %a, double %b, double %c)\n  ret double %1\n}\n");
    }

    #[test]
    fn a_vector_is_not_kept() {
        expect("llvm.fmuladd::a_vector_is_not_kept", &lower("declare <2 x float> @llvm.fmuladd.v2f32(<2 x float>, <2 x float>, <2 x float>)\n\ndefine <2 x float> @t(<2 x float> %a, <2 x float> %b, <2 x float> %c) {\n  %1 = call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %a, <2 x float> %b, <2 x float> %c)\n  ret <2 x float> %1\n}\n", &arm64()), "define <2 x float> @t(<2 x float> %a, <2 x float> %b, <2 x float> %c) {\n  %1 = fmul <2 x float> %a, %b\n  %2 = fadd <2 x float> %1, %c\n  ret <2 x float> %2\n}\n");
    }

    #[test]
    fn a_kept_vector_is_kept() {
        expect("llvm.fmuladd::a_kept_vector_is_kept", &lower("declare <2 x double> @llvm.fmuladd.v2f64(<2 x double>, <2 x double>, <2 x double>)\n\ndefine <2 x double> @t(<2 x double> %a, <2 x double> %b, <2 x double> %c) {\n  %1 = call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %a, <2 x double> %b, <2 x double> %c)\n  ret <2 x double> %1\n}\n", &arm64_neon()), "define <2 x double> @t(<2 x double> %a, <2 x double> %b, <2 x double> %c) {\n  %1 = call <2 x double> @llvm.fmuladd.v2f64(<2 x double> %a, <2 x double> %b, <2 x double> %c)\n  ret <2 x double> %1\n}\n");
    }
}
