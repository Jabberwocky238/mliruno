//! `llvm.abs`: `a <s 0 ? 0 - a : a`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, expand::splat, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error, IPred, Type, Value};

pub struct Abs;

impl Intrinsic for Abs {
    fn name(&self) -> &str {
        "llvm.abs"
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
        let a = x.arg(0);
        let t = x.arg_type(0);
        let zero: Value = splat(&t, 0).into();
        let neg = x.bin(BinOp::Sub, zero.clone(), a.clone());
        let c = x.icmp(IPred::Slt, a.clone(), zero);
        let r = x.select(c, neg, a);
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
        matches_reference(&Abs);
    }

    #[test]
    fn compare_and_select() {
        expect("llvm.abs::compare_and_select", &lower("declare i32 @llvm.abs.i32(i32, i1)\n\ndefine i32 @t(i32 %a) {\n  %1 = call i32 @llvm.abs.i32(i32 %a, i1 false)\n  ret i32 %1\n}\n", &x86_64()), "define i32 @t(i32 %a) {\n  %1 = sub i32 0, %a\n  %2 = icmp slt i32 %a, 0\n  %3 = select i1 %2, i32 %1, i32 %a\n  ret i32 %3\n}\n");
    }

    #[test]
    fn of_a_vector() {
        expect("llvm.abs::of_a_vector", &lower("declare <4 x i16> @llvm.abs.v4i16(<4 x i16>, i1)\n\ndefine <4 x i16> @t(<4 x i16> %a) {\n  %1 = call <4 x i16> @llvm.abs.v4i16(<4 x i16> %a, i1 true)\n  ret <4 x i16> %1\n}\n", &x86_64()), "define <4 x i16> @t(<4 x i16> %a) {\n  %1 = sub <4 x i16> splat (i16 0), %a\n  %2 = icmp slt <4 x i16> %a, splat (i16 0)\n  %3 = select <4 x i1> %2, <4 x i16> %1, <4 x i16> %a\n  ret <4 x i16> %3\n}\n");
    }
}
