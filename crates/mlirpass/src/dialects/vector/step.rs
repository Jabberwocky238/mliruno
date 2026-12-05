//! `vector.step`: its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, OpId, Scalar};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::StepOp<'a> {
    type Patterns = (StepCompareFolder, ());
}

// ---- canonicalization patterns ----

/// `StepCompareFolder` (upstream's canonicalization pattern of the name)
pub struct StepCompareFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for StepCompareFolder {
    const NAME: &'static str = "StepCompareFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::StepOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let r = b.result(op, 0);
        let n: i64 = vshape(b.value_type(r)).map_or(1, |s| s.0.iter().product());
        for u in b.uses(r).iter().rev() {
            if !b.is::<arith::CmpI<'a>>(u.op) || u.index != 0 {
                continue;
            }
            let Some(c) = b.const_index(b.operand(u.op, 1)) else { continue };
            let Some(pred) = b.prop(u.op, "predicate").and_then(|a| if let Attribute::Int { lit, .. } = a { lit.parse::<i64>().ok() } else { None }) else { continue };
            let splat = match pred {
                6 | 9 if n <= c => Some(pred == 6),
                7 | 8 if n - 1 <= c => Some(pred == 7),
                0 | 1 if n <= c => Some(pred == 1),
                _ => None,
            };
            let Some(v) = splat else { continue };
            let cmp = u.op;
            let ty = b.value_type(b.result(cmp, 0)).clone();
            if vrank(&ty).is_none() {
                continue;
            }
            rw.set_after(cmp);
            let c: Attribute = Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), ty.clone()).into();
            let o = emit(rw, (arith::Constant { value: c, ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None)));
            let nv = rw.ssa().result(o, 0);
            rw.replace_op(cmp, &[nv]);
            return true;
        }
        false
    }
}
