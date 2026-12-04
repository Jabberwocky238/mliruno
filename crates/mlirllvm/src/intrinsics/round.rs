//! `llvm.round`: libm's `round` (`roundf` of a `float`, `roundl` of an `x86_fp80` / `fp128`), lane
//! by lane of a vector; kept, of a scalar `float` / `double`, for a target with the instruction
//! ([`Legal::hw_math`]).

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::lir::{Math, Op};
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::Error;

pub struct Round;

impl Intrinsic for Round {
    fn name(&self) -> &str {
        "llvm.round"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyFloat]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn machine(&self) -> Option<Op> {
        Some(Op::Math(Math::Round))
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.libm("round", true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{arm64, expect, lower, lower_err, matches_reference, riscv32, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Round);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.round::libm_calls", &lower("declare double @llvm.round.f64(double)\ndeclare float @llvm.round.f32(float)\ndeclare <2 x double> @llvm.round.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.round.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.round.f64(double %a)\n  %2 = call float @llvm.round.f32(float %b)\n  %3 = call <2 x double> @llvm.round.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.round.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @round(double %a)\n  %2 = call float @roundf(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @round(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @round(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @roundl(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.round::half_has_no_libm_function", &lower_err("declare half @llvm.round.f16(half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.round.f16(half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.round.f16: round of half has no libm function");
    }

    #[test]
    fn kept_with_hardware_math() {
        expect("llvm.round::kept_with_hardware_math", &lower("declare double @llvm.round.f64(double)\ndeclare float @llvm.round.f32(float)\ndeclare <2 x double> @llvm.round.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.round.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.round.f64(double %a)\n  %2 = call float @llvm.round.f32(float %b)\n  %3 = call <2 x double> @llvm.round.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.round.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &arm64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.round.f64(double %a)\n  %2 = call float @llvm.round.f32(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @round(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @round(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @roundl(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn soft_float_calls_libm() {
        expect("llvm.round::soft_float_calls_libm", &lower("declare double @llvm.round.f64(double)\n\ndefine double @t(double %a) {\n  %1 = call double @llvm.round.f64(double %a)\n  ret double %1\n}\n", &riscv32()), "define double @t(double %a) {\n  %1 = call double @round(double %a)\n  ret double %1\n}\n");
    }
}
