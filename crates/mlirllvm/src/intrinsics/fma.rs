//! `llvm.fma`: libm's `fma` (`fmaf` of a `float`, `fmal` of an `x86_fp80` / `fp128`), lane by lane
//! of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Fma;

impl Intrinsic for Fma {
    fn name(&self) -> &str {
        "llvm.fma"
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

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.libm("fma", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Fma);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.fma::libm_calls", &lower("declare double @llvm.fma.f64(double, double, double)\ndeclare float @llvm.fma.f32(float, float, float)\ndeclare <2 x double> @llvm.fma.v2f64(<2 x double>, <2 x double>, <2 x double>)\ndeclare x86_fp80 @llvm.fma.f80(x86_fp80, x86_fp80, x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.fma.f64(double %a, double %a, double %a)\n  %2 = call float @llvm.fma.f32(float %b, float %b, float %b)\n  %3 = call <2 x double> @llvm.fma.v2f64(<2 x double> %c, <2 x double> %c, <2 x double> %c)\n  %4 = call x86_fp80 @llvm.fma.f80(x86_fp80 %d, x86_fp80 %d, x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @fma(double %a, double %a, double %a)\n  %2 = call float @fmaf(float %b, float %b, float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = extractelement <2 x double> %c, i64 0\n  %5 = extractelement <2 x double> %c, i64 0\n  %6 = call double @fma(double %3, double %4, double %5)\n  %7 = insertelement <2 x double> poison, double %6, i64 0\n  %8 = extractelement <2 x double> %c, i64 1\n  %9 = extractelement <2 x double> %c, i64 1\n  %10 = extractelement <2 x double> %c, i64 1\n  %11 = call double @fma(double %8, double %9, double %10)\n  %12 = insertelement <2 x double> %7, double %11, i64 1\n  %13 = call x86_fp80 @fmal(x86_fp80 %d, x86_fp80 %d, x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %12, ptr %p, align 16\n  store x86_fp80 %13, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.fma::half_has_no_libm_function", &lower_err("declare half @llvm.fma.f16(half, half, half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.fma.f16(half %a, half %a, half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.fma.f16: fma of half has no libm function");
    }
}
