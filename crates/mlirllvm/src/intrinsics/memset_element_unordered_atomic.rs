//! `llvm.memset.element.unordered.atomic`: `memset` of elements each copied atomically, which no
//! target here has: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct MemsetElementUnorderedAtomic;

impl Intrinsic for MemsetElementUnorderedAtomic {
    fn name(&self) -> &str {
        "llvm.memset.element.unordered.atomic"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::Fixed(Type::I8), Sig::AnyInt, Sig::Fixed(Type::I32)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::WriteMem, Prop::ArgMemOnly, Prop::WillReturn, Prop::NoSync, Prop::NoCapture(1), Prop::WriteOnly(1), Prop::ImmArg(4)]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Err(Error(String::from("element-wise atomic memory operations are not supported")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower_err, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&MemsetElementUnorderedAtomic);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.memset.element.unordered.atomic::is_an_error", &lower_err("declare void @llvm.memset.element.unordered.atomic.p0.i64(ptr, i8, i64, i32)\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memset.element.unordered.atomic.p0.i64(ptr %p, i8 0, i64 16, i32 4)\n  ret void\n}\n", &x86_64()), "llvm.memset.element.unordered.atomic.p0.i64: element-wise atomic memory operations are not supported");
    }
}
