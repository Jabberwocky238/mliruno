//! `llvm.sideeffect`: a side effect the optimizer keeps (an infinite loop's). Nothing is left of
//! it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Sideeffect;

impl Intrinsic for Sideeffect {
    fn name(&self) -> &str {
        "llvm.sideeffect"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::InaccessibleMemOnly, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Sideeffect);
    }

    #[test]
    fn vanishes() {
        expect("llvm.sideeffect::vanishes", &lower("declare void @llvm.sideeffect()\n\ndefine void @t(ptr %p) {\n  call void @llvm.sideeffect()\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
