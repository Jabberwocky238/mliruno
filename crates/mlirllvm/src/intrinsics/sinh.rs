//! `llvm.sinh`: libm's `sinh` (`sinhf` of a `float`, `sinhl` of an `x86_fp80` / `fp128`), lane by
//! lane of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Sinh;

impl Intrinsic for Sinh {
    fn name(&self) -> &str {
        "llvm.sinh"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyFloat]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.libm("sinh", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Sinh);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.sinh::libm_calls", &lower("declare double @llvm.sinh.f64(double)\ndeclare float @llvm.sinh.f32(float)\ndeclare <2 x double> @llvm.sinh.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.sinh.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.sinh.f64(double %a)\n  %2 = call float @llvm.sinh.f32(float %b)\n  %3 = call <2 x double> @llvm.sinh.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.sinh.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @sinh(double %a)\n  %2 = call float @sinhf(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @sinh(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @sinh(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @sinhl(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.sinh::half_has_no_libm_function", &lower_err("declare half @llvm.sinh.f16(half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.sinh.f16(half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.sinh.f16: sinh of half has no libm function");
    }
}
