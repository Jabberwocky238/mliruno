
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::ExpandShapeOp)]
    fn expand_shape_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: memref::ExpandShapeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(cast) = b.def_of::<memref::CastOp>(b[op].operands()[0]) else { return false };
        let (from, cur) = (b[cast].operands()[0], b[op].operands()[0]);
        if !crate::memref_cast_foldable(&b[from].ty, &b[cur].ty) {
            return false;
        }
        let Type::Shaped(st) = &b[from].ty else { return false };
        if !st.identity_layout() {
            return false;
        }
        let mut shape = b.mixed_output_shape(op);
        for o in shape.iter_mut() {
            if let Some(c) = b.ofr_int(*o) {
                *o = Ofr::C(c);
            }
        }
        let r = b.reassociation(op);
        let src_dims = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        for (g, d) in r.iter().zip(&src_dims) {
            let dynamic = shape[at..at + g.len()].iter().any(|o| matches!(o, Ofr::V(_)));
            if dynamic != matches!(d, Dim::Dynamic) {
                return false;
            }
            at += g.len();
        }
        let dims = shape.iter().map(|o| if let Ofr::C(n) = o { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(dims), ..*st.clone() }));
        let rt = b[b[op].results[0]].ty.clone();
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            let new = crate::Shapes::Memref.expand(rw.body, from, &r, &shape, ty);
            rw.set_before(op);
            let new = rw.emit_box(new);
            let new = rw.body[new].results[0];
            rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }
