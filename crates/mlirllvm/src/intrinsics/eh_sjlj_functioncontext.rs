//! `llvm.eh.sjlj.functioncontext`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhSjljFunctioncontext;

impl Intrinsic for EhSjljFunctioncontext {
    fn name(&self) -> &str {
        "llvm.eh.sjlj.functioncontext"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn props(&self) -> Vec<Prop> {
        Vec::new()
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
        matches_reference(&EhSjljFunctioncontext);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.sjlj.functioncontext::is_an_error", &lower_err("declare void @llvm.eh.sjlj.functioncontext(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.eh.sjlj.functioncontext(ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.sjlj.functioncontext: exceptions are not supported yet");
    }
}
