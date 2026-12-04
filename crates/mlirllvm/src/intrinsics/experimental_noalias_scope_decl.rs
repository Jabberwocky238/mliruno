//! `llvm.experimental.noalias.scope.decl`: where a `noalias` scope starts. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct ExperimentalNoaliasScopeDecl;

impl Intrinsic for ExperimentalNoaliasScopeDecl {
    fn name(&self) -> &str {
        "llvm.experimental.noalias.scope.decl"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::Metadata)]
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
        matches_reference(&ExperimentalNoaliasScopeDecl);
    }

    #[test]
    fn vanishes() {
        expect("llvm.experimental.noalias.scope.decl::vanishes", &lower("declare void @llvm.experimental.noalias.scope.decl(metadata)\n\ndefine void @t(ptr %p) {\n  call void @llvm.experimental.noalias.scope.decl(metadata !1)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
