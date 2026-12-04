//! `llvm.eh.return.i32`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhReturnI32;

impl Intrinsic for EhReturnI32 {
    fn name(&self) -> &str {
        "llvm.eh.return.i32"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I32), Sig::Fixed(Type::PTR)]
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
        matches_reference(&EhReturnI32);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.return.i32::is_an_error", &lower_err("declare void @llvm.eh.return.i32(i32, ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.eh.return.i32(i32 0, ptr %p)\n  ret void\n}\n", &x86_64()), "llvm.eh.return.i32: exceptions are not supported yet");
    }
}
