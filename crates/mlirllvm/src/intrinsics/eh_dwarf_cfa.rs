//! `llvm.eh.dwarf.cfa`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct EhDwarfCfa;

impl Intrinsic for EhDwarfCfa {
    fn name(&self) -> &str {
        "llvm.eh.dwarf.cfa"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::I32)]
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
        matches_reference(&EhDwarfCfa);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.dwarf.cfa::is_an_error", &lower_err("declare ptr @llvm.eh.dwarf.cfa(i32)\n\ndefine void @t(ptr %p) {\n  %1 = call ptr @llvm.eh.dwarf.cfa(i32 0)\n  ret void\n}\n", &x86_64()), "llvm.eh.dwarf.cfa: exceptions are not supported yet");
    }
}
