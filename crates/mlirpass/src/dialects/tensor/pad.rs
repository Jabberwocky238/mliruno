//! `tensor.pad`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Const, Contains, Dim, OpId, ValueId, SSA};
use mlirformat::{tensor, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::PadOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::Pad)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::PadOp<'a> {
    type Patterns = (FoldStaticZeroPadding, (FoldSourceTensorCast, (FoldTargetTensorCast, (FoldOrthogonalPaddings, (FoldStaticPadding, (FoldConsecutiveConstantPadding, ()))))));
}

/// `FoldStaticZeroPadding` (upstream's canonicalization pattern of the name)
pub struct FoldStaticZeroPadding;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldStaticZeroPadding {
    const NAME: &'static str = "FoldStaticZeroPadding";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let [l, h] = pad_lists(b, op);
        if !l.iter().chain(&h).all(|x| ofr_int(b, *x) == Some(0)) || nofold(b, op) {
            return false;
        }
        let (src, ty) = (b.operand(op, 0), result_ty(b, op));
        replace_with_cast(rw, op, src, ty);
        true
    }
}

/// `FoldSourceTensorCast` (upstream's canonicalization pattern of the name)
pub struct FoldSourceTensorCast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldSourceTensorCast {
    const NAME: &'static str = "FoldSourceTensorCast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let Some(cast) = foldable_cast(b, src) else { return false };
        let cs = b.operand(cast, 0);
        let rt = result_ty(b, op);
        let Some(st) = Tn::ranked(b.value_type(cs)).cloned() else { return false };
        let Some(new_ty) = Tn::pad_type(&st, &dense_i64(b, op, "static_low"), &dense_i64(b, op, "static_high"), &rt.dims().unwrap_or_default()) else { return false };
        if new_ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, cs));
            return true;
        }
        let [l, h] = pad_lists(b, op);
        rw.set_before(op);
        let v = new_pad(rw, op, cs, &l, &h, new_ty);
        replace_with_cast(rw, op, v, rt);
        true
    }
}

/// `FoldTargetTensorCast` (upstream's canonicalization pattern of the name)
pub struct FoldTargetTensorCast;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldTargetTensorCast {
    const NAME: &'static str = "FoldTargetTensorCast";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let r = b.result(op, 0);
        let [u] = b.uses(r) else { return false };
        let cast = u.op;
        if !b.is::<tensor::CastOp<'a>>(cast) {
            return false;
        }
        let ct = result_ty(b, cast);
        if !preserves_static(b.value_type(r), &ct) {
            return false;
        }
        let [l, h] = pad_lists(b, op);
        let src = b.operand(op, 0);
        rw.set_before(op);
        let v = new_pad(rw, op, src, &l, &h, ct);
        rw.replace_op(cast, &[v]);
        rw.erase_op(op);
        true
    }
}

