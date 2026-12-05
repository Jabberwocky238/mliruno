
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::BitcastOp)]
    fn chained_tensor_bitcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::BitcastOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tensor::BitcastOp>(b[op].operands()[0]) else { return false };
        let (src, ty) = (b[inner].operands()[0], b[b[op].results[0]].ty.clone());
        rw.replace_by(op, tensor::BitcastOp { source: src, source_ty: rw.body[src].ty.clone(), dest: ty, ..Default::default() });
        true
    }
