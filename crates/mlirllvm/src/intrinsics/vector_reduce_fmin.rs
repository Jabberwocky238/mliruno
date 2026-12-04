//! `llvm.vector.reduce.fmin`: the lanes folded with `llvm.minnum`, which is lowered in turn.

use alloc::vec;
use alloc::vec::Vec;

use super::{Expand, Intrinsic, Lowering, Prop, Sig};
use crate::ir::{Error};

pub struct VectorReduceFmin;

impl Intrinsic for VectorReduceFmin {
    fn name(&self) -> &str {
        "llvm.vector.reduce.fmin"
    }

    fn ret(&self) -> Vec<Sig> {
        vec![Sig::VectorElementType(0)]
    }

    fn params(&self) -> Vec<Sig> {
        vec![Sig::AnyVectorFloat]
    }

    fn props(&self) -> Vec<Prop> {
        vec![Prop::NoMem, Prop::Speculatable, Prop::NoCreateUndefOrPoison, Prop::DefaultAttrs]
    }

    fn lower(&self, x: &mut Expand<'_>) -> Result<Lowering, Error> {
        let e = x.ret_type();
        x.reduce(0, None, |x, a, b| x.intrinsic("llvm.minnum", e.clone(), core::slice::from_ref(&e), vec![a, b]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intrinsics::testing::{arm64, expect, lower, matches_reference, x86_64};

    #[test]
    fn reference() {
        matches_reference(&VectorReduceFmin);
    }

    #[test]
    fn lane_by_lane() {
        expect("llvm.vector.reduce.fmin::lane_by_lane", &lower("declare double @llvm.vector.reduce.fmin.v2f64(<2 x double>)\n\ndefine double @t(<2 x double> %v) {\n  %1 = call double @llvm.vector.reduce.fmin.v2f64(<2 x double> %v)\n  ret double %1\n}\n", &x86_64()), "define double @t(<2 x double> %v) {\n  %1 = extractelement <2 x double> %v, i64 0\n  %2 = extractelement <2 x double> %v, i64 1\n  %3 = call double @fmin(double %1, double %2)\n  ret double %3\n}\n");
    }

    #[test]
    fn kept_with_hardware_math() {
        expect("llvm.vector.reduce.fmin::kept_with_hardware_math", &lower("declare double @llvm.vector.reduce.fmin.v2f64(<2 x double>)\n\ndefine double @t(<2 x double> %v) {\n  %1 = call double @llvm.vector.reduce.fmin.v2f64(<2 x double> %v)\n  ret double %1\n}\n", &arm64()), "define double @t(<2 x double> %v) {\n  %1 = extractelement <2 x double> %v, i64 0\n  %2 = extractelement <2 x double> %v, i64 1\n  %3 = call double @llvm.minnum.f64(double %1, double %2)\n  ret double %3\n}\n");
    }
}
