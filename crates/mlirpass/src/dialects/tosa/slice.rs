//! `tosa.slice`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, OpId, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::SliceOp<'a> {
    type Patterns = (ConcatSliceOptimization, (PadSliceOptimization, (SliceDynamicSizeCanonicalization, ())));
}

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::SliceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Slice)
    }
}

// ---- canonicalization patterns ----

/// `ConcatSliceOptimization` (upstream's canonicalization pattern of the name)
pub struct ConcatSliceOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ConcatSliceOptimization {
    const NAME: &'static str = "ConcatSliceOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::SliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(concat) = def_of::<O, tosa::ConcatOp<'a>>(b, b.operand(op, 0)) else { return false };
        if !Tf::<O>::is_static(b.value_type(b.result(concat, 0))) {
            return false;
        }
        let axis = match prop(b, concat, "axis") {
            Some(Attribute::Int { lit, .. }) => lit.parse::<usize>().ok(),
            _ => None,
        };
        let (Some(axis), Some(mut starts), Some(sizes)) = (axis, Tf::<O>::ints_of(b, b.operand(op, 1)), Tf::<O>::ints_of(b, b.operand(op, 2))) else { return false };
        if axis >= starts.len().min(sizes.len()) {
            return false;
        }
        let mut found = None;
        for input in b.operands(concat).to_vec() {
            let Some(dim) = dims_of(b, input).filter(|d| d.iter().all(Option::is_some)).and_then(|d| *d.get(axis)?) else { return false };
            if starts[axis] >= 0 && starts[axis] + sizes[axis] <= dim {
                found = Some(input);
                break;
            }
            starts[axis] -= dim;
        }
        let Some(input) = found else { return false };
        let ty = b.value_type(b.result(op, 0)).clone();
        rw.set_before(op);
        let start = const_shape(rw, &starts);
        let size = const_shape(rw, &sizes);
        { let new__ = (tosa::SliceOp { ..Default::default() }, tosa::SliceOp::state(tosa::SliceOpParts { input1: input, start, size, input1_ty: rw.ssa().value_type(input).clone(), start_ty: rw.ssa().value_type(start).clone(), size_ty: rw.ssa().value_type(size).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `PadSliceOptimization` (upstream's canonicalization pattern of the name)
pub struct PadSliceOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for PadSliceOptimization {
    const NAME: &'static str = "PadSliceOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::SliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(pad) = def_of::<O, tosa::PadOp<'a>>(b, b.operand(op, 0)) else { return false };
        if b.uses(b.result(pad, 0)).len() != 1 {
            return false;
        }
        let input = b.operand(pad, 0);
        let (Some(dims), Some(_)) = (dims_of(b, input), dims_of(b, b.result(pad, 0))) else { return false };
        let (Some(paddings), Some(starts), Some(sizes)) = (Tf::<O>::ints_of(b, b.operand(pad, 1)), Tf::<O>::ints_of(b, b.operand(op, 1)), Tf::<O>::ints_of(b, b.operand(op, 2))) else { return false };
        let rank = dims.len();
        if paddings.len() < 2 * rank || starts.len() < rank || sizes.len() < rank || dims.iter().enumerate().any(|(i, d)| d.is_none() && (starts[i] != 0 || sizes[i] != -1)) {
            return false;
        }
        let mut new_starts = alloc::vec![0i64; rank];
        let mut new_paddings = alloc::vec![0i64; 2 * rank];
        let mut shape = alloc::vec![Dim::Dynamic; rank];
        let mut updated = false;
        for (i, d) in dims.iter().enumerate() {
            let (lo, hi, start) = (paddings[2 * i], paddings[2 * i + 1], starts[i]);
            let end = start + sizes[i];
            let Some(dim) = *d else {
                (new_paddings[2 * i], new_paddings[2 * i + 1], new_starts[i]) = (lo, hi, start);
                continue;
            };
            if start < 0 || end > lo + dim + hi {
                return false;
            }
            new_starts[i] = (start - lo).max(0);
            let (new_lo, new_hi) = ((lo - start).max(0), (end - (lo + dim)).max(0));
            (new_paddings[2 * i], new_paddings[2 * i + 1]) = (new_lo, new_hi);
            updated |= new_starts[i] != start || new_lo != lo || new_hi != hi;
            shape[i] = Dim::Static(new_lo + dim + new_hi);
        }
        if !updated {
            return false;
        }
        let pad_ty = Type::Shaped(alloc::boxed::Box::new(mlircontext::Shaped { kind: mlircontext::ShapedKind::Tensor, shape: Some(shape), elem: b.value_type(input).element_type().clone().into(), extras: Vec::new() }));
        let (pad_const, size, ty) = (b.operand(pad, 2), b.operand(op, 2), b.value_type(b.result(op, 0)).clone());
        rw.set_before(op);
        let paddings = const_shape(rw, &new_paddings);
        let state = tosa::PadOp::state(tosa::PadOpParts { input1: input, padding: paddings, pad_const, input1_ty: rw.ssa().value_type(input).clone(), padding_ty: rw.ssa().value_type(paddings).clone(), pad_const_ty: rw.ssa().value_type(pad_const).clone(), output: pad_ty }, Vec::new(), None);
        let new_pad = rw.put(tosa::PadOp::default(), state);
        let start = const_shape(rw, &new_starts);
        { let new__ = (tosa::SliceOp { ..Default::default() }, tosa::SliceOp::state(tosa::SliceOpParts { input1: new_pad, start, size, input1_ty: rw.ssa().value_type(new_pad).clone(), start_ty: rw.ssa().value_type(start).clone(), size_ty: rw.ssa().value_type(size).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `SliceDynamicSizeCanonicalization` (upstream's canonicalization pattern of the name)
pub struct SliceDynamicSizeCanonicalization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for SliceDynamicSizeCanonicalization {
    const NAME: &'static str = "SliceDynamicSizeCanonicalization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::SliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (Some(mut sizes), Some(out)) = (Tf::<O>::ints_of(b, b.operand(op, 2)), dims_of(b, b.result(op, 0))) else { return false };
        let mut replace = false;
        for (s, d) in sizes.iter_mut().zip(&out) {
            if let (-1, Some(d)) = (*s, d) {
                (*s, replace) = (*d, true);
            }
        }
        if !replace {
            return false;
        }
        let (input, start, ty) = (b.operand(op, 0), b.operand(op, 1), b.value_type(b.result(op, 0)).clone());
        rw.set_before(op);
        let size = const_shape(rw, &sizes);
        { let new__ = (tosa::SliceOp { ..Default::default() }, tosa::SliceOp::state(tosa::SliceOpParts { input1: input, start, size, input1_ty: rw.ssa().value_type(input).clone(), start_ty: rw.ssa().value_type(start).clone(), size_ty: rw.ssa().value_type(size).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
