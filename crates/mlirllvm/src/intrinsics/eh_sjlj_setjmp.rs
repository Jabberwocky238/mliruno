//! `llvm.eh.sjlj.setjmp`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhSjljSetjmp;

impl Intrinsic for EhSjljSetjmp {
    fn name(&self) -> &str {
        "llvm.eh.sjlj.setjmp"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I32)]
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
        matches_reference(&EhSjljSetjmp);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.sjlj.setjmp::is_an_error", &lower_err("declare i32 @llvm.eh.sjlj.setjmp(ptr)\n\ndefine void @t(ptr %p) {\n  %1 = call i32 @llvm.eh.sjlj.setjmp(ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.sjlj.setjmp: exceptions are not supported yet");
    }
}
