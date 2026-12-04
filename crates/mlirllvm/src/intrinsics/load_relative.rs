//! `llvm.load.relative`: the address `base` plus the `i32` at `base + offset` (a relative lookup
//! table's entry), as LLVM's `PreISelIntrinsicLowering` expands it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, GepFlags, Op, Type};

pub struct LoadRelative;

impl Intrinsic for LoadRelative {
    fn name(&self) -> &str {
        "llvm.load.relative"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::PTR), Sig::AnyInt]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::ReadMem, Prop::ArgMemOnly, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let (base, off) = (x.arg(0), x.arg(1));
        let gep = |x: &mut Expand<'_>, p, i| x.inst(Op::Gep { elem: Type::I8, flags: GepFlags::default() }, Type::PTR, vec![p, i]);
        let at = gep(x, base.clone(), off);
        let rel = x.load(Type::I32, at);
        let r = gep(x, base, rel);
        x.replace(r);
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&LoadRelative);
    }

    #[test]
    fn base_plus_the_entry() {
        expect("llvm.load.relative::base_plus_the_entry", &lower("declare ptr @llvm.load.relative.i64(ptr, i64)\n\ndefine ptr @t(ptr %t, i64 %i) {\n  %1 = call ptr @llvm.load.relative.i64(ptr %t, i64 %i)\n  ret ptr %1\n}\n", &x86_64()), "define ptr @t(ptr %t, i64 %i) {\n  %1 = getelementptr i8, ptr %t, i64 %i\n  %2 = load i32, ptr %1\n  %3 = getelementptr i8, ptr %t, i32 %2\n  ret ptr %3\n}\n");
    }
}
