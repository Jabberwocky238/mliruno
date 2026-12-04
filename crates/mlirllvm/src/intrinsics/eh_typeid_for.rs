//! `llvm.eh.typeid.for`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhTypeidFor;

impl Intrinsic for EhTypeidFor {
    fn name(&self) -> &str {
        "llvm.eh.typeid.for"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I32)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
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
        matches_reference(&EhTypeidFor);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.typeid.for::is_an_error", &lower_err("declare i32 @llvm.eh.typeid.for.p0(ptr)\n\ndefine void @t(ptr %p) {\n  %1 = call i32 @llvm.eh.typeid.for.p0(ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.typeid.for.p0: exceptions are not supported yet");
    }
}
