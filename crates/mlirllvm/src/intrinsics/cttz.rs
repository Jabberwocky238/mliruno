//! `llvm.cttz`: libgcc's `__ctzdi2` (`__ctzsi2` on a 32-bit target), the operand widened to it
//! ([`Expand::bit_count`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Cttz;

impl Intrinsic for Cttz {
    fn name(&self) -> &str {
        "llvm.cttz"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::ImmArg(2), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let zero_poison = x.arg_int(1).is_some_and(|v| v != 0);
        let a = x.arg(0);
        let r = x.bit_count("cttz", a, zero_poison)?;
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, lower_err, matches_reference, riscv32, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Cttz);
    }

    #[test]
    fn libgcc_of_64_bits() {
        expect("llvm.cttz::libgcc_of_64_bits", &lower("declare i64 @llvm.cttz.i64(i64, i1)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.cttz.i64(i64 %a, i1 false)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i32 @__ctzdi2(i64 %a)\n  %2 = icmp eq i64 %a, 0\n  %3 = select i1 %2, i32 64, i32 %1\n  %4 = zext i32 %3 to i64\n  ret i64 %4\n}\n");
    }

    #[test]
    fn narrower_widened() {
        expect("llvm.cttz::narrower_widened", &lower("declare i16 @llvm.cttz.i16(i16, i1)\n\ndefine i16 @t(i16 %a) {\n  %1 = call i16 @llvm.cttz.i16(i16 %a, i1 false)\n  ret i16 %1\n}\n", &x86_64()), "define i16 @t(i16 %a) {\n  %1 = zext i16 %a to i64\n  %2 = or i64 %1, 65536\n  %3 = call i32 @__ctzdi2(i64 %2)\n  %4 = trunc i32 %3 to i16\n  ret i16 %4\n}\n");
    }

    #[test]
    fn si2_on_32_bits() {
        expect("llvm.cttz::si2_on_32_bits", &lower("declare i32 @llvm.cttz.i32(i32, i1)\n\ndefine i32 @t(i32 %a) {\n  %1 = call i32 @llvm.cttz.i32(i32 %a, i1 false)\n  ret i32 %1\n}\n", &riscv32()), "define i32 @t(i32 %a) {\n  %1 = call i32 @__ctzsi2(i32 %a)\n  %2 = icmp eq i32 %a, 0\n  %3 = select i1 %2, i32 32, i32 %1\n  ret i32 %3\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.cttz::of_a_vector", &lower("declare <2 x i32> @llvm.cttz.v2i32(<2 x i32>, i1)\n\ndefine <2 x i32> @t(<2 x i32> %a) {\n  %1 = call <2 x i32> @llvm.cttz.v2i32(<2 x i32> %a, i1 false)\n  ret <2 x i32> %1\n}\n", &x86_64()), "define <2 x i32> @t(<2 x i32> %a) {\n  %1 = extractelement <2 x i32> %a, i64 0\n  %2 = zext i32 %1 to i64\n  %3 = or i64 %2, 4294967296\n  %4 = call i32 @__ctzdi2(i64 %3)\n  %5 = insertelement <2 x i32> poison, i32 %4, i64 0\n  %6 = extractelement <2 x i32> %a, i64 1\n  %7 = zext i32 %6 to i64\n  %8 = or i64 %7, 4294967296\n  %9 = call i32 @__ctzdi2(i64 %8)\n  %10 = insertelement <2 x i32> %5, i32 %9, i64 1\n  ret <2 x i32> %10\n}\n");
    }

    #[test]
    fn wider_than_64_bits_is_an_error() {
        expect("llvm.cttz::wider_than_64_bits_is_an_error", &lower_err("declare i128 @llvm.cttz.i128(i128, i1)\n\ndefine i128 @t(i128 %a) {\n  %1 = call i128 @llvm.cttz.i128(i128 %a, i1 false)\n  ret i128 %1\n}\n", &x86_64()), "llvm.cttz.i128: cttz of i128");
    }

    #[test]
    fn zero_is_poison() {
        expect("llvm.cttz::zero_is_poison", &lower("declare i64 @llvm.cttz.i64(i64, i1)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.cttz.i64(i64 %a, i1 true)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i32 @__ctzdi2(i64 %a)\n  %2 = zext i32 %1 to i64\n  ret i64 %2\n}\n");
    }
}
