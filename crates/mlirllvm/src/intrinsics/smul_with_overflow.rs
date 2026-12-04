//! `llvm.smul.with.overflow`: the result and whether it overflowed, from ordinary arithmetic
//! ([`Expand::overflow`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct SmulWithOverflow;

impl Intrinsic for SmulWithOverflow {
    fn name(&self) -> &str {
        "llvm.smul.with.overflow"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt, Sig::ScalarOrSameVectorWidth(0, Type::I1)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.with_overflow("smul")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&SmulWithOverflow);
    }

    #[test]
    fn arithmetic_and_a_compare() {
        expect("llvm.smul.with.overflow::arithmetic_and_a_compare", &lower("declare { i32, i1 } @llvm.smul.with.overflow.i32(i32, i32)\n\ndefine i1 @t(i32 %a, i32 %b) {\n  %1 = call { i32, i1 } @llvm.smul.with.overflow.i32(i32 %a, i32 %b)\n  %2 = extractvalue { i32, i1 } %1, 1\n  ret i1 %2\n}\n", &x86_64()), "define i1 @t(i32 %a, i32 %b) {\n  %1 = mul i32 %a, %b\n  %2 = icmp ne i32 %a, 0\n  %3 = select i1 %2, i32 %a, i32 1\n  %4 = sdiv i32 %1, %3\n  %5 = icmp ne i32 %4, %b\n  %6 = icmp eq i32 %a, -1\n  %7 = icmp eq i32 %b, -2147483648\n  %8 = and i1 %6, %7\n  %9 = or i1 %5, %8\n  %10 = and i1 %2, %9\n  %11 = insertvalue { i32, i1 } poison, i32 %1, 0\n  %12 = insertvalue { i32, i1 } %11, i1 %10, 1\n  %13 = extractvalue { i32, i1 } %12, 1\n  ret i1 %13\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.smul.with.overflow::of_a_vector", &lower("declare { <2 x i32>, <2 x i1> } @llvm.smul.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n\ndefine { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = call { <2 x i32>, <2 x i1> } @llvm.smul.with.overflow.v2i32(<2 x i32> %a, <2 x i32> %b)\n  ret { <2 x i32>, <2 x i1> } %1\n}\n", &x86_64()), "define { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = mul <2 x i32> %a, %b\n  %2 = icmp ne <2 x i32> %a, splat (i32 0)\n  %3 = select <2 x i1> %2, <2 x i32> %a, <2 x i32> splat (i32 1)\n  %4 = sdiv <2 x i32> %1, %3\n  %5 = icmp ne <2 x i32> %4, %b\n  %6 = icmp eq <2 x i32> %a, splat (i32 -1)\n  %7 = icmp eq <2 x i32> %b, splat (i32 -2147483648)\n  %8 = and <2 x i1> %6, %7\n  %9 = or <2 x i1> %5, %8\n  %10 = and <2 x i1> %2, %9\n  %11 = insertvalue { <2 x i32>, <2 x i1> } poison, <2 x i32> %1, 0\n  %12 = insertvalue { <2 x i32>, <2 x i1> } %11, <2 x i1> %10, 1\n  ret { <2 x i32>, <2 x i1> } %12\n}\n");
    }

    #[test]
    fn an_overflow_bit_of_another_shape_is_an_error() {
        expect("llvm.smul.with.overflow::an_overflow_bit_of_another_shape_is_an_error", &check_err("declare { <2 x i32>, i1 } @llvm.smul.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n"), "@llvm.smul.with.overflow.v2i32: its type { <2 x i32>, i1 } (<2 x i32>, <2 x i32>) is not one of llvm.smul.with.overflow");
    }
}
