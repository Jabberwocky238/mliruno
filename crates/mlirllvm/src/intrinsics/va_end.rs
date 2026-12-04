//! `llvm.va_end`: the end of a `va_list`'s use; nothing on the targets here. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::Error;

pub struct VaEnd;

impl Intrinsic for VaEnd {
    fn name(&self) -> &str {
        "llvm.va_end"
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

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{checked, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VaEnd);
    }

    #[test]
    fn vanishes() {
        expect("llvm.va_end::vanishes", &lower("declare void @llvm.va_end.p0(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.va_end.p0(ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }

    #[test]
    fn older_unsuffixed_name() {
        expect("llvm.va_end::older_unsuffixed_name", &checked("declare void @llvm.va_end(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.va_end(ptr %p)\n  ret void\n}\n"), "define void @t(ptr %p) {\n  call void @llvm.va_end.p0(ptr %p)\n  ret void\n}\n\ndeclare void @llvm.va_end.p0(ptr) #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn }\n");
    }
}
