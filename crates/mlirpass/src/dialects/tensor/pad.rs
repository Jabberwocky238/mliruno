
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::PadOp)]
    fn fold_static_zero_padding<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let [l, h] = b.pad_lists(op);
        if !l.iter().chain(&h).all(|x| b.ofr_int(*x) == Some(0)) || b[op].get("nofold").is_some() {
            return false;
        }
        let (src, ty) = (b[op].operands()[0], b[b[op].results[0]].ty.clone());
        rw.replace_with_cast(op, src, ty);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_source_tensor_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let Some(cast) = b.foldable_cast(src) else { return false };
        let cs = b[cast].operands()[0];
        let rt = b[b[op].results[0]].ty.clone();
        let Some(st) = Tn::ranked(&b[cs].ty).cloned() else { return false };
        let Some(new_ty) = Tn::pad_type(&st, &b.dense_i64(op, "static_low"), &b.dense_i64(op, "static_high"), &rt.dims().unwrap_or_default()) else { return false };
        if new_ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, cs));
            return true;
        }
        let [l, h] = b.pad_lists(op);
        rw.set_before(op);
        let pad = rw.pad_op(op, src, &l, &h, new_ty.clone());
        let new = rw.new_pad(pad, op, false);
        let v = rw.body[new].results[0];
        rw.replace_with_cast(op, v, rt);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_target_tensor_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let r = b[op].results[0];
        let Some(u) = b[r].uses.single() else { return false };
        let cast = u.op;
        if !b[cast].is::<tensor::CastOp>() {
            return false;
        }
        let ct = b[b[cast].results[0]].ty.clone();
        if !Body::preserves_static(&b[r].ty, &ct) {
            return false;
        }
        let [l, h] = b.pad_lists(op);
        let src = b[op].operands()[0];
        rw.set_before(op);
        let pad = rw.pad_op(op, src, &l, &h, ct.clone());
        let new = rw.new_pad(pad, op, true);
        let v = rw.body[new].results[0];
        rw.replace_op(op, &[v]);
        rw.replace_op(cast, &[v]);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_orthogonal_paddings<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tensor::ExtractSliceOp>(b[op].operands()[0]) else { return false };
        let Some(outer_pad) = b.def_of::<tensor::PadOp>(b[inner].operands()[0]).filter(|p| b[*p].get("nofold").is_none()) else { return false };
        let Some(outer) = b.def_of::<tensor::ExtractSliceOp>(b[outer_pad].operands()[0]) else { return false };
        let rank = (b[b[op].operands()[0]].ty).dims().map_or(0, |d| d.len());
        if (b[b[outer].operands()[0]].ty).dims().map_or(0, |d| d.len()) != rank {
            return false;
        }
        let (il, ol) = (b.slice_lists(inner), b.slice_lists(outer));
        if !il[2].iter().chain(&ol[2]).all(|s| b.ofr_int(*s) == Some(1)) {
            return false;
        }
        let ([pl, ph], [ql, qh]) = (b.pad_lists(op), b.pad_lists(outer_pad));
        if !pl.iter().chain(&ql).all(|x| b.ofr_int(*x) == Some(0)) {
            return false;
        }
        let (Some(iv), Some(ov)) = (b.constant_padding(op), b.constant_padding(outer_pad)) else { return false };
        let (Some(ia), Some(oa)) = (b.constant_of(iv), b.constant_of(ov)) else { return false };
        if ia != oa {
            return false;
        }
        let padded = |l: &[Ofr], h: &[Ofr]| -> Vec<bool> { (0..rank).map(|i| b.ofr_int(l[i]) != Some(0) || b.ofr_int(h[i]) != Some(0)).collect() };
        let (idims, odims) = (padded(&pl, &ph), padded(&ql, &qh));
        if idims.iter().zip(&odims).any(|(x, y)| *x && *y) {
            return false;
        }
        let mut offsets = Vec::new();
        for i in 0..rank {
            if !idims[i] && b.ofr_int(il[0][i]) == Some(0) {
                offsets.push(ol[0][i]);
                continue;
            }
            if !odims[i] && b.ofr_int(ol[0][i]) == Some(0) {
                offsets.push(il[0][i]);
                continue;
            }
            return false;
        }
        let isrc = (b[b[inner].operands()[0]].ty).dims().unwrap_or_default();
        let mut sizes = il[1].clone();
        for i in 0..rank {
            if !odims[i] {
                continue;
            }
            if b.ofr_int(il[1][i]) != Some(isrc[i]) {
                return false;
            }
            sizes[i] = ol[1][i];
        }
        let high: Vec<Ofr> = (0..rank).map(|i| if odims[i] { qh[i] } else if idims[i] { ph[i] } else { Ofr::C(0) }).collect();
        let strides = il[2].clone();
        let base = b[outer].operands()[0];
        let rt = b[b[op].results[0]].ty.clone();
        let Some(bt) = Tn::ranked(&b[base].ty).cloned() else { return false };
        rw.set_before(op);
        let slice_ty = Tn::slice_type(&bt, &sizes);
        let s = rw.put(crate::patterns::slice::extract_slice(&rw.body, base, &[offsets, sizes, strides], slice_ty));
        let pad = rw.pad_op(op, s, &pl, &high, rt.clone());
        let new = rw.new_pad(pad, op, true);
        let v = rw.body[new].results[0];
        rw.replace_op(op, &[v]);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_static_padding<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, pad: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        let input = pad.source;
        let (Some(st), Some(idims)) = (Tn::ranked(&pad.source_ty).cloned(), pad.source_ty.dims()) else { return false };
        let rt = pad.result.clone();
        let Some(odims) = Tn::ranked(&rt).and_then(|_| rt.dims()) else { return false };
        let (lows, highs) = (pad.low.clone(), pad.high.clone());
        let consts = |vs: &[ValueId]| -> (Vec<i64>, Vec<ValueId>) {
            let mut c = Vec::new();
            let mut keep = Vec::new();
            for v in vs {
                match b.constant_of(*v).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements).and_then(|c| c.as_int()) {
                    Some(i) => c.push(i.signed() as i64),
                    None => {
                        c.push(Dim::DYNAMIC);
                        keep.push(*v);
                    }
                }
            }
            (c, keep)
        };
        let ((cl, new_lows), (ch, new_highs)) = (consts(&lows), consts(&highs));
        let (mut low, mut high) = (crate::view_like::statics(&pad.static_low), crate::view_like::statics(&pad.static_high));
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
        let pad = rw.pad_op(op, input, &lo, &ho, new_ty.clone());
        let new = rw.new_pad(pad, op, false);
        let v = rw.body[new].results[0];
        rw.replace_with_cast(op, v, rt);
        true
    }

    #[rewrite(tensor::PadOp)]
    fn fold_consecutive_constant_padding<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::PadOp<'a>) -> bool {
        let b = &*rw.body;
        if b[op].get("nofold").is_some() {
            return false;
        }
        let Some(p) = b.def_of::<tensor::PadOp>(b[op].operands()[0]).filter(|p| b[*p].get("nofold").is_none()) else { return false };
        let (Some(cv), Some(pv)) = (b.constant_padding(op), b.constant_padding(p)) else { return false };
        if cv != pv {
            return false;
        }
        let ([cl, ch], [pl, ph]) = (b.pad_lists(op), b.pad_lists(p));
        let src = b[p].operands()[0];
        let rt = b[b[op].results[0]].ty.clone();
        let sum = AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1))] };
        rw.set_before(op);
        let high: Vec<Ofr> = ch.iter().zip(&ph).map(|(c, p)| rw.composed_folded_apply(sum.clone(), &[*c, *p])).collect();
        let low: Vec<Ofr> = cl.iter().zip(&pl).map(|(c, p)| rw.composed_folded_apply(sum.clone(), &[*c, *p])).collect();
        let pad = rw.pad_op(op, src, &low, &high, rt.clone());
        let new = rw.new_pad(pad, op, true);
        let v = rw.body[new].results[0];
        rw.replace_op(op, &[v]);
        true
    }
