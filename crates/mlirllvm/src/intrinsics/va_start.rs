//! `llvm.va_start`: a `va_list` set to the variadic arguments; each backend selects it.

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::LegalOp as Op;
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::Error;

pub struct VaStart;

impl Intrinsic for VaStart {
    fn name(&self) -> &str {
        "llvm.va_start"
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
        Some(Op::VaStart)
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
        matches_reference(&VaStart);
    }

    #[test]
    fn is_kept() {
        expect("llvm.va_start::is_kept", &lower("declare void @llvm.va_start.p0(ptr)\n\ndefine void @t(ptr %p, ...) {\n  call void @llvm.va_start.p0(ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p, ...) {\n  call void @llvm.va_start.p0(ptr %p)\n  ret void\n}\n");
    }

    #[test]
    fn older_unsuffixed_name() {
        expect("llvm.va_start::older_unsuffixed_name", &checked("declare void @llvm.va_start(ptr)\n\ndefine void @t(ptr %p, ...) {\n  call void @llvm.va_start(ptr %p)\n  ret void\n}\n"), "define void @t(ptr %p, ...) {\n  call void @llvm.va_start.p0(ptr %p)\n  ret void\n}\n\ndeclare void @llvm.va_start.p0(ptr) #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn }\n");
    }
}
