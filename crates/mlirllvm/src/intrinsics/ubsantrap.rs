//! `llvm.ubsantrap`: the program stops on undefined behaviour: a call of `abort`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Ubsantrap;

impl Intrinsic for Ubsantrap {
    fn name(&self) -> &str {
        "llvm.ubsantrap"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I8)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoReturn, Prop::Cold, Prop::ImmArg(1), Prop::InaccessibleMemOnly, Prop::WriteMem]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        x.call("abort", Type::Void, Vec::new());
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Ubsantrap);
    }

    #[test]
    fn calls_abort() {
        expect("llvm.ubsantrap::calls_abort", &lower("declare void @llvm.ubsantrap(i8)\n\ndefine void @t() {\n  call void @llvm.ubsantrap(i8 3)\n  unreachable\n}\n", &x86_64()), "define void @t() {\n  call void @abort()\n  unreachable\n}\n");
    }
}
