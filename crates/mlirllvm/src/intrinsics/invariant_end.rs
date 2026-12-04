//! `llvm.invariant.end`: where memory stops being invariant. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct InvariantEnd;

impl Intrinsic for InvariantEnd {
    fn name(&self) -> &str {
        "llvm.invariant.end"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR), Sig::Fixed(Type::I64), Sig::AnyPtr]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::NoCapture(3), Prop::ImmArg(2), Prop::DefaultAttrs]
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
        matches_reference(&InvariantEnd);
    }

    #[test]
    fn vanishes() {
        expect("llvm.invariant.end::vanishes", &lower("declare void @llvm.invariant.end.p0(ptr, i64, ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.invariant.end.p0(ptr null, i64 4, ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
