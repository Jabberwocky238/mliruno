//! `llvm.trap`: the program stops: a call of `abort`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Trap;

impl Intrinsic for Trap {
    fn name(&self) -> &str {
        "llvm.trap"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoReturn, Prop::Cold, Prop::InaccessibleMemOnly, Prop::WriteMem]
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
        matches_reference(&Trap);
    }

    #[test]
    fn calls_abort() {
        expect("llvm.trap::calls_abort", &lower("declare void @llvm.trap()\n\ndefine void @t() {\n  call void @llvm.trap()\n  unreachable\n}\n", &x86_64()), "define void @t() {\n  call void @abort()\n  unreachable\n}\n");
    }
}
