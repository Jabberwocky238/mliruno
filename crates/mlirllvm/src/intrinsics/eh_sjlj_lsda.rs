//! `llvm.eh.sjlj.lsda`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhSjljLsda;

impl Intrinsic for EhSjljLsda {
    fn name(&self) -> &str {
        "llvm.eh.sjlj.lsda"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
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
        matches_reference(&EhSjljLsda);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.sjlj.lsda::is_an_error", &lower_err("declare ptr @llvm.eh.sjlj.lsda()\n\ndefine void @t(ptr %p) {\n  %1 = call ptr @llvm.eh.sjlj.lsda()\n  ret void\n}\n", &x86_64()), "llvm.eh.sjlj.lsda: exceptions are not supported yet");
    }
}