/// `FoldOrthogonalPaddings` (upstream's canonicalization pattern of the name)
pub struct FoldOrthogonalPaddings;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldOrthogonalPaddings {
    const NAME: &'static str = "FoldOrthogonalPaddings";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tensor::ExtractSliceOp<'a>>(b, b.operand(op, 0)) else { return false };
        let Some(outer_pad) = def_of::<O, tensor::PadOp<'a>>(b, b.operand(inner, 0)).filter(|p| !nofold(b, *p)) else { return false };
        let Some(outer) = def_of::<O, tensor::ExtractSliceOp<'a>>(b, b.operand(outer_pad, 0)) else { return false };
        let rank = b.value_type(b.operand(op, 0)).dims().map_or(0, |d| d.len());
        if b.value_type(b.operand(outer, 0)).dims().map_or(0, |d| d.len()) != rank {
            return false;
        }
        let (Some(il), Some(ol)) = (slice_lists(b, inner), slice_lists(b, outer)) else { return false };
        if !il[2].iter().chain(&ol[2]).all(|s| ofr_int(b, *s) == Some(1)) {
            return false;
        }
        let ([pl, ph], [ql, qh]) = (pad_lists(b, op), pad_lists(b, outer_pad));
        if !pl.iter().chain(&ql).all(|x| ofr_int(b, *x) == Some(0)) {
            return false;
        }
        let (Some(iv), Some(ov)) = (constant_padding(b, op), constant_padding(b, outer_pad)) else { return false };
        let (Some(ia), Some(oa)) = (constant_of(b, iv), constant_of(b, ov)) else { return false };
        if ia != oa {
            return false;
        }
        let padded = |l: &[Ofr], h: &[Ofr]| -> Vec<bool> { (0..rank).map(|i| ofr_int(b, l[i]) != Some(0) || ofr_int(b, h[i]) != Some(0)).collect() };
        let (idims, odims) = (padded(&pl, &ph), padded(&ql, &qh));
        if idims.iter().zip(&odims).any(|(x, y)| *x && *y) {
            return false;
        }
        let mut offsets = Vec::new();
        for i in 0..rank {
            if !idims[i] && ofr_int(b, il[0][i]) == Some(0) {
                offsets.push(ol[0][i]);
                continue;
            }
            if !odims[i] && ofr_int(b, ol[0][i]) == Some(0) {
                offsets.push(il[0][i]);
                continue;
            }
            return false;
        }
        let isrc = b.value_type(b.operand(inner, 0)).dims().unwrap_or_default();
        let mut sizes = il[1].clone();
        for i in 0..rank {
            if !odims[i] {
                continue;
            }
            if ofr_int(b, il[1][i]) != Some(isrc[i]) {
                return false;
            }
            sizes[i] = ol[1][i];
        }
        let high: Vec<Ofr> = (0..rank).map(|i| if odims[i] { qh[i] } else if idims[i] { ph[i] } else { Ofr::C(0) }).collect();
        let strides = il[2].clone();
        let base = b.operand(outer, 0);
        let rt = result_ty(b, op);
        let Some(bt) = Tn::ranked(b.value_type(base)).cloned() else { return false };
        rw.set_before(op);
        let slice_ty = Tn::slice_type(&bt, &sizes);
        let s = extract_slice(rw, base, &[offsets, sizes, strides], slice_ty);
        let v = new_pad(rw, op, s, &pl, &high, rt);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `FoldStaticPadding` (upstream's canonicalization pattern of the name)
pub struct FoldStaticPadding;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldStaticPadding {
    const NAME: &'static str = "FoldStaticPadding";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(pad) = b.get::<tensor::PadOp<'a>>(op) else { return false };
        let input = b.operand(op, 0);
        let source_ty = b.value_type(input).clone();
        let (Some(st), Some(idims)) = (Tn::ranked(&source_ty).cloned(), source_ty.dims()) else { return false };
        let rt = result_ty(b, op);
        let Some(odims) = Tn::ranked(&rt).and_then(|_| rt.dims()) else { return false };
        let consts = |vs: &[ValueId]| -> (Vec<i64>, Vec<ValueId>) {
            let mut c = Vec::new();
            let mut keep = Vec::new();
            for v in vs {
                match constant_of(b, *v).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()) {
                    Some(i) => c.push(i.signed() as i64),
                    None => {
                        c.push(Dim::DYNAMIC);
                        keep.push(*v);
                    }
                }
            }
            (c, keep)
        };
        let ((cl, new_lows), (ch, new_highs)) = (consts(tensor::PadOp::low(b, op)), consts(tensor::PadOp::high(b, op)));
        let (mut low, mut high) = (pad.static_low.dense_values().unwrap_or_default(), pad.static_high.dense_values().unwrap_or_default());
        if idims.len() != odims.len() || idims.len() != low.len() || idims.len() != high.len() {
            return false;
        }
        let (mut li, mut hi) = (cl.into_iter(), ch.into_iter());
        for i in 0..idims.len() {
            if low[i] == Dim::DYNAMIC {
                low[i] = li.next().expect("dynamic low");
            }
            if high[i] == Dim::DYNAMIC {
                high[i] = hi.next().expect("dynamic high");
            }
        }
        let new_out: Vec<i64> = (0..idims.len())
            .map(|i| if odims[i] == Dim::DYNAMIC { if low[i] == Dim::DYNAMIC || high[i] == Dim::DYNAMIC || idims[i] == Dim::DYNAMIC { Dim::DYNAMIC } else { idims[i] + low[i] + high[i] } } else { odims[i] })
            .collect();
        if new_out == odims || new_out.iter().all(|x| *x == Dim::DYNAMIC) {
            return false;
        }
        let new_ty = Tn::tensor(&new_out, (*st.elem).clone(), Vec::new());
        let (mut lv, mut hv) = (new_lows.into_iter(), new_highs.into_iter());
        let lo: Vec<Ofr> = low.iter().map(|x| if *x == Dim::DYNAMIC { Ofr::V(lv.next().expect("value")) } else { Ofr::C(*x) }).collect();
        let ho: Vec<Ofr> = high.iter().map(|x| if *x == Dim::DYNAMIC { Ofr::V(hv.next().expect("value")) } else { Ofr::C(*x) }).collect();
        rw.set_before(op);
        let v = new_pad(rw, op, input, &lo, &ho, new_ty);
        replace_with_cast(rw, op, v, rt);
        true
    }
}

/// `FoldConsecutiveConstantPadding` (upstream's canonicalization pattern of the name)
pub struct FoldConsecutiveConstantPadding;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldConsecutiveConstantPadding {
    const NAME: &'static str = "FoldConsecutiveConstantPadding";

    fn matches(op: &O) -> bool {
        Contains::<tensor::PadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if nofold(b, op) {
            return false;
        }
        let Some(p) = def_of::<O, tensor::PadOp<'a>>(b, b.operand(op, 0)).filter(|p| !nofold(b, *p)) else { return false };
        let (Some(cv), Some(pv)) = (constant_padding(b, op), constant_padding(b, p)) else { return false };
        if cv != pv {
            return false;
        }
        let ([cl, ch], [pl, ph]) = (pad_lists(b, op), pad_lists(b, p));
        let src = b.operand(p, 0);
        let rt = result_ty(b, op);
        rw.set_before(op);
        let high: Vec<Ofr> = ch.iter().zip(&ph).map(|(c, p)| add_index(rw, *c, *p)).collect();
        let low: Vec<Ofr> = cl.iter().zip(&pl).map(|(c, p)| add_index(rw, *c, *p)).collect();
        let v = new_pad(rw, op, src, &low, &high, rt);
        rw.replace_op(op, &[v]);
        true
    }
}
