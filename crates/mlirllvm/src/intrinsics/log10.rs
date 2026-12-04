//! `llvm.log10`: libm's `log10` (`log10f` of a `float`, `log10l` of an `x86_fp80` / `fp128`), lane
//! by lane of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Log10;

impl Intrinsic for Log10 {
    fn name(&self) -> &str {
        "llvm.log10"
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
        x.libm("log10", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Log10);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.log10::libm_calls", &lower("declare double @llvm.log10.f64(double)\ndeclare float @llvm.log10.f32(float)\ndeclare <2 x double> @llvm.log10.v2f64(<2 x double>)\ndeclare x86_fp80 @llvm.log10.f80(x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.log10.f64(double %a)\n  %2 = call float @llvm.log10.f32(float %b)\n  %3 = call <2 x double> @llvm.log10.v2f64(<2 x double> %c)\n  %4 = call x86_fp80 @llvm.log10.f80(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @log10(double %a)\n  %2 = call float @log10f(float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = call double @log10(double %3)\n  %5 = insertelement <2 x double> poison, double %4, i64 0\n  %6 = extractelement <2 x double> %c, i64 1\n  %7 = call double @log10(double %6)\n  %8 = insertelement <2 x double> %5, double %7, i64 1\n  %9 = call x86_fp80 @log10l(x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %8, ptr %p, align 16\n  store x86_fp80 %9, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.log10::half_has_no_libm_function", &lower_err("declare half @llvm.log10.f16(half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.log10.f16(half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.log10.f16: log10 of half has no libm function");
    }
}
