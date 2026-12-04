//! `llvm.aarch64.neon.uaddv`: the lanes zero-extended to the result and added.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::intrinsics::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{BinOp, Error};

pub struct NeonUaddv;

impl Intrinsic for NeonUaddv {
    fn name(&self) -> &str {
        "llvm.aarch64.neon.uaddv"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyVector]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::DefaultAttrs]
    }

    fn target(&self) -> &str {
        "aarch64"
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let w = x.ret_type().int_bits().ok_or_else(|| Error(String::from("an across-lanes sum of a non-integer")))?;
        x.reduce(0, None, |x, a, b| {
            let a = x.resize(a, w, false);
            let b = x.resize(b, w, false);
            x.bin(BinOp::Add, a, b)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{arm64, expect, lower, matches_reference};

    #[test]
    fn reference() {
        matches_reference(&NeonUaddv);
    }

    #[test]
    fn extended_and_added() {
        expect("llvm.aarch64.neon.uaddv::extended_and_added", &lower("declare i32 @llvm.aarch64.neon.uaddv.i32.v4i16(<4 x i16>)\n\ndefine i32 @t(<4 x i16> %v) {\n  %1 = call i32 @llvm.aarch64.neon.uaddv.i32.v4i16(<4 x i16> %v)\n  ret i32 %1\n}\n", &arm64()), "define i32 @t(<4 x i16> %v) {\n  %1 = extractelement <4 x i16> %v, i64 0\n  %2 = extractelement <4 x i16> %v, i64 1\n  %3 = zext i16 %1 to i32\n  %4 = zext i16 %2 to i32\n  %5 = add i32 %3, %4\n  %6 = extractelement <4 x i16> %v, i64 2\n  %7 = zext i16 %6 to i32\n  %8 = add i32 %5, %7\n  %9 = extractelement <4 x i16> %v, i64 3\n  %10 = zext i16 %9 to i32\n  %11 = add i32 %8, %10\n  ret i32 %11\n}\n");
    }
}
