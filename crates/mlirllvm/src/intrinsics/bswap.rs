//! `llvm.bswap`: libgcc's `__bswapdi2` (`__bswapsi2` on a 32-bit target), the operand widened to it
//! ([`Expand::bit_count`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Bswap;

impl Intrinsic for Bswap {
    fn name(&self) -> &str {
        "llvm.bswap"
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
        let r = x.bit_count("bswap", a, zero_poison)?;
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
        matches_reference(&Bswap);
    }

    #[test]
    fn libgcc_of_64_bits() {
        expect("llvm.bswap::libgcc_of_64_bits", &lower("declare i64 @llvm.bswap.i64(i64)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.bswap.i64(i64 %a)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  %1 = call i64 @__bswapdi2(i64 %a)\n  ret i64 %1\n}\n");
    }

    #[test]
    fn narrower_widened() {
        expect("llvm.bswap::narrower_widened", &lower("declare i16 @llvm.bswap.i16(i16)\n\ndefine i16 @t(i16 %a) {\n  %1 = call i16 @llvm.bswap.i16(i16 %a)\n  ret i16 %1\n}\n", &x86_64()), "define i16 @t(i16 %a) {\n  %1 = zext i16 %a to i64\n  %2 = call i64 @__bswapdi2(i64 %1)\n  %3 = lshr i64 %2, 48\n  %4 = trunc i64 %3 to i16\n  ret i16 %4\n}\n");
    }

    #[test]
    fn si2_on_32_bits() {
        expect("llvm.bswap::si2_on_32_bits", &lower("declare i32 @llvm.bswap.i32(i32)\n\ndefine i32 @t(i32 %a) {\n  %1 = call i32 @llvm.bswap.i32(i32 %a)\n  ret i32 %1\n}\n", &riscv32()), "define i32 @t(i32 %a) {\n  %1 = call i32 @__bswapsi2(i32 %a)\n  ret i32 %1\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.bswap::of_a_vector", &lower("declare <2 x i32> @llvm.bswap.v2i32(<2 x i32>)\n\ndefine <2 x i32> @t(<2 x i32> %a) {\n  %1 = call <2 x i32> @llvm.bswap.v2i32(<2 x i32> %a)\n  ret <2 x i32> %1\n}\n", &x86_64()), "define <2 x i32> @t(<2 x i32> %a) {\n  %1 = extractelement <2 x i32> %a, i64 0\n  %2 = zext i32 %1 to i64\n  %3 = call i64 @__bswapdi2(i64 %2)\n  %4 = lshr i64 %3, 32\n  %5 = trunc i64 %4 to i32\n  %6 = insertelement <2 x i32> poison, i32 %5, i64 0\n  %7 = extractelement <2 x i32> %a, i64 1\n  %8 = zext i32 %7 to i64\n  %9 = call i64 @__bswapdi2(i64 %8)\n  %10 = lshr i64 %9, 32\n  %11 = trunc i64 %10 to i32\n  %12 = insertelement <2 x i32> %6, i32 %11, i64 1\n  ret <2 x i32> %12\n}\n");
    }

    #[test]
    fn wider_than_64_bits_is_an_error() {
        expect("llvm.bswap::wider_than_64_bits_is_an_error", &lower_err("declare i128 @llvm.bswap.i128(i128)\n\ndefine i128 @t(i128 %a) {\n  %1 = call i128 @llvm.bswap.i128(i128 %a)\n  ret i128 %1\n}\n", &x86_64()), "llvm.bswap.i128: bswap of i128");
    }
}
