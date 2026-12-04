//! `llvm.invariant.start`: where memory starts being invariant; its result (what
//! `llvm.invariant.end` takes) is `poison`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Constant, Error, Type};

pub struct InvariantStart;

impl Intrinsic for InvariantStart {
    fn name(&self) -> &str {
        "llvm.invariant.start"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I64), Sig::AnyPtr]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::NoCapture(2), Prop::ImmArg(1), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.replace(Constant::poison(Type::PTR).into());
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&InvariantStart);
    }

    #[test]
    fn vanishes_with_its_end() {
        expect("llvm.invariant.start::vanishes_with_its_end", &lower("declare ptr @llvm.invariant.start.p0(i64, ptr)\ndeclare void @llvm.invariant.end.p0(ptr, i64, ptr)\n\ndefine void @t(ptr %p) {\n  %1 = call ptr @llvm.invariant.start.p0(i64 4, ptr %p)\n  call void @llvm.invariant.end.p0(ptr %1, i64 4, ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
