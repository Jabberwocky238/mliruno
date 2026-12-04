//! `llvm.memmove.element.unordered.atomic`: `memmove` of elements each copied atomically, which no
//! target here has: an error.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct MemmoveElementUnorderedAtomic;

impl Intrinsic for MemmoveElementUnorderedAtomic {
    fn name(&self) -> &str {
        "llvm.memmove.element.unordered.atomic"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::AnyPtr, Sig::AnyInt, Sig::Fixed(Type::I32)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::WillReturn, Prop::NoSync, Prop::NoCapture(1), Prop::NoCapture(2), Prop::WriteOnly(1), Prop::ReadOnly(2), Prop::ImmArg(4)]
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
        matches_reference(&MemmoveElementUnorderedAtomic);
    }

    #[test]
    fn is_an_error() {
        expect("llvm.memmove.element.unordered.atomic::is_an_error", &lower_err("declare void @llvm.memmove.element.unordered.atomic.p0.p0.i64(ptr, ptr, i64, i32)\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memmove.element.unordered.atomic.p0.p0.i64(ptr %p, ptr %q, i64 16, i32 4)\n  ret void\n}\n", &x86_64()), "llvm.memmove.element.unordered.atomic.p0.p0.i64: element-wise atomic memory operations are not supported");
    }
}
