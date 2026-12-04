
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(tosa::RowGatherOp)]
    fn row_gather_to_gather<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: tosa::RowGatherOp<'a>) -> bool {
        let b = &*rw.body;
        let one = b.constant_of(b[op].operands()[2]).and_then(|a| Const::try_from(&a).ok()).filter(|k| matches!(k.ty.element_type(), Type::Integer { .. }) && k.ty.element_count() == Some(1)).and_then(|k| k.at(0).int());
        if !one.is_some_and(|i| i.signed() as i32 == 1) {
            return false;
        }
        let (values, indices, ty) = (b[op].operands()[0], b[op].operands()[1], b[b[op].results[0]].ty.clone());
        rw.replace_by(op, tosa::GatherOp { values, indices, values_ty: rw.body[values].ty.clone(), indices_ty: rw.body[indices].ty.clone(), output: ty, ..Default::default() });
        true
    }
