//! `llvm.asin`: libm's `asin` (`asinf` of a `float`, `asinl` of an `x86_fp80` / `fp128`), lane by
//! lane of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Asin;

impl Intrinsic for Asin {
    fn name(&self) -> &str {
        "llvm.asin"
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
        x.libm("asin", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Asin);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.asin::libm_calls", &lower("declare double @llvm.asin.f64(double)\ndeclare float @llvm.asin.f32(float)\ndeclare <2 x double> @llvm.asin.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.asin.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.asin.f64(double %a)\n  %2 = call float @llvm.asin.f32(float %b)\n  %3 = call <2 x double> @llvm.asin.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.asin.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @asin(double %a)\n  %2 = call float @asinf(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @asin(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @asin(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @asinl(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.asin::half_has_no_libm_function", &lower_err("declare half @llvm.asin.f16(half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.asin.f16(half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.asin.f16: asin of half has no libm function");
    }
}
