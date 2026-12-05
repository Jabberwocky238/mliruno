
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(memref::CollapseShapeOp)]
    fn collapse_shape_op_mem_ref_cast_folder<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: memref::CollapseShapeOp<'a>) -> bool {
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
        let r = b.reassociation(op);
        let dims: Vec<Dim> = st.shape.clone().unwrap_or_default();
        let mut at = 0;
        let mut shape = Vec::new();
        for g in &r {
            let band = &dims[at..at + g.len()];
            shape.push(if band.iter().any(|d| !matches!(d, Dim::Static(_))) { Dim::Dynamic } else { Dim::Static(band.iter().map(|d| if let Dim::Static(n) = d { *n } else { 1 }).product()) });
            at += g.len();
        }
        let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { shape: Some(shape), ..*st.clone() }));
        let rt = b[b[op].results[0]].ty.clone();
        if ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, from));
        } else {
            let src_ty = b[from].ty.clone();
            rw.set_before(op);
            let new = rw.put(memref::CollapseShapeOp { src: from, src_ty, result: ty, ..c });
            rw.replace_by(op, memref::CastOp { source: new, source_ty: rw.body[new].ty.clone(), dest: rt, ..Default::default() });
        }
        true
    }
