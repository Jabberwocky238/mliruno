//! `llvm.memset.inline`: a call of `memset`, the length a pointer's width, the byte an `i32`.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct MemsetInline;

impl Intrinsic for MemsetInline {
    fn name(&self) -> &str {
        "llvm.memset.inline"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::Fixed(Type::I8), Sig::AnyInt, Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::WriteMem, Prop::ArgMemOnly, Prop::NoCapture(1), Prop::WriteOnly(1), Prop::ImmArg(4), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        Ok(x.mem_libcall("memset"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{checked, expect, lower, matches_reference, riscv32, x86_64};

    #[test]
    fn reference() {
        matches_reference(&MemsetInline);
    }

    #[test]
    fn calls_memset() {
        expect("llvm.memset.inline::calls_memset", &lower("declare void @llvm.memset.inline.p0.i64(ptr, i8, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memset.inline.p0.i64(ptr %p, i8 7, i64 %n, i1 false)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = zext i8 7 to i32\n  %2 = call ptr @memset(ptr %p, i32 %1, i64 %n)\n  ret void\n}\n");
    }

    #[test]
    fn length_to_a_32_bit_pointer() {
        expect("llvm.memset.inline::length_to_a_32_bit_pointer", &lower("declare void @llvm.memset.inline.p0.i64(ptr, i8, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memset.inline.p0.i64(ptr %p, i8 7, i64 %n, i1 false)\n  ret void\n}\n", &riscv32()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = trunc i64 %n to i32\n  %2 = zext i8 7 to i32\n  %3 = call ptr @memset(ptr %p, i32 %2, i32 %1)\n  ret void\n}\n");
    }

    #[test]
    fn typed_pointer_form() {
        expect("llvm.memset.inline::typed_pointer_form", &checked("declare void @llvm.memset.inline.p0i8.i32(ptr, i8, i32, i1)\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memset.inline.p0i8.i32(ptr %p, i8 7, i32 16, i1 false)\n  ret void\n}\n"), "declare void @llvm.memset.inline.p0.i32(ptr writeonly captures(none), i8, i32, i1 immarg) #0\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memset.inline.p0.i32(ptr %p, i8 7, i32 16, i1 false)\n  ret void\n}\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }\n");
    }
}
