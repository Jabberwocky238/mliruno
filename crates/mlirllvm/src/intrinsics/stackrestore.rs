//! `llvm.stackrestore`: the stack pointer set back; each backend selects it.

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::lir::{Op};
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::Error;

pub struct Stackrestore;

impl Intrinsic for Stackrestore {
    fn name(&self) -> &str {
        "llvm.stackrestore"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::DefaultAttrs]
    }

    fn machine(&self) -> Option<Op> {
        Some(Op::StackRestore)
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Keep)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Stackrestore);
    }

    #[test]
    fn is_kept() {
        expect("llvm.stackrestore::is_kept", &lower("declare void @llvm.stackrestore.p0(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.stackrestore.p0(ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  call void @llvm.stackrestore.p0(ptr %p)\n  ret void\n}\n");
    }
}
