//! `llvm.stacksave`: the stack pointer; each backend selects it.

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::LegalOp as Op;
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::Error;

pub struct Stacksave;

impl Intrinsic for Stacksave {
    fn name(&self) -> &str {
        "llvm.stacksave"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::DefaultAttrs]
    }

    fn machine(&self) -> Option<Op> {
        Some(Op::StackSave)
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Keep)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{checked, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Stacksave);
    }

    #[test]
    fn is_kept() {
        expect("llvm.stacksave::is_kept", &lower("declare ptr @llvm.stacksave.p0()\n\ndefine ptr @t() {\n  %1 = call ptr @llvm.stacksave.p0()\n  ret ptr %1\n}\n", &x86_64()), "define ptr @t() {\n  %1 = call ptr @llvm.stacksave.p0()\n  ret ptr %1\n}\n");
    }

    #[test]
    fn older_unsuffixed_name() {
        expect("llvm.stacksave::older_unsuffixed_name", &checked("declare ptr @llvm.stacksave()\n\ndefine ptr @t() {\n  %1 = call ptr @llvm.stacksave()\n  ret ptr %1\n}\n"), "define ptr @t() {\n  %1 = call ptr @llvm.stacksave.p0()\n  ret ptr %1\n}\n\ndeclare ptr @llvm.stacksave.p0() #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn }\n");
    }
}
