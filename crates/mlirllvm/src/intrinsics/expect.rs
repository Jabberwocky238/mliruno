//! `llvm.expect`: a value and what it is likely to be; the value.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct Expect;

impl Intrinsic for Expect {
    fn name(&self) -> &str {
        "llvm.expect"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::DefaultAttrs]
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
    use crate::intrinsics::testing::{check_err, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&Expect);
    }

    #[test]
    fn is_its_value() {
        expect("llvm.expect::is_its_value", &lower("declare i64 @llvm.expect.i64(i64, i64)\n\ndefine i64 @t(i64 %a) {\n  %1 = call i64 @llvm.expect.i64(i64 %a, i64 0)\n  ret i64 %1\n}\n", &x86_64()), "define i64 @t(i64 %a) {\n  ret i64 %a\n}\n");
    }

    #[test]
    fn operands_of_another_type_are_errors() {
        expect("llvm.expect::operands_of_another_type_are_errors", &check_err("declare i64 @llvm.expect.i64(i64, i32)\n"), "@llvm.expect.i64: its type i64 (i64, i32) is not one of llvm.expect");
    }
}
