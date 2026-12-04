//! `tosa.clamp`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{ApFloat, ApInt, Attribute, Const, Contains, OpId, Scalar, Signedness, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::ClampOp<'a> {
    type Patterns = (ClampIsNoOp, (ClampClampOptimization, ()));
}

// ---- canonicalization patterns ----

/// `ClampIsNoOp` (upstream's canonicalization pattern of the name)
pub struct ClampIsNoOp;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ClampIsNoOp {
    const NAME: &'static str = "ClampIsNoOp";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ClampOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let input = b.operand(op, 0);
        let elem = b.value_type(input).element_type().clone();
        let (Some(lo), Some(hi)) = (scalar_attr(prop(b, op, "min_val").as_ref()), scalar_attr(prop(b, op, "max_val").as_ref())) else { return false };
        let noop = match (&elem, lo, hi) {
            (Type::Float(_), Scalar::Float(l), Scalar::Float(h)) => l.is_inf() && l.is_negative() && h.is_inf() && !h.is_negative(),
            (Type::Integer { width, signedness }, Scalar::Int(l), Scalar::Int(h)) if *signedness == Signedness::Unsigned || *width == 1 => {
                l.unsigned() == 0 && h.unsigned() >= ApInt::all_ones(*width).unsigned()
            }
            (Type::Integer { width, .. }, Scalar::Int(l), Scalar::Int(h)) => l.signed() <= ApInt::signed_min(*width).signed() && h.signed() >= ApInt::signed_max(*width).signed(),
            _ => false,
        };
        if !noop {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }
}

/// `ClampClampOptimization` (upstream's canonicalization pattern of the name)
pub struct ClampClampOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ClampClampOptimization {
    const NAME: &'static str = "ClampClampOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ClampOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let _c = rw.ssa().get::<tosa::ClampOp<'a>>(op).cloned().expect("the op matched");
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tosa::ClampOp<'a>>(b, b.operand(op, 0)) else { return false };
        let mode = |o: OpId| match prop(b, o, "nan_mode") {
            Some(Attribute::Extended { ext, .. }) => ext.body.as_deref().unwrap_or("<PROPAGATE>").contains("IGNORE"),
            _ => false,
        };
        let (outer_ignore, inner_ignore) = (mode(op), mode(inner));
        if outer_ignore && !inner_ignore {
            return false;
        }
        let get = |o: OpId, n: &str| scalar_attr(prop(b, o, n).as_ref());
        let (Some(l1), Some(h1), Some(l2), Some(h2)) = (get(op, "min_val"), get(op, "max_val"), get(inner, "min_val"), get(inner, "max_val")) else { return false };
        let src = b.operand(inner, 0);
        let elem = Tf::<O>::storage(b.value_type(src).element_type());
        let (lo, hi) = match (l1, h1, l2, h2) {
            (Scalar::Float(a), Scalar::Float(b_), Scalar::Float(c), Scalar::Float(d)) => {
                let lt = |x: ApFloat, y: ApFloat| x.compare(y) == Some(core::cmp::Ordering::Less);
                if !(lt(a, d) && lt(c, b_)) {
                    return false;
                }
                (Scalar::Float(if lt(a, c) { c } else { a }), Scalar::Float(if lt(b_, d) { b_ } else { d }))
            }
            (Scalar::Int(a), Scalar::Int(b_), Scalar::Int(c), Scalar::Int(d)) => {
                let unsigned = matches!(elem, Type::Integer { signedness: Signedness::Unsigned, .. });
                let key = |x: ApInt| if unsigned { x.unsigned() as i128 } else { x.signed() };
                if !(key(a) < key(d) && key(c) < key(b_)) {
                    return false;
                }
                (Scalar::Int(if key(a) < key(c) { c } else { a }), Scalar::Int(if key(b_) < key(d) { b_ } else { d }))
            }
            _ => return false,
        };
        let ignore = outer_ignore != inner_ignore || outer_ignore;
        let input_ty = b.value_type(src).clone();
        let nan_mode = Some(Attribute::dialect("tosa.nan_mode", if ignore { "<IGNORE>" } else { "<PROPAGATE>" }));
        let _ = input_ty;
        // the inner clamp's input in place of the outer's (operand 0), the bounds and mode on the op
        rw.set_operand(op, 0, src);
        rw.update::<tosa::ClampOp<'a>>(op, |x| {
            x.min_val = Const::scalar(lo, elem.clone()).into();
            x.max_val = Const::scalar(hi, elem).into();
            x.nan_mode = nan_mode;
        });
        true
    }
}
