//! `llvm.memcpy.inline`: a call of `memcpy`, the length a pointer's width.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct MemcpyInline;

impl Intrinsic for MemcpyInline {
    fn name(&self) -> &str {
        "llvm.memcpy.inline"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::AnyPtr, Sig::AnyInt, Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::NoCapture(1), Prop::NoCapture(2), Prop::NoAlias(1), Prop::NoAlias(2), Prop::WriteOnly(1), Prop::ReadOnly(2), Prop::ImmArg(4), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        Ok(x.mem_libcall("memcpy"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{checked, expect, lower, matches_reference, riscv32, x86_64};

    #[test]
    fn reference() {
        matches_reference(&MemcpyInline);
    }

    #[test]
    fn calls_memcpy() {
        expect("llvm.memcpy.inline::calls_memcpy", &lower("declare void @llvm.memcpy.inline.p0.p0.i64(ptr, ptr, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memcpy.inline.p0.p0.i64(ptr %p, ptr %q, i64 %n, i1 false)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = call ptr @memcpy(ptr %p, ptr %q, i64 %n)\n  ret void\n}\n");
    }

    #[test]
    fn length_to_a_32_bit_pointer() {
        expect("llvm.memcpy.inline::length_to_a_32_bit_pointer", &lower("declare void @llvm.memcpy.inline.p0.p0.i64(ptr, ptr, i64, i1)\n\ndefine void @t(ptr %p, ptr %q, i64 %n) {\n  call void @llvm.memcpy.inline.p0.p0.i64(ptr %p, ptr %q, i64 %n, i1 false)\n  ret void\n}\n", &riscv32()), "define void @t(ptr %p, ptr %q, i64 %n) {\n  %1 = trunc i64 %n to i32\n  %2 = call ptr @memcpy(ptr %p, ptr %q, i32 %1)\n  ret void\n}\n");
    }

    #[test]
    fn typed_pointer_form() {
        expect("llvm.memcpy.inline::typed_pointer_form", &checked("declare void @llvm.memcpy.inline.p0i8.p0i8.i32(ptr, ptr, i32, i1)\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memcpy.inline.p0i8.p0i8.i32(ptr %p, ptr %q, i32 16, i1 false)\n  ret void\n}\n"), "declare void @llvm.memcpy.inline.p0.p0.i32(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i32, i1 immarg) #0\n\ndefine void @t(ptr %p, ptr %q) {\n  call void @llvm.memcpy.inline.p0.p0.i32(ptr %p, ptr %q, i32 16, i1 false)\n  ret void\n}\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }\n");
    }
}
