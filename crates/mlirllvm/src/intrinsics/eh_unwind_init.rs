//! `llvm.eh.unwind.init`: exception handling, not supported yet: an error.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct EhUnwindInit;

impl Intrinsic for EhUnwindInit {
    fn name(&self) -> &str {
        "llvm.eh.unwind.init"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        Vec::new()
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
        matches_reference(&EhUnwindInit);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.eh.unwind.init::is_an_error", &lower_err("declare void @llvm.eh.unwind.init()\n\ndefine void @t(ptr %p) {\n  call void @llvm.eh.unwind.init()\n  ret void\n}\n", &x86_64()), "llvm.eh.unwind.init: exceptions are not supported yet");
    }
}
