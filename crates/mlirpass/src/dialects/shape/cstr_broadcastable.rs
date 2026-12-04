
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::CstrBroadcastableOp)]
    fn skip_lossy_casts_cstr_broadcastable<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::CstrBroadcastableOp<'a>) -> bool {
        rw.skip_lossy_casts(op)
    }

    #[rewrite(shape::CstrBroadcastableOp)]
    fn cstr_broadcastable_eq_ops<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::CstrBroadcastableOp<'a>) -> bool {
        let b = &*rw.body;
        if !b[op].operands().windows(2).all(|w| w[0] == w[1]) {
            return false;
        }
        let ty = b[b[op].results[0]].ty.clone();
        rw.replace_by(op, shape::ConstWitnessOp { passing: Attribute::Bool(true), result: ty, ..Default::default() });
        true
    }

    #[rewrite(shape::CstrBroadcastableOp)]
    fn remove_duplicate_cstr_broadcastable<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::CstrBroadcastableOp<'a>) -> bool {
        rw.remove_duplicate_operands(op)
    }

    #[rewrite(shape::CstrBroadcastableOp)]
    fn remove_empty_shape_cstr_broadcastable<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::CstrBroadcastableOp<'a>) -> bool {
        rw.remove_empty_shape_operands(op)
    }
