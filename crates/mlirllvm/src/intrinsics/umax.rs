//! `llvm.umax`: `a >u b ? a : b`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, IPred};

pub struct Umax;

impl Intrinsic for Umax {
    fn name(&self) -> &str {
        "llvm.umax"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let (a, b) = (x.arg(0), x.arg(1));
        let r = x.pick(IPred::Ugt, a, b);
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Umax);
    }

    #[test]
    fn compare_and_select() {
        expect("llvm.umax::compare_and_select", &lower("declare i64 @llvm.umax.i64(i64, i64)\n\ndefine i64 @t(i64 %a, i64 %b) {\n  %1 = call i64 @llvm.umax.i64(i64 %a, i64 %b)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a, i64 %b) {\n  %1 = icmp ugt i64 %a, %b\n  %2 = select i1 %1, i64 %a, i64 %b\n  ret i64 %2\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.umax::of_a_vector", &lower("declare <2 x i8> @llvm.umax.v2i8(<2 x i8>, <2 x i8>)\n\ndefine <2 x i8> @t(<2 x i8> %a, <2 x i8> %b) {\n  %1 = call <2 x i8> @llvm.umax.v2i8(<2 x i8> %a, <2 x i8> %b)\n  ret <2 x i8> %1\n}\n", &x86_64()), "define <2 x i8> @t(<2 x i8> %a, <2 x i8> %b) {\n  %1 = icmp ugt <2 x i8> %a, %b\n  %2 = select <2 x i1> %1, <2 x i8> %a, <2 x i8> %b\n  ret <2 x i8> %2\n}\n");
    }
}
