//! `llvm.eh.recoverfp`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhRecoverfp;

impl Intrinsic for EhRecoverfp {
    fn name(&self) -> &str {
        "llvm.eh.recoverfp"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR), Sig::Fixed(Type::PTR)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Err(Error(String::from("exceptions are not supported yet")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&EhRecoverfp);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.recoverfp::is_an_error", &lower_err("declare ptr @llvm.eh.recoverfp(ptr, ptr)\n\ndefine void @t(ptr %p) {\n  %1 = call ptr @llvm.eh.recoverfp(ptr %p, ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.recoverfp: exceptions are not supported yet");
    }
}
