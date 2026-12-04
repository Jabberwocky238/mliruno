//! `llvm.usub.sat`: the result, or the bound it went past ([`Expand::saturate`]).

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct UsubSat;

impl Intrinsic for UsubSat {
    fn name(&self) -> &str {
        "llvm.usub.sat"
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
        x.saturate("usub")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&UsubSat);
    }

    #[test]
    fn selects_the_bound() {
        expect("llvm.usub.sat::selects_the_bound", &lower("declare i8 @llvm.usub.sat.i8(i8, i8)\n\ndefine i8 @t(i8 %a, i8 %b) {\n  %1 = call i8 @llvm.usub.sat.i8(i8 %a, i8 %b)\n  ret i8 %1\n}\n", &x86_64()), "define i8 @t(i8 %a, i8 %b) {\n  %1 = sub i8 %a, %b\n  %2 = icmp ult i8 %a, %b\n  %3 = select i1 %2, i8 0, i8 %1\n  ret i8 %3\n}\n");
    }
}
