//! `llvm.ctpop`: libgcc's `__popcountdi2` (`__popcountsi2` on a 32-bit target), the operand widened
//! to it ([`Expand::bit_count`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Ctpop;

impl Intrinsic for Ctpop {
    fn name(&self) -> &str {
        "llvm.ctpop"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let zero_poison = false;
        let a = x.arg(0);
        let r = x.bit_count("ctpop", a, zero_poison)?;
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
        matches_reference(&Ctpop);
    }

    #[test]
    fn libgcc_of_64_bits() {
        expect("llvm.ctpop::libgcc_of_64_bits", &lower("declare i64 @llvm.ctpop.i64(i64)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.ctpop.i64(i64 %a)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i32 @__popcountdi2(i64 %a)\n  %2 = zext i32 %1 to i64\n  ret i64 %2\n}\n");
    }

    #[test]
    fn narrower_widened() {
        expect("llvm.ctpop::narrower_widened", &lower("declare i16 @llvm.ctpop.i16(i16)\n\ndefine i16 @t(i16 %a) {\n  %1 = call i16 @llvm.ctpop.i16(i16 %a)\n  ret i16 %1\n}\n", &x86_64()), "define i16 @t(i16 %a) {\n  %1 = zext i16 %a to i64\n  %2 = call i32 @__popcountdi2(i64 %1)\n  %3 = trunc i32 %2 to i16\n  ret i16 %3\n}\n");
    }

    #[test]
    fn si2_on_32_bits() {
        expect("llvm.ctpop::si2_on_32_bits", &lower("declare i32 @llvm.ctpop.i32(i32)\n\ndefine i32 @t(i32 %a) {\n  %1 = call i32 @llvm.ctpop.i32(i32 %a)\n  ret i32 %1\n}\n", &riscv32()), "define i32 @t(i32 %a) {\n  %1 = call i32 @__popcountsi2(i32 %a)\n  ret i32 %1\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.ctpop::of_a_vector", &lower("declare <2 x i32> @llvm.ctpop.v2i32(<2 x i32>)\n\ndefine <2 x i32> @t(<2 x i32> %a) {\n  %1 = call <2 x i32> @llvm.ctpop.v2i32(<2 x i32> %a)\n  ret <2 x i32> %1\n}\n", &x86_64()), "define <2 x i32> @t(<2 x i32> %a) {\n  %1 = extractelement <2 x i32> %a, i64 0\n  %2 = zext i32 %1 to i64\n  %3 = call i32 @__popcountdi2(i64 %2)\n  %4 = insertelement <2 x i32> poison, i32 %3, i64 0\n  %5 = extractelement <2 x i32> %a, i64 1\n  %6 = zext i32 %5 to i64\n  %7 = call i32 @__popcountdi2(i64 %6)\n  %8 = insertelement <2 x i32> %4, i32 %7, i64 1\n  ret <2 x i32> %8\n}\n");
    }

    #[test]
    fn wider_than_64_bits_is_an_error() {
        expect("llvm.ctpop::wider_than_64_bits_is_an_error", &lower_err("declare i128 @llvm.ctpop.i128(i128)\n\ndefine i128 @t(i128 %a) {\n  %1 = call i128 @llvm.ctpop.i128(i128 %a)\n  ret i128 %1\n}\n", &x86_64()), "llvm.ctpop.i128: ctpop of i128");
    }
}
