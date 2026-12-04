//! `llvm.eh.exceptionpointer`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhExceptionpointer;

impl Intrinsic for EhExceptionpointer {
    fn name(&self) -> &str {
        "llvm.eh.exceptionpointer"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::Token)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem]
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
        matches_reference(&EhExceptionpointer);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.exceptionpointer::is_an_error", &lower_err("declare ptr @llvm.eh.exceptionpointer.p0(token)\n\ndefine void @t(ptr %p) {\n  %1 = call ptr @llvm.eh.exceptionpointer.p0(token none)\n  ret void\n}\n", &x86_64()), "llvm.eh.exceptionpointer.p0: exceptions are not supported yet");
    }
}
