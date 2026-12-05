
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::ReinterpretCastOp)]
    fn reinterpret_cast_op_extract_strided_metadata_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReinterpretCastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(meta) = b.def_of::<memref::ExtractStridedMetadataOp>(b[op].operands()[0]) else { return false };
        let src = b[meta].operands()[0];
        let rank = b[meta].results.len().saturating_sub(2) / 2;
        let Some((sizes, strides, offset)) = ofr_statics(&b[src].ty) else { return false };
        let r = &b[meta].results;
        let mut mo = alloc::vec![Ofr::V(r[1])];
        let mut ms: Vec<Ofr> = r[2..2 + rank].iter().map(|v| Ofr::V(*v)).collect();
        let mut mt: Vec<Ofr> = r[2 + rank..].iter().map(|v| Ofr::V(*v)).collect();
        ofr_constify(b, &mut mo, &[offset]);
        ofr_constify(b, &mut ms, &sizes);
        ofr_constify(b, &mut mt, &strides);
        let Some([o, s, t]) = reinterpret_lists(b, op) else { return false };
        if (mt, ms, mo) != (t, s, o) {
            rw.modify(op, |b| b.set_operand(op, 0, src));
            return true;
        }
        let rt = b[b[op].results[0]].ty.clone();
        if b[src].ty == rt {
            rw.replace_op(op, &[src]);
        } else {
            rw.replace_by(op, memref::CastOp { source: src, source_ty: rw.body[src].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }

    #[rewrite(memref::ReinterpretCastOp)]
    fn reinterpret_cast_op_constant_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ReinterpretCastOp<'a>) -> bool {
        let b = &*rw.body;
        let before = b.slice_lists(op).iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count();
        let Some(lists) = reinterpret_lists(b, op) else { return false };
        if lists.iter().flatten().filter(|o| matches!(o, Ofr::C(_))).count() == before {
            return false;
        }
        let src = b[op].operands()[0];
        let Type::Shaped(st) = &b[src].ty else { return false };
        let c = |o: &Ofr| if let Ofr::C(c) = o { *c } else { Dim::DYNAMIC };
        let layout = StridedLayout { strides: lists[2].iter().map(c).collect(), offset: c(&lists[0][0]) };
        let mut extras = alloc::vec![layout.into()];
        extras.extend(st.extras.iter().filter(|a| !a.is_layout()).cloned());
        let shape = lists[1].iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: ShapedKind::MemRef, shape: Some(shape), elem: st.elem.clone(), extras }));
        let rt = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let new = rw.emit(crate::patterns::slice::reinterpret_cast(&rw.body, src, &lists, ty));
        let new = rw.body[new].results[0];
        rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        true
    }
