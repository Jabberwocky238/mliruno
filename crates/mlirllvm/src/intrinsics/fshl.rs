//! `llvm.fshl`: a funnel shift, from shifts and a select ([`Expand::funnel`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Fshl;

impl Intrinsic for Fshl {
    fn name(&self) -> &str {
        "llvm.fshl"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.funnel(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Fshl);
    }

    #[test]
    fn shifts_and_a_select() {
        expect("llvm.fshl::shifts_and_a_select", &lower("declare i32 @llvm.fshl.i32(i32, i32, i32)\n\ndefine i32 @t(i32 %a, i32 %b, i32 %c) {\n  %1 = call i32 @llvm.fshl.i32(i32 %a, i32 %b, i32 %c)\n  ret i32 %1\n}\n", &x86_64()), "define i32 @t(i32 %a, i32 %b, i32 %c) {\n  %1 = urem i32 %c, 32\n  %2 = sub i32 32, %1\n  %3 = shl i32 %a, %1\n  %4 = lshr i32 %b, %2\n  %5 = or i32 %3, %4\n  %6 = icmp eq i32 %1, 0\n  %7 = select i1 %6, i32 %a, i32 %5\n  ret i32 %7\n}\n");
    }
}
