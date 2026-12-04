//! `llvm.ctlz`: libgcc's `__clzdi2` (`__clzsi2` on a 32-bit target), the operand widened to it
//! ([`Expand::bit_count`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Ctlz;

impl Intrinsic for Ctlz {
    fn name(&self) -> &str {
        "llvm.ctlz"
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
        let r = x.bit_count("ctlz", a, zero_poison)?;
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
        matches_reference(&Ctlz);
    }

    #[test]
    fn libgcc_of_64_bits() {
        expect("llvm.ctlz::libgcc_of_64_bits", &lower("declare i64 @llvm.ctlz.i64(i64, i1)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.ctlz.i64(i64 %a, i1 false)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i32 @__clzdi2(i64 %a)\n  %2 = icmp eq i64 %a, 0\n  %3 = select i1 %2, i32 64, i32 %1\n  %4 = zext i32 %3 to i64\n  ret i64 %4\n}\n");
    }

    #[test]
    fn narrower_widened() {
        expect("llvm.ctlz::narrower_widened", &lower("declare i16 @llvm.ctlz.i16(i16, i1)\n\ndefine i16 @t(i16 %a) {\n  %1 = call i16 @llvm.ctlz.i16(i16 %a, i1 false)\n  ret i16 %1\n}\n", &x86_64()), "define i16 @t(i16 %a) {\n  %1 = zext i16 %a to i64\n  %2 = call i32 @__clzdi2(i64 %1)\n  %3 = sub i32 %2, 48\n  %4 = icmp eq i16 %a, 0\n  %5 = select i1 %4, i32 16, i32 %3\n  %6 = trunc i32 %5 to i16\n  ret i16 %6\n}\n");
    }

    #[test]
    fn si2_on_32_bits() {
        expect("llvm.ctlz::si2_on_32_bits", &lower("declare i32 @llvm.ctlz.i32(i32, i1)\n\ndefine i32 @t(i32 %a) {\n  %1 = call i32 @llvm.ctlz.i32(i32 %a, i1 false)\n  ret i32 %1\n}\n", &riscv32()), "define i32 @t(i32 %a) {\n  %1 = call i32 @__clzsi2(i32 %a)\n  %2 = icmp eq i32 %a, 0\n  %3 = select i1 %2, i32 32, i32 %1\n  ret i32 %3\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.ctlz::of_a_vector", &lower("declare <2 x i32> @llvm.ctlz.v2i32(<2 x i32>, i1)\n\ndefine <2 x i32> @t(<2 x i32> %a) {\n  %1 = call <2 x i32> @llvm.ctlz.v2i32(<2 x i32> %a, i1 false)\n  ret <2 x i32> %1\n}\n", &x86_64()), "define <2 x i32> @t(<2 x i32> %a) {\n  %1 = extractelement <2 x i32> %a, i64 0\n  %2 = zext i32 %1 to i64\n  %3 = call i32 @__clzdi2(i64 %2)\n  %4 = sub i32 %3, 32\n  %5 = icmp eq i32 %1, 0\n  %6 = select i1 %5, i32 32, i32 %4\n  %7 = insertelement <2 x i32> poison, i32 %6, i64 0\n  %8 = extractelement <2 x i32> %a, i64 1\n  %9 = zext i32 %8 to i64\n  %10 = call i32 @__clzdi2(i64 %9)\n  %11 = sub i32 %10, 32\n  %12 = icmp eq i32 %8, 0\n  %13 = select i1 %12, i32 32, i32 %11\n  %14 = insertelement <2 x i32> %7, i32 %13, i64 1\n  ret <2 x i32> %14\n}\n");
    }

    #[test]
    fn wider_than_64_bits_is_an_error() {
        expect("llvm.ctlz::wider_than_64_bits_is_an_error", &lower_err("declare i128 @llvm.ctlz.i128(i128, i1)\n\ndefine i128 @t(i128 %a) {\n  %1 = call i128 @llvm.ctlz.i128(i128 %a, i1 false)\n  ret i128 %1\n}\n", &x86_64()), "llvm.ctlz.i128: ctlz of i128");
    }

    #[test]
    fn zero_is_poison() {
        expect("llvm.ctlz::zero_is_poison", &lower("declare i64 @llvm.ctlz.i64(i64, i1)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.ctlz.i64(i64 %a, i1 true)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i32 @__clzdi2(i64 %a)\n  %2 = zext i32 %1 to i64\n  ret i64 %2\n}\n");
    }
}
