//! `llvm.objectsize`: an object's size, unknown here: 0 when the minimum is asked (`min` true), all
//! ones otherwise.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Constant, Error, Type};

pub struct Objectsize;

impl Intrinsic for Objectsize {
    fn name(&self) -> &str {
        "llvm.objectsize"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyPtr, Sig::Fixed(Type::I1), Sig::Fixed(Type::I1), Sig::Fixed(Type::I1)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::ImmArg(2), Prop::ImmArg(3), Prop::ImmArg(4), Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let w = x.ret_type().int_bits().ok_or_else(|| Error(String::from("objectsize of a non-integer")))?;
        let min = x.arg_int(1).is_some_and(|v| v != 0);
        x.replace(Constant::int(w, if min { 0 } else { u128::MAX }).into());
        Ok(Lowering::Expanded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Objectsize);
    }

    #[test]
    fn unknown() {
        expect("llvm.objectsize::unknown", &lower("declare i64 @llvm.objectsize.i64.p0(ptr, i1, i1, i1)\n\ndefine i64 @t(ptr %p) {\n  %1 = call i64 @llvm.objectsize.i64.p0(ptr %p, i1 false, i1 true, i1 false)\n  %2 = call i64 @llvm.objectsize.i64.p0(ptr %p, i1 true, i1 true, i1 false)\n  %3 = add i64 %1, %2\n  ret i64 %3\n}\n", &x86_64()), "define i64 @t(ptr %p) {\n  %1 = add i64 -1, 0\n  ret i64 %1\n}\n");
    }
}
