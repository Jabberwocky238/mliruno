//! `llvm.exp2`: libm's `exp2` (`exp2f` of a `float`, `exp2l` of an `x86_fp80` / `fp128`), lane by
//! lane of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Exp2;

impl Intrinsic for Exp2 {
    fn name(&self) -> &str {
        "llvm.exp2"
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

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.libm("exp2", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Exp2);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.exp2::libm_calls", &lower("declare double @llvm.exp2.f64(double)\ndeclare float @llvm.exp2.f32(float)\ndeclare <2 x double> @llvm.exp2.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.exp2.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.exp2.f64(double %a)\n  %2 = call float @llvm.exp2.f32(float %b)\n  %3 = call <2 x double> @llvm.exp2.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.exp2.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @exp2(double %a)\n  %2 = call float @exp2f(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @exp2(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @exp2(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @exp2l(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.exp2::half_has_no_libm_function", &lower_err("declare half @llvm.exp2.f16(half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.exp2.f16(half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.exp2.f16: exp2 of half has no libm function");
    }
}
