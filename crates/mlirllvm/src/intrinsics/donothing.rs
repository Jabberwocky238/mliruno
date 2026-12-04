//! `llvm.donothing`: nothing. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Donothing;

impl Intrinsic for Donothing {
    fn name(&self) -> &str {
        "llvm.donothing"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::DefaultAttrs]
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
        matches_reference(&Donothing);
    }

    #[test]
    fn vanishes() {
        expect("llvm.donothing::vanishes", &lower("declare void @llvm.donothing()\n\ndefine void @t(ptr %p) {\n  call void @llvm.donothing()\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
