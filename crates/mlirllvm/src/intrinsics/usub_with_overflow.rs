//! `llvm.usub.with.overflow`: the result and whether it overflowed, from ordinary arithmetic
//! ([`Expand::overflow`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct UsubWithOverflow;

impl Intrinsic for UsubWithOverflow {
    fn name(&self) -> &str {
        "llvm.usub.with.overflow"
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
        x.with_overflow("usub")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&UsubWithOverflow);
    }

    #[test]
    fn arithmetic_and_a_compare() {
        expect("llvm.usub.with.overflow::arithmetic_and_a_compare", &lower("declare { i32, i1 } @llvm.usub.with.overflow.i32(i32, i32)\n\ndefine i1 @t(i32 %a, i32 %b) {\n  %1 = call { i32, i1 } @llvm.usub.with.overflow.i32(i32 %a, i32 %b)\n  %2 = extractvalue { i32, i1 } %1, 1\n  ret i1 %2\n}\n", &x86_64()), "define i1 @t(i32 %a, i32 %b) {\n  %1 = sub i32 %a, %b\n  %2 = icmp ult i32 %a, %b\n  %3 = insertvalue { i32, i1 } poison, i32 %1, 0\n  %4 = insertvalue { i32, i1 } %3, i1 %2, 1\n  %5 = extractvalue { i32, i1 } %4, 1\n  ret i1 %5\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.usub.with.overflow::of_a_vector", &lower("declare { <2 x i32>, <2 x i1> } @llvm.usub.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n\ndefine { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = call { <2 x i32>, <2 x i1> } @llvm.usub.with.overflow.v2i32(<2 x i32> %a, <2 x i32> %b)\n  ret { <2 x i32>, <2 x i1> } %1\n}\n", &x86_64()), "define { <2 x i32>, <2 x i1> } @t(<2 x i32> %a, <2 x i32> %b) {\n  %1 = sub <2 x i32> %a, %b\n  %2 = icmp ult <2 x i32> %a, %b\n  %3 = insertvalue { <2 x i32>, <2 x i1> } poison, <2 x i32> %1, 0\n  %4 = insertvalue { <2 x i32>, <2 x i1> } %3, <2 x i1> %2, 1\n  ret { <2 x i32>, <2 x i1> } %4\n}\n");
    }

    #[test]
    fn an_overflow_bit_of_another_shape_is_an_error() {
        expect("llvm.usub.with.overflow::an_overflow_bit_of_another_shape_is_an_error", &check_err("declare { <2 x i32>, i1 } @llvm.usub.with.overflow.v2i32(<2 x i32>, <2 x i32>)\n"), "@llvm.usub.with.overflow.v2i32: its type { <2 x i32>, i1 } (<2 x i32>, <2 x i32>) is not one of llvm.usub.with.overflow");
    }
}
