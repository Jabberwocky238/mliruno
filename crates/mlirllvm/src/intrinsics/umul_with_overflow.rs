//! `llvm.umul.with.overflow`: the result and whether it overflowed, from ordinary arithmetic
//! ([`Expand::overflow`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct UmulWithOverflow;

impl Intrinsic for UmulWithOverflow {
    fn name(&self) -> &str {
        "llvm.umul.with.overflow"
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
        x.with_overflow("umul")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&UmulWithOverflow);
    }

    #[test]
    fn arithmetic_and_a_compare() {
        expect("llvm.umul.with.overflow::arithmetic_and_a_compare", &lower("declare { i32, i1 } @llvm.umul.with.overflow.i32(i32, i32)\n\ndefine i1 @t(i32 %a, i32 %b) {\n  %1 = call { i32, i1 } @llvm.umul.with.overflow.i32(i32 %a, i32 %b)\n  %2 = extractvalue { i32, i1 } %1, 1\n  ret i1 %2\n}\n", &x86_64()), "define i1 @t(i32 %a, i32 %b) {\n  %1 = mul i32 %a, %b\n  %2 = icmp ne i32 %a, 0\n  %3 = select i1 %2, i32 %a, i32 1\n  %4 = udiv i32 %1, %3\n  %5 = icmp ne i32 %4, %b\n  %6 = and i1 %2, %5\n  %7 = insertvalue { i32, i1 } poison, i32 %1, 0\n  %8 = insertvalue { i32, i1 } %7, i1 %6, 1\n  %9 = extractvalue { i32, i1 } %8, 1\n  ret i1 %9\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.umul.with.overflow::of_a_vector", &lower("declare { <2 x i32>, <2 x i1> } @llvm.umul.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n\ndefine { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = call { <2 x i32>, <2 x i1> } @llvm.umul.with.overflow.v2i32(<2 x i32> %a, <2 x i32> %b)\n  ret { <2 x i32>, <2 x i1> } %1\n}\n", &x86_64()), "define { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = mul <2 x i32> %a, %b\n  %2 = icmp ne <2 x i32> %a, splat (i32 0)\n  %3 = select <2 x i1> %2, <2 x i32> %a, <2 x i32> splat (i32 1)\n  %4 = udiv <2 x i32> %1, %3\n  %5 = icmp ne <2 x i32> %4, %b\n  %6 = and <2 x i1> %2, %5\n  %7 = insertvalue { <2 x i32>, <2 x i1> } poison, <2 x i32> %1, 0\n  %8 = insertvalue { <2 x i32>, <2 x i1> } %7, <2 x i1> %6, 1\n  ret { <2 x i32>, <2 x i1> } %8\n}\n");
    }

    #[test]
    fn an_overflow_bit_of_another_shape_is_an_error() {
        expect("llvm.umul.with.overflow::an_overflow_bit_of_another_shape_is_an_error", &check_err("declare { <2 x i32>, i1 } @llvm.umul.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n"), "@llvm.umul.with.overflow.v2i32: its type { <2 x i32>, i1 } (<2 x i32>, <2 x i32>) is not one of llvm.umul.with.overflow");
    }
}
