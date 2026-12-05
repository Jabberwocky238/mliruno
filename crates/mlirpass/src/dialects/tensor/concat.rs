
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tensor::ConcatOp)]
    fn single_input_concat_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let [v] = b[op].operands()[..] else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        rw.replace_with_cast(op, v, rt);
        true
    }

    #[rewrite(tensor::ConcatOp)]
    fn infer_concat_operand_types<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tensor::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let dim = concat_dim(b, op);
        let Some(inferred) = b.concat_type(&b[op].operands(), dim) else { return false };
        let mut shape = inferred.dims().unwrap_or_default();
        let mut casts = Vec::new();
        for (i, v) in b[op].operands().iter().enumerate() {
            let Some(d) = b[*v].ty.dims() else { return false };
            shape[dim] = d[dim];
            let t = Tn::tensor(&shape, inferred.element_type().clone(), Vec::new());
            if !Body::preserves_static(&t, &b[*v].ty) {
                casts.push((i, *v, t));
            }
        }
        if casts.is_empty() {
            return false;
        }
        for (i, v, t) in casts {
            rw.set_before(op);
            let c = rw.tensor_cast(v, t);
            rw.modify(op, |b| b.set_operand(op, i, c));
        }
        true
    }

    #[rewrite(tensor::ConcatOp)]
    fn infer_concat_result_type<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, concat: tensor::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let dim = concat_dim(b, op);
        let Some(inferred) = b.concat_type(&b[op].operands(), dim) else { return false };
        let rt = b[b[op].results[0]].ty.clone();
        if Body::preserves_static(&inferred, &rt) {
            return false;
        }
        rw.set_before(op);
        let n = rw.put(tensor::ConcatOp { result: inferred, ..concat });
        rw.replace_with_cast(op, n, rt);
        true
    }
