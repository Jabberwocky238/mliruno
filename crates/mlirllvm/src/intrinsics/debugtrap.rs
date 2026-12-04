//! `llvm.debugtrap`: a debugger's breakpoint: a call of `abort`.

use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Debugtrap;

impl Intrinsic for Debugtrap {
    fn name(&self) -> &str {
        "llvm.debugtrap"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn props(&self) -> Vec<Prop> {
        Vec::new()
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
        matches_reference(&Debugtrap);
    }

    #[test]
    fn calls_abort() {
        expect("llvm.debugtrap::calls_abort", &lower("declare void @llvm.debugtrap()\n\ndefine void @t() {\n  call void @llvm.debugtrap()\n  unreachable\n}\n", &x86_64()), "define void @t() {\n  call void @abort()\n  unreachable\n}\n");
    }
}
