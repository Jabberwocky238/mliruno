
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::ConcatOp)]
    fn consecutive_concat_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: tosa::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let mut operands = Vec::new();
        let mut found = false;
        for v in &c.input1 {
            match b.def_of::<tosa::ConcatOp>(*v).and_then(|p| b[p].typed::<tosa::ConcatOp>()) {
                Some(p) if p.axis == c.axis => {
                    found = true;
                    operands.extend(p.input1.iter().copied());
                }
                _ => operands.push(*v),
            }
        }
        if !found || TosaLevel::of(b, op).is_some_and(|l| operands.len() > l.max_tensor_list_size()) {
            return false;
        }
        let types = b.types(&operands);
        rw.replace_by(op, tosa::ConcatOp { input1: operands, input1_ty: types, ..c });
        true
    }

    #[rewrite(tosa::ConcatOp)]
    fn concat_optimization<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::ConcatOp<'a>) -> bool {
        let b = &*rw.body;
        let &[input] = &b[op].operands()[..] else { return false };
        let ty = b[b[op].results[0]].ty.clone();
        if b[input].ty != ty {
            rw.replace_by(op, tensor::CastOp { source: input, source_ty: rw.body[input].ty.clone(), dest: ty, ..Default::default() });
        } else {
            rw.replace_op(op, &[input]);
        }
        true
    }
