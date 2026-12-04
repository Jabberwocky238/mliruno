
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::TransposeOp)]
    fn consolidate_transpose_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(inner) = b.def_of::<tosa::TransposeOp>(b[op].operands()[0]) else { return false };
        let (outer, inner_p) = (perms(b, op), perms(b, inner));
        if outer.len() != inner_p.len() || outer.is_empty() {
            return false;
        }
        let composed: Vec<i64> = outer.iter().map(|p| inner_p[*p as usize]).collect();
        let ty = b[b[op].results[0]].ty.clone();
        let src = b[inner].operands()[0];
        let values = composed.iter().map(|p| alloc::format!("{p}").into()).collect();
        rw.replace_by(op, tosa::TransposeOp { input1: src, perms: Attribute::DenseArray { ty: Type::int(32), values }, input1_ty: rw.body[src].ty.clone(), output: ty, ..Default::default() });
        true
    }

    #[rewrite(tosa::TransposeOp)]
    fn transpose_is_reshape<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::TransposeOp<'a>) -> bool {
        let b = &*rw.body;
        let input = b[op].operands()[0];
        if b.def_of::<tosa::TransposeOp>(input).is_some() || b[b[op].results[0]].uses.iter().any(|u| b[u.op].is::<tosa::TransposeOp>()) {
            return false;
        }
        let Some(dims) = dims_of(b, input) else { return false };
        if dims.iter().filter(|d| d.is_none()).count() > 1 {
            return false;
        }
        let p = perms(b, op);
        let moved: Vec<i64> = p.iter().copied().filter(|i| dims[*i as usize] != Some(1)).collect();
        if moved.windows(2).any(|w| w[0] > w[1]) {
            return false;
        }
        let shape: Vec<i64> = p.iter().map(|i| dims[*i as usize].unwrap_or(i64::MIN)).collect();
        let ty = b[b[op].results[0]].ty.clone();
        rw.set_before(op);
        let s = const_shape(rw, &shape);
        rw.replace_by(op, tosa::ReshapeOp { input1: input, shape: s, input1_ty: rw.body[input].ty.clone(), shape_ty: rw.body[s].ty.clone(), output: ty, ..Default::default() });
        true
    }
