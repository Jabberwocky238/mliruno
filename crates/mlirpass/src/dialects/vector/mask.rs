
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::MaskOp)]
    fn canonicalize_empty_mask_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::MaskOp<'a>) -> bool {
        let b = &*rw.body;
        let region = b[op].regions()[0];
        let Some(&block) = b[region].blocks.first() else { return false };
        if b.len_ops(block) != 1 || b[op].operands().len() < 2 {
            return false;
        }
        let y = b.first_op(block).expect("an op in the block");
        let (m, p, v) = (b[op].operands()[0], b[op].operands()[1], b[y].operands()[0]);
        let types = b.types(&b[op].results.clone());
        let mask_shape = vshape(&b[m].ty).map(|s| s.0);
        if types.iter().any(|t| vshape(t).map(|s| s.0) != mask_shape) {
            return false;
        }
        rw.replace_by(op, arith::Select { condition: m, true_value: v, false_value: p, condition_ty: rw.body[m].ty.clone(), result: types[0].clone(), ..Default::default() });
        true
    }
