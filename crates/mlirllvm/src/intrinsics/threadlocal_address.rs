//! `llvm.threadlocal.address`: a `thread_local` global's address in the running thread, which is
//! what a backend makes of the global's address: the argument.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct ThreadlocalAddress;

impl Intrinsic for ThreadlocalAddress {
    fn name(&self) -> &str {
        "llvm.threadlocal.address"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NonNull(0), Prop::NonNull(1), Prop::NoMem, Prop::Speculatable, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let v = x.arg(0);
        x.replace(v);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&ThreadlocalAddress);
    }

    #[test]
    fn is_the_global() {
        expect("llvm.threadlocal.address::is_the_global", &lower("@g = thread_local global i32 0\n\ndeclare ptr @llvm.threadlocal.address.p0(ptr)\n\ndefine i32 @t() {\n  %1 = call ptr @llvm.threadlocal.address.p0(ptr @g)\n  %2 = load i32, ptr %1, align 4\n  ret i32 %2\n}\n", &x86_64()), "define i32 @t() {\n  %1 = load i32, ptr @g, align 4\n  ret i32 %1\n}\n");
    }
}
