
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::MultiDimReductionOp)]
    fn elide_unit_dims_in_multi_dim_reduction<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MultiDimReductionOp<'a>) -> bool {
        let b = &*rw.body;
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        let reduced = b.dense_array(op, "reduction_dims");
        if shape.iter().enumerate().any(|(i, d)| reduced.contains(&(i as i64)) && *d != 1) {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b[m].operands()[0]);
        let (src, acc) = (b[op].operands()[0], b[op].operands()[1]);
        let dt = b.result_ty(op);
        rw.set_before(root);
        let (cast, mask) = if let Some((ds, dsc)) = vshape(&dt) {
            let mask = mask.map(|m| {
                let mt = Type::vector(&ds, &dsc, Type::int(1));
                let o = rw.emit(vector::ShapeCastOp { source: m, source_ty: rw.body[m].ty.clone(), result: mt, ..Default::default() });
                rw.body[o].results[0]
            });
            let o = rw.emit(vector::ShapeCastOp { source: src, source_ty: rw.body[src].ty.clone(), result: dt, ..Default::default() });
            (rw.body[o].results[0], mask)
        } else {
            let mask = mask.map(|m| {
                let r = vrank(&rw.body[m].ty).unwrap_or(0);
                rw.vextract(m, &vec![0; r])
            });
            let r = vrank(&rw.body[src].ty).unwrap_or(0);
            (rw.vextract(src, &vec![0; r]), mask)
        };
        let r = rw.arith_reduction(&k, acc, cast, None, mask);
        rw.replace_op(root, &[r]);
        true
    }
