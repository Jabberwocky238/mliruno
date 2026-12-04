//! `llvm.memmove`: a call of `memmove`, the length a pointer's width.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Memmove;

impl Intrinsic for Memmove {
    fn name(&self) -> &str {
        "llvm.memmove"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::AnyPtr, Sig::AnyInt, Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::NoCapture(1), Prop::NoCapture(2), Prop::WriteOnly(1), Prop::ReadOnly(2), Prop::ImmArg(4), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        Ok(x.mem_libcall("memmove"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{checked, expect, lower, matches_reference, riscv32, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Memmove);
    }

    #[test]
    fn calls_memmove() {
        expect("llvm.memmove::calls_memmove", &lower("declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memmove.p0.p0.i64(ptr %p, ptr %q, i64 %n, i1 false)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = call ptr @memmove(ptr %p, ptr %q, i64 %n)\n  ret void\n}\n");
    }

    #[test]
    fn length_to_a_32_bit_pointer() {
        expect("llvm.memmove::length_to_a_32_bit_pointer", &lower("declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memmove.p0.p0.i64(ptr %p, ptr %q, i64 %n, i1 false)\n  ret void\n}\n", &riscv32()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = trunc i64 %n to i32\n  %2 = call ptr @memmove(ptr %p, ptr %q, i32 %1)\n  ret void\n}\n");
    }

    #[test]
    fn typed_pointer_form() {
        expect("llvm.memmove::typed_pointer_form", &checked("declare void @llvm.memmove.p0i8.p0i8.i32(ptr, ptr, i32, i1)\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memmove.p0i8.p0i8.i32(ptr %p, ptr %q, i32 16, i1 false)\n  ret void\n}\n"), "define void @t(ptr %p, ptr %q) {\n  call void @llvm.memmove.p0.p0.i32(ptr %p, ptr %q, i32 16, i1 false)\n  ret void\n}\n\ndeclare void @llvm.memmove.p0.p0.i32(ptr writeonly captures(none), ptr readonly captures(none), i32, i1 immarg) #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }\n");
    }
}
