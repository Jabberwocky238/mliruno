//! `llvm.dbg.value`: a debug record of a variable's value. Nothing is left of it.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, Type};

pub struct DbgValue;

impl Intrinsic for DbgValue {
    fn name(&self) -> &str {
        "llvm.dbg.value"
    }

    fn ret(&self) -> Vec<Sig> {
        Vec::new()
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Fixed(Type::Metadata), Sig::Fixed(Type::Metadata), Sig::Fixed(Type::Metadata)]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::DefaultAttrs]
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
        matches_reference(&DbgValue);
    }

    #[test]
    fn vanishes() {
        expect("llvm.dbg.value::vanishes", &lower("declare void @llvm.dbg.value(metadata, metadata, metadata)\n\ndefine void @t(ptr %p) {\n  call void @llvm.dbg.value(metadata i32 0, metadata !1, metadata !DIExpression())\n  ret void\n}\n", &x86_64()), "define void @t(ptr %p) {\n  ret void\n}\n");
    }
}
