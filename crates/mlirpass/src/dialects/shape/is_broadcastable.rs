
// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(shape::IsBroadcastableOp)]
    fn remove_duplicate_is_broadcastable<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: shape::IsBroadcastableOp<'a>) -> bool {
        rw.remove_duplicate_operands(op)
    }
