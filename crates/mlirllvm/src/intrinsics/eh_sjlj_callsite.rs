//! `llvm.eh.sjlj.callsite`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhSjljCallsite;

impl Intrinsic for EhSjljCallsite {
    fn name(&self) -> &str {
        "llvm.eh.sjlj.callsite"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I32)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::ImmArg(1)]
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
        matches_reference(&EhSjljCallsite);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.sjlj.callsite::is_an_error", &lower_err("declare void @llvm.eh.sjlj.callsite(i32)\n\ndefine void @t(ptr %p) {\n  call void @llvm.eh.sjlj.callsite(i32 0)\n  ret void\n}\n", &x86_64()), "llvm.eh.sjlj.callsite: exceptions are not supported yet");
    }
}
