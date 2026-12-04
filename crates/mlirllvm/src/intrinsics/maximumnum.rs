//! `llvm.maximumnum`: libm's `fmax` (`fmaxf` of a `float`, `fmaxl` of an `x86_fp80` / `fp128`),
//! lane by lane of a vector.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Maximumnum;

impl Intrinsic for Maximumnum {
    fn name(&self) -> &str {
        "llvm.maximumnum"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyFloat]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::Commutative, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.libm("fmax", false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Maximumnum);
    }

    #[test]
    fn libm_calls() {
        expect("llvm.maximumnum::libm_calls", &lower("declare double @llvm.maximumnum.f64(double, double)\ndeclare float @llvm.maximumnum.f32(float, float)\ndeclare <2 x double> @llvm.maximumnum.v2f64(<2 x double>, <2 x double>)\ndeclare x86_fp80 @llvm.maximumnum.f80(x86_fp80, x86_fp80)\n\ndefine void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @llvm.maximumnum.f64(double %a, double %a)\n  %2 = call float @llvm.maximumnum.f32(float %b, float %b)\n  %3 = call <2 x double> @llvm.maximumnum.v2f64(<2 x double> %c, <2 x double> %c)\n  %4 = call x86_fp80 @llvm.maximumnum.f80(x86_fp80 %d, x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %3, ptr %p, align 16\n  store x86_fp80 %4, ptr %p, align 16\n  ret void\n}\n", &x86_64()), "define void @t(double %a, float %b, <2 x double> %c, x86_fp80 %d, ptr %p) {\n  %1 = call double @fmax(double %a, double %a)\n  %2 = call float @fmaxf(float %b, float %b)\n  %3 = extractelement <2 x double> %c, i64 0\n  %4 = extractelement <2 x double> %c, i64 0\n  %5 = call double @fmax(double %3, double %4)\n  %6 = insertelement <2 x double> poison, double %5, i64 0\n  %7 = extractelement <2 x double> %c, i64 1\n  %8 = extractelement <2 x double> %c, i64 1\n  %9 = call double @fmax(double %7, double %8)\n  %10 = insertelement <2 x double> %6, double %9, i64 1\n  %11 = call x86_fp80 @fmaxl(x86_fp80 %d, x86_fp80 %d)\n  store double %1, ptr %p, align 8\n  store float %2, ptr %p, align 4\n  store <2 x double> %10, ptr %p, align 16\n  store x86_fp80 %11, ptr %p, align 16\n  ret void\n}\n");
    }

    #[test]
    fn half_has_no_libm_function() {
        expect("llvm.maximumnum::half_has_no_libm_function", &lower_err("declare half @llvm.maximumnum.f16(half, half)\n\ndefine half @t(half %a) {\n  %1 = call half @llvm.maximumnum.f16(half %a, half %a)\n  ret half %1\n}\n", &x86_64()), "llvm.maximumnum.f16: fmax of half has no libm function");
    }
}
