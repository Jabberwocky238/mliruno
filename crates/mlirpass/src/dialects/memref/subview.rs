
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::SubViewOp)]
    fn sub_view_constant_arguments<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        let [mut o, mut s, mut t] = b.slice_lists(op);
        let sizes = s.clone();
        let changed = [ofr_fold_list(b, &mut o, true, false), ofr_fold_list(b, &mut s, true, false), ofr_fold_list(b, &mut t, false, false)];
        if !changed.contains(&true) {
            return false;
        }
        let src = b[op].operands()[0];
        let (Type::Shaped(st), rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone()) else { return false };
        let dims = |t: &Type<'_>| t.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        if !ofr_in_bounds(&dims(&b[src].ty), &o, &s, &t) {
            return false;
        }
        let Some(ty) = ofr_subview_type(&st, &o, &s, &t, &ofr_dropped(&sizes, &dims(&rt))) else { return false };
        let lists = [o, s, t];
        rw.set_before(op);
        let new = rw.emit(crate::patterns::slice::subview(&rw.body, src, &lists, ty));
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }

    #[rewrite(memref::SubViewOp)]
    fn trivial_sub_view_op_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let (st, rt) = (b[src].ty.clone(), b[b[op].results[0]].ty.clone());
        let (Some(shape), Some(rshape)) = (st.shape(), rt.shape()) else { return false };
        let [o, s, t] = b.slice_lists(op);
        let trivial = shape.len() == rshape.len()
            && o.iter().all(|x| matches!(x, Ofr::C(0)))
            && t.iter().all(|x| matches!(x, Ofr::C(1)))
            && s.iter().zip(shape).all(|(x, d)| matches!((x, d), (Ofr::C(n), Dim::Static(m)) if n == m));
        if !trivial {
            return false;
        }
        if st == rt {
            rw.replace_op(op, &[src]);
        } else {
            rw.replace_by(op, memref::CastOp { source: src, source_ty: rw.body[src].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::SubViewOp)]
    fn sub_view_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, sv: memref::SubViewOp<'a>) -> bool {
        let b = &*rw.body;
        if b[op].operands().iter().any(|v| b.const_index(*v).is_some()) {
            return false;
        }
        let Some(cast) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let (from, cur) = (b[cast].operands()[0], b[op].operands()[0]);
        if !crate::memref_cast_foldable(&b[from].ty, &b[cur].ty) {
            return false;
        }
        let Type::Shaped(st) = b[from].ty.clone() else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        let [o, s, t] = b.slice_lists(op);
        let dims = rt.shape().map(|d| d.iter().map(|d| if let Dim::Static(n) = d { *n } else { Dim::DYNAMIC }).collect::<Vec<_>>()).unwrap_or_default();
        let Some(ty) = ofr_subview_type(&st, &o, &s, &t, &ofr_dropped(&s, &dims)) else { return false };
        let source_ty = b[from].ty.clone();
        rw.set_before(op);
        let new = rw.put(memref::SubViewOp { source: from, source_ty, result: ty, ..sv });
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }
