
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::CastOp)]
    fn chained_tensor_cast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tensor::CastOp>(b[op].operands()[0]) else { return false };
        let src = b[inner].operands()[0];
        let (s, m, r) = (b[src].ty.clone(), b[b[inner].results[0]].ty.clone(), b[b[op].results[0]].ty.clone());
        let Some(first) = Tn::join(&s, &m).and_then(|j| Tn::join(&j, &r)) else { return false };
        if Some(first) != Tn::join(&s, &r) {
            return false;
        }
        rw.replace_with_cast(op, src, r);
        true
    }

    #[rewrite(tensor::CastOp)]
    fn tensor_cast_extract_slice<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        let Some(rdims) = Tn::ranked(&rt).and_then(|_| rt.dims()) else { return false };
        let Some(ext) = b.def_of::<tensor::ExtractSliceOp>(b[op].operands()[0]) else { return false };
        if !b.cast_into_producer(op) || Some(&rdims) == (b[b[op].operands()[0]].ty).dims().as_ref() {
            return false;
        }
        let [o, mut s, t] = b.slice_lists(ext);
        let mask = Tn::rank_reduction_mask(&b.dense_i64(ext, "static_sizes"), &(b[b[ext].results[0]].ty).dims().unwrap_or_default(), false);
        let mut j = 0;
        for (i, size) in s.iter_mut().enumerate() {
            if mask.as_ref().is_some_and(|m| m.contains(&i)) {
                continue;
            }
            let d = rdims[j];
            j += 1;
            if d != Dim::DYNAMIC {
                *size = Ofr::C(d);
            }
        }
        let src = b[ext].operands()[0];
        rw.replace_by(op, crate::patterns::slice::extract_slice(&rw.body, src, &[o, s, t], rt));
        true
    }

    #[rewrite(tensor::CastOp)]
    fn fold_empty_tensor_with_cast_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::CastOp<'a>) -> bool {
        let b = &*rw.body;
        if !b.cast_into_producer(op) {
            return false;
        }
        let Some(e) = b.def_of::<tensor::EmptyOp>(b[op].operands()[0]) else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        let (Some(rs), Some(ed)) = (rt.dims(), (b[b[e].results[0]].ty).dims()) else { return false };
        let dynamic_operands = b[e].operands();
        let mut dynamic = dynamic_operands.iter();
        let mut dims = Vec::new();
        let mut kept = Vec::new();
        for (n, cur) in rs.iter().zip(&ed) {
            if *cur != Dim::DYNAMIC {
                if *n == Dim::DYNAMIC || n != cur {
                    return false;
                }
                dims.push(*cur);
                continue;
            }
            let v = *dynamic.next().expect("dynamic size");
            if *n != Dim::DYNAMIC {
                dims.push(*n);
            } else {
                dims.push(Dim::DYNAMIC);
                kept.push(v);
            }
        }
        let encoding = Tn::ranked(&rt).map(|s| s.extras.clone()).unwrap_or_default();
        let ty = Tn::tensor(&dims, rt.element_type().clone(), encoding);
        { let o_: &[ValueId] = &kept; rw.replace_by(op, tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: ty, ..Default::default() }) };
        true
    }
