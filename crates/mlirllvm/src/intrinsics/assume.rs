//! `llvm.assume`: what the optimizer may take to hold. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Assume;

impl Intrinsic for Assume {
    fn name(&self) -> &str {
        "llvm.assume"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::WriteMem, Prop::InaccessibleMemOnly, Prop::NoUndef(1), Prop::DefaultAttrs]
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
        matches_reference(&Assume);
    }

    #[test]
    fn vanishes() {
        expect("llvm.assume::vanishes", &lower("declare void @llvm.assume(i1)\n\ndefine void @t(ptr %p) {\n  call void @llvm.assume(i1 true)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
