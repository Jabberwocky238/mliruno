//! `llvm.expect.with.probability`: a value, what it is likely to be and how likely; the value.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error, FloatKind, Type};

pub struct ExpectWithProbability;

impl Intrinsic for ExpectWithProbability {
    fn name(&self) -> &str {
        "llvm.expect.with.probability"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::AnyInt]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::Match(0), Sig::Match(0), Sig::Fixed(Type::Float(FloatKind::Double))]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::ImmArg(3), Prop::DefaultAttrs]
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
        matches_reference(&ExpectWithProbability);
    }

    #[test]
    fn is_its_value() {
        expect("llvm.expect.with.probability::is_its_value", &lower("declare i1 @llvm.expect.with.probability.i1(i1, i1, double)\n\ndefine i1 @t(i1 %a) {\n  %1 = call i1 @llvm.expect.with.probability.i1(i1 %a, i1 true, double 9.000000e-01)\n  ret i1 %1\n}\n", &x86_64()), "define i1 @t(i1 %a) {\n  ret i1 %a\n}\n");
    }
}
