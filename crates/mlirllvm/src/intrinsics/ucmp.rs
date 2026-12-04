//! `llvm.ucmp`: the unsigned three-way compare, -1, 0 or 1: `(a > b) - (a < b)`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, CastOp, Error, IPred};

pub struct Ucmp;

impl Intrinsic for Ucmp {
    fn name(&self) -> &str {
        "llvm.ucmp"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyInt, Sig::Match(1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::Range(0, -1, 2), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let (a, b, ret) = (x.arg(0), x.arg(1), x.ret_type());
        let gt = x.icmp(IPred::Ugt, a.clone(), b.clone());
        let lt = x.icmp(IPred::Ult, a, b);
        let gt = x.cast(CastOp::ZExt, gt, ret.clone());
        let lt = x.cast(CastOp::ZExt, lt, ret);
        let r = x.bin(BinOp::Sub, gt, lt);
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Ucmp);
    }

    #[test]
    fn compares_twice() {
        expect("llvm.ucmp::compares_twice", &lower("declare i8 @llvm.ucmp.i8.i32(i32, i32)\n\ndefine i8 @t(i32 %a, i32 %b) {\n  %1 = call i8 @llvm.ucmp.i8.i32(i32 %a, i32 %b)\n  ret i8 %1\n}\n", &x86_64()), "define i8 @t(i32 %a, i32 %b) {\n  %1 = icmp ugt i32 %a, %b\n  %2 = icmp ult i32 %a, %b\n  %3 = zext i1 %1 to i8\n  %4 = zext i1 %2 to i8\n  %5 = sub i8 %3, %4\n  ret i8 %5\n}\n");
    }
}
