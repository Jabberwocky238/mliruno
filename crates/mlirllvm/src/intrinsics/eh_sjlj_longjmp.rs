//! `llvm.eh.sjlj.longjmp`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhSjljLongjmp;

impl Intrinsic for EhSjljLongjmp {
    fn name(&self) -> &str {
        "llvm.eh.sjlj.longjmp"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoReturn]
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
        matches_reference(&EhSjljLongjmp);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.sjlj.longjmp::is_an_error", &lower_err("declare void @llvm.eh.sjlj.longjmp(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.eh.sjlj.longjmp(ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.sjlj.longjmp: exceptions are not supported yet");
    }
}
