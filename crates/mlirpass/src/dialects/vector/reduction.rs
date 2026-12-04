
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(vector::ReductionOp)]
    fn elide_single_element_reduction<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: vector::ReductionOp<'a>) -> bool {
        let b = &*rw.body;
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        if !shape.is_empty() && shape[0] != 1 {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b[m].operands()[0]);
        let v = b[op].operands()[0];
        let acc = b[op].operands().get(1).copied();
        let fm = b[op].get("fastmath");
        rw.set_before(root);
        let mask = mask.map(|m| {
            let r = vrank(&rw.body[m].ty).unwrap_or(0);
            rw.vextract(m, &vec![0; r])
        });
        let r = vrank(&rw.body[v].ty).unwrap_or(0);
        let mut result = rw.vextract(v, &vec![0; r]);
        if let Some(a) = acc {
            result = rw.arith_reduction(&k, result, a, fm, mask);
        }
        rw.replace_op(root, &[result]);
        true
    }
