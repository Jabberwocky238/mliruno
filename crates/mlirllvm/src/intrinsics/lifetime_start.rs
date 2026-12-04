//! `llvm.lifetime.start`: where an object's lifetime starts. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct LifetimeStart;

impl Intrinsic for LifetimeStart {
    fn name(&self) -> &str {
        "llvm.lifetime.start"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ArgMemOnly, Prop::NoCapture(1), Prop::DefaultAttrs]
    }

    /// LLVM before 22 gave the object's size first: `llvm.lifetime.start.p0(i64 4, ptr %p)` (which
    /// the reader upgrades already, as LLVM's does).
    fn upgrade(&self, params: &[Type]) -> Option<Vec<usize>> {
        (params.len() == 2 && params[0].is_int() && params[1].is_ptr()).then(|| vec![1])
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::{check_err, checked, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&LifetimeStart);
    }

    #[test]
    fn vanishes() {
        expect("llvm.lifetime.start::vanishes", &lower("declare void @llvm.lifetime.start.p0(ptr)\n\ndefine void @t(ptr %p) {\n  call void @llvm.lifetime.start.p0(ptr %p)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }

    #[test]
    fn older_form_with_a_size() {
        // the reader upgrades it, as LLVM's does: the marker of an `alloca` kept, its attributes not
        expect("llvm.lifetime.start::older_form_with_a_size", &checked("declare void @llvm.lifetime.start.p0(i64, ptr)\n\ndefine void @t(ptr %p) {\n  %a = alloca i32, align 4\n  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %a)\n  call void @llvm.lifetime.start.p0(i64 4, ptr nonnull %p)\n  ret void\n}\n"), "define void @t(ptr %p) {\n  %a = alloca i32, align 4\n  call void @llvm.lifetime.start.p0(ptr %a)\n  ret void\n}\n\ndeclare void @llvm.lifetime.start.p0(ptr captures(none)) #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }\n");
    }

    #[test]
    fn typed_pointer_form() {
        expect("llvm.lifetime.start::typed_pointer_form", &checked("declare void @llvm.lifetime.start.p0i8(i64, i8*)\n\ndefine void @t() {\n  %a = alloca i32, align 4\n  %q = bitcast i32* %a to i8*\n  call void @llvm.lifetime.start.p0i8(i64 4, i8* %q)\n  ret void\n}\n"), "define void @t() {\n  %a = alloca i32, align 4\n  %q = bitcast ptr %a to ptr\n  call void @llvm.lifetime.start.p0(ptr %a)\n  ret void\n}\n\ndeclare void @llvm.lifetime.start.p0(ptr captures(none)) #0\n\nattributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }\n");
    }

    #[test]
    fn other_types_are_errors() {
        expect("llvm.lifetime.start::other_types_are_errors", &check_err("declare void @llvm.lifetime.start.p0(i32)\n"), "@llvm.lifetime.start.p0: its type void (i32) is not one of llvm.lifetime.start");
    }
}
