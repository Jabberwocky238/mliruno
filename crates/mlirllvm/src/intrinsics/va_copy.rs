//! `llvm.va_copy`: a `va_list` copied: the pointer it is, or the bytes of the struct it is
//! ([`VaList`]).

use alloc::vec;
use alloc::vec::Vec;

use crate::codegen::VaList;
use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Constant, Error, Type};

pub struct VaCopy;

impl Intrinsic for VaCopy {
    fn name(&self) -> &str {
        "llvm.va_copy"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let (dst, src) = (x.arg(0), x.arg(1));
        match x.legal().va_list {
            VaList::Pointer { .. } => {
                let v = x.load(Type::PTR, src);
                x.store(v, dst);
            }
            VaList::Struct { size } => {
                let n = Constant::int(x.legal().ptr_bits, u128::from(size));
                x.call("memcpy", Type::PTR, vec![dst, src, n.into()]);
            }
        }
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{arm64, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VaCopy);
    }

    #[test]
    fn a_struct_is_copied() {
        expect("llvm.va_copy::a_struct_is_copied", &lower("declare void @llvm.va_copy.p0(ptr, ptr)\n\ndefine void @t(ptr %a, ptr %b) {\n  call void @llvm.va_copy.p0(ptr %a, ptr %b)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %a, ptr %b) {\n  %1 = call ptr @memcpy(ptr %a, ptr %b, i64 24)\n  ret void\n}\n");
    }

    #[test]
    fn a_pointer_is_loaded_and_stored() {
        expect("llvm.va_copy::a_pointer_is_loaded_and_stored", &lower("declare void @llvm.va_copy.p0(ptr, ptr)\n\ndefine void @t(ptr %a, ptr %b) {\n  call void @llvm.va_copy.p0(ptr %a, ptr %b)\n  ret void\n}\n", &arm64()), "define void @t(ptr %a, ptr %b) {\n  %1 = load ptr, ptr %b\n  store ptr %1, ptr %a\n  ret void\n}\n");
    }
}
