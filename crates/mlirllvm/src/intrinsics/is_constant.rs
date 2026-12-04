//! `llvm.is.constant`: whether the argument is a constant.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Constant, Error, Type};

pub struct IsConstant;

impl Intrinsic for IsConstant {
    fn name(&self) -> &str {
        "llvm.is.constant"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I1)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Any]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Convergent, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let c = x.arg(0).as_const().is_some();
        x.replace(Constant::bool(c).into());
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&IsConstant);
    }

    #[test]
    fn of_a_constant_and_not() {
        expect("llvm.is.constant::of_a_constant_and_not", &lower("declare i1 @llvm.is.constant.i32(i32)\n\ndefine i1 @t(i32 %a) {\n  %1 = call i1 @llvm.is.constant.i32(i32 7)\n  %2 = call i1 @llvm.is.constant.i32(i32 %a)\n  %3 = and i1 %1, %2\n  ret i1 %3\n}\n", &x86_64()), "define i1 @t(i32 %a) {\n  %1 = and i1 true, false\n  ret i1 %1\n}\n");
    }
}
