//! `llvm.prefetch`: a hint to fetch memory into the cache. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct Prefetch;

impl Intrinsic for Prefetch {
    fn name(&self) -> &str {
        "llvm.prefetch"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::Fixed(Type::I32), Sig::Fixed(Type::I32), Sig::Fixed(Type::I32)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::InaccessibleMemOrArgMemOnly, Prop::ReadOnly(1), Prop::NoCapture(1), Prop::ImmArg(2), Prop::Range(2, 0, 2), Prop::ImmArg(3), Prop::Range(3, 0, 4), Prop::ImmArg(4), Prop::Range(4, 0, 2), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let _ = x;
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Prefetch);
    }

    #[test]
    fn vanishes() {
        expect("llvm.prefetch::vanishes", &lower("declare void @llvm.prefetch.p0(ptr, i32, i32, i32)\n\ndefine void @t(ptr %p) {\n  call void @llvm.prefetch.p0(ptr %p, i32 0, i32 3, i32 1)\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
