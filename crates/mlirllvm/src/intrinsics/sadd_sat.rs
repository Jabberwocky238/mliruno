//! `llvm.sadd.sat`: the result, or the bound it went past ([`Expand::saturate`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct SaddSat;

impl Intrinsic for SaddSat {
    fn name(&self) -> &str {
        "llvm.sadd.sat"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::Commutative, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.saturate("sadd")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&SaddSat);
    }

    #[test]
    fn selects_the_bound() {
        expect("llvm.sadd.sat::selects_the_bound", &lower("declare i8 @llvm.sadd.sat.i8(i8, i8)\n\ndefine i8 @t(i8 %a, i8 %b) {\n  %1 = call i8 @llvm.sadd.sat.i8(i8 %a, i8 %b)\n  ret i8 %1\n}\n", &x86_64()), "define i8 @t(i8 %a, i8 %b) {\n  %1 = add i8 %a, %b\n  %2 = xor i8 %a, %1\n  %3 = xor i8 %b, %1\n  %4 = and i8 %2, %3\n  %5 = icmp slt i8 %4, 0\n  %6 = icmp slt i8 %a, 0\n  %7 = select i1 %6, i8 -128, i8 127\n  %8 = select i1 %5, i8 %7, i8 %1\n  ret i8 %8\n}\n");
    }
}
